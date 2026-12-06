//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4791a6b21b5f387(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i45ce832b1cb0cc7a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = clt_r(v9, splat(v16 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i868f7d976e78902b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = i868f7d976e78902b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 8)) as *mut u8);
			v36 = i868f7d976e78902b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(j as u64 * 8)) as *mut u8);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib4e06a08bee4b9e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v22: i64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v22 = 0i64;
		v25 = a6.wrapping_add(324u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v30 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v26 as u32), a7), splat(0u32 as u32))));
		v33 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v30), 1);
		v34 = i6feec58eb5643995(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v1, a1, v33);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = fla((cx.fp as u64).wrapping_add(36608), 248);
			cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 248), [(a0 as u64); 16], &v37, 176);
			v42 = add64(v40, splat64(200u64 as u64));
			cpy(at((cx.fp as u64).wrapping_add(36608).wrapping_add(200u64), iota(0), 248), [(a5 as u64); 16], &v37, 48);
			v44 = fla((cx.fp as u64).wrapping_add(44544), 248);
			v45 = add64(v44, splat64(0u64 as u64));
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(0u64), iota(0), 248), at((cx.fp as u64).wrapping_add(36608).wrapping_add(0u64), iota(0), 248), &v37, 176);
			cpy(at((cx.fp as u64).wrapping_add(44544).wrapping_add(200u64), iota(0), 248), at((cx.fp as u64).wrapping_add(36608).wrapping_add(200u64), iota(0), 248), &v37, 48);
			stj_u64(v37, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(44544).wrapping_add(176u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			stj_u64(v37, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(44544).wrapping_add(184u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			stj_u64(v37, splat64(a6 as u64), |j| (((cx.fp as u64).wrapping_add(44544).wrapping_add(192u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			v56 = fla((cx.fp as u64).wrapping_add(9216), 248);
			cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(44544), &v37, 248);
			v62 = ib1f8b4c540228ce6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v37, v56, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v65, v66) = (v37, v62);
			break 'b3;
		} else {
			(v65, v66) = (v13, splat64(v22 as u64));
			break 'b3;
		}
	}
	'b6: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			v70 = (((v25 as u64)) as *const u32).read_unaligned();
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v70 as u32), a7), splat(1u32 as u32))));
			v77 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v67, v74), 1);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 168);
			v79 = fla((cx.fp as u64).wrapping_add(22784), 168);
			ibc88ce956bdfa3f4(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v67, a0, a2, v77, a3);
			v81 = fla((cx.fp as u64).wrapping_add(40448), 168);
			cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(40448), &v67, 168);
			cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22784), &v67, 168);
			v87 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v77), splat(0u32 as u32))));
			v90 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v67, v87), 1);
			v91 = v90;
			v96 = i85f7855b5ee04b20(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v67, a1, v78, v91, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v97 = bsl_w(v67, v96, v66);
			v100 = v97;
			break 'b6;
		} else {
			v100 = v66;
			break 'b6;
		}
	}
	return v100;
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib534f9beb81a7cf3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i1cfdb88550312a35(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib57f091865117874(cx: Cx, k: R<1>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<1>;
	let mut v56: i64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v42: i64;
	let mut v43: bool;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v60: u64;
	let mut v64: i64;
	let mut v69: i64;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: i64;
	let mut v101: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v56 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v18 = (cx.fp as u64).wrapping_add(768);
				v19 = (cx.fp as u64).wrapping_add(7424);
				(((v19 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v22 = (cx.fp as u64).wrapping_add(7432);
				(((v22 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v25 = (cx.fp as u64).wrapping_add(8192);
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v27 = (cx.fp as u64).wrapping_add(1792);
				core::ptr::copy((v25 as u64) as *const u8, (v27 as u64) as *mut u8, 16);
				(((v19 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v22 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v34 = (cx.fp as u64).wrapping_add(2304);
				core::ptr::copy((v25 as u64) as *const u8, (v34 as u64) as *mut u8, 16);
				v36 = (cx.fp as u64).wrapping_add(1280);
				i65758558f311c6d9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v27, v34);
				v38 = (cx.fp as u64).wrapping_add(8704);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 16);
				core::ptr::copy((v36 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
				v42 = (((v36.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v43 = (v42 < (0i64 as i64));
				(((v19 as u64)) as *mut u64).write_unaligned(0u64);
				(((v22 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v47 = (cx.fp as u64).wrapping_add(4096);
				core::ptr::copy((v25 as u64) as *const u8, (v47 as u64) as *mut u8, 16);
				v49 = (cx.fp as u64).wrapping_add(3584);
				i65758558f311c6d9(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v47, v18);
				core::ptr::copy((v38 as u64) as *const u8, (v49 as u64) as *mut u8, 16);
				core::ptr::copy((v49 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v53 = (cx.fp as u64).wrapping_add(7936);
				core::ptr::copy((v18 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
				if v43 {
					v58 = (((v19 as u64)) as *const u64).read_unaligned();
					v62 = v58;
					break 'b6;
				} else {
					v60 = (((v53 as u64)) as *const u64).read_unaligned();
					v62 = v60;
					break 'b6;
				}
			}
			'b9: {
				if v43 {
					v64 = (((v22 as u64)) as *const i64).read_unaligned();
					v69 = v64;
					break 'b9;
				} else {
					v66 = (cx.fp as u64).wrapping_add(7944);
					v67 = (((v66 as u64)) as *const i64).read_unaligned();
					v69 = v67;
					break 'b9;
				}
			}
			v70 = (cx.fp as u64).wrapping_add(9216);
			(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v62);
			(((v70.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v69);
			v75 = (cx.fp as u64).wrapping_add(3072);
			core::ptr::copy((v70 as u64) as *const u8, (v75 as u64) as *mut u8, 16);
			core::ptr::copy((v75 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
			v79 = (((v75.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v81 = (a2.wrapping_sub(1u32) as u64);
			v82 = v79.wrapping_shl(16u64 as u32);
			v85 = v79.wrapping_shr(48u64 as u32).checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v87 = (v85 | v82.wrapping_shr(32u64 as u32));
			v88 = v87.checked_div(v81).unwrap_or(0);
			v90 = v87.checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v93 = (v90 | ((v82 & ((4294967295u32 as u64)))));
			v94 = v88.wrapping_shl(32u64 as u32);
			v96 = (v94 | v93.checked_div(v81).unwrap_or(0));
			if v43 {
				v99 = (0u64.wrapping_sub(v96) as i64);
				v56 = v99;
				break 'b3;
			} else {
				v101 = (v96 as i64);
				v56 = v101;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib581f039d6cbe995(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14080);
		if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25088);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32000);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5efc83383819991(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v146: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v168: u64;
	let mut v170: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v208: u64;
	let mut v210: u64;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u64;
	let mut v224: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (cx.fp as u64).wrapping_add(19968);
					v109 = (cx.fp as u64).wrapping_add(26624);
					if948a0a311911c3c(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v70, v73, false);
					v111 = (cx.fp as u64).wrapping_add(145920);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
					core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v118 = (cx.fp as u64).wrapping_add(33280);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v120);
					v122 = (cx.fp as u64).wrapping_add(35328);
					idef47040e179673a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v121, v117);
					v124 = (cx.fp as u64).wrapping_add(129536);
					core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
					core::ptr::copy((v122 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v128 = (((v122.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v129 = (((v119 as u64)) as *const u32).read_unaligned();
					v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v129);
					v131 = (cx.fp as u64).wrapping_add(37632);
					v133 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v56, v133);
					v135 = (cx.fp as u64).wrapping_add(126464);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (cx.fp as u64).wrapping_add(40960);
					i474718e2fca84754(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v134, v108, v139);
					v142 = (cx.fp as u64).wrapping_add(152064);
					core::ptr::copy((v142 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v140 as u64) as *const u8, (v131 as u64) as *mut u8, 104);
					v146 = (((v140.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v148 = (((v140.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v128.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					if ((v150 != 0u32)) {
						v156 = v148;
						break 'b12;
					} else {
						v156 = v146;
						break 'b12;
					}
				}
				'b15: {
					v157 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v159 = (((v135 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v164 = clt_r(v96, splat(v157.wrapping_mul(v161) as u32));
					v165 = and_r(v105, v164);
					v166 = any(&v165);
					if v166 {
						v168 = (cx.fp as u64).wrapping_add(44544);
						i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130);
						v170 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 472);
						i70f8d8759cd2ec78(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v108, v130, v168, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v176 = (((v135 as u64)) as *const u64).read_unaligned();
					v178 = (((v176.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v180 = clt_r(v96, splat(v178 as u32));
					v181 = and_r(v105, v180);
					v182 = any(&v181);
					if v182 {
						i2f64dcd52d8650d3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v181, v108, v118, v130, v96);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v187 = (cx.fp as u64).wrapping_add(59648);
					i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					v189 = (cx.fp as u64).wrapping_add(141824);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 216);
					v191 = (((v187 as u64)) as *const u32).read_unaligned();
					v192 = (cx.fp as u64).wrapping_add(66560);
					i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
					core::ptr::copy((v189 as u64) as *const u8, (v192 as u64) as *mut u8, 216);
					v196 = (((v192.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = v191.wrapping_add(v196);
					core::ptr::copy((v118 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v199 = (((v135 as u64)) as *const u64).read_unaligned();
					v201 = (((v199.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v204 = clt_r(v96, splat(v197.wrapping_mul(v201) as u32));
					v205 = and_r(v105, v204);
					v206 = any(&v205);
					if v206 {
						v208 = (cx.fp as u64).wrapping_add(73472);
						i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v108, v130);
						v210 = (cx.fp as u64).wrapping_add(163328);
						core::ptr::copy((v210 as u64) as *const u8, (v208 as u64) as *mut u8, 472);
						i361e096ef579d69e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v205, v130, v131, v208, v156, v96);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v215 = (cx.fp as u64).wrapping_add(88576);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108);
				core::ptr::copy((v189 as u64) as *const u8, (v215 as u64) as *mut u8, 216);
				v218 = (((v215 as u64)) as *const u32).read_unaligned();
				v219 = (cx.fp as u64).wrapping_add(95488);
				i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v105, v108, v130);
				v221 = (cx.fp as u64).wrapping_add(163328);
				core::ptr::copy((v221 as u64) as *const u8, (v219 as u64) as *mut u8, 472);
				v224 = (((v219.wrapping_add(228u64) as u64)) as *const u32).read_unaligned();
				v228 = clt_r(v96, splat(v218.wrapping_mul(v224.wrapping_add(1u32)) as u32));
				v229 = and_r(v105, v228);
				v230 = any(&v229);
				if v230 {
					v232 = (cx.fp as u64).wrapping_add(110592);
					i340b8e2a052f9db4(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v108, v130);
					core::ptr::copy((v221 as u64) as *const u8, (v232 as u64) as *mut u8, 472);
					i31dce550521ff38b(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v229, v130, v131, v232, v156, v96);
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

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib5f52646c2b99bf1(cx: Cx) {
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
	ie552b94355032940(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib610678b82ed944b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v59 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib628b7329e343014(cx: Cx) {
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
	ie086fa9e523f73ae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib63b414ab455c709(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v157: u32;
	let mut v203: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: bool;
	let mut v214: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v181: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v225: u64;
	let mut v226: bool;
	let mut v194: u32;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v235: u64;
	let mut v236: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v269: u32;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v274: u32;
	let mut v353: u64;
	let mut v354: R<2>;
	let mut v355: u64;
	let mut v358: u64;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v298: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v300: bool;
	let mut v337: u32;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v313: u64;
	let mut v318: R<1>;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v335: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					'b16: {
						v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v120, v64, v125);
						v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v120, v64, v128);
						v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v133 = (((v126.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v134 = 4u32.wrapping_add(v133);
						v135 = (((v81 as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v131)) {
								(v138, v139, v140, v141, v142, v143, v144) = (v120, 0u32, splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v146 = (((base_on(&v138, (v129.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v147 = bsl_r(v138, splat(v146 as u32), v140);
										v148 = v146;
										v152 = 384u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_mul(v139).wrapping_add(3u32)));
										v153 = bsl_r(v138, splat(v152 as u32), v141);
										v154 = v152;
										v157 = (((base_on(&v138, (v129.wrapping_add(((v154 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v157.wrapping_shr(28u32 as u32) != 2u32)) {
											(v172, v173, v174) = (v142, v143, v144);
											break 'b24;
										} else {
											v179 = any(&v138);
											if v179 {
												v181 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v138, v126, v129, v139, v135);
												if v181 {
													v186 = bsl_r(v138, add_r(v142, splat(((v157 & 268435455u32)) as u32)), v142);
													(v172, v173, v174) = (v186, v143, v144);
													break 'b24;
												} else {
													v190 = bsl_r(v138, add_r(v143, splat(((v157 & 268435455u32)) as u32)), v143);
													v192 = bsl_r(v138, add_r(v144, splat(1u32 as u32)), v144);
													(v172, v173, v174) = (v142, v190, v192);
													break 'b24;
												}
											} else {
												(v172, v173, v174) = (v142, v143, v144);
												break 'b24;
											}
										}
									}
									v175 = bic_r(v138, v119);
									v176 = any(&v175);
									if v176 {
										v194 = v139.wrapping_add(1u32);
										if v176 {
											if ((v194 < v131)) {
												(v138, v139, v140, v141, v142, v143, v144) = (v175, v194, v147, v153, v172, v173, v174);
												continue 'l17;
											} else {
												(v161, v162, v163) = (v173, v172, v174);
												break 'b16;
											}
										} else {
											(v161, v162, v163) = (v173, v172, v174);
											break 'b16;
										}
									} else {
										(v161, v162, v163) = (v173, v172, v174);
										break 'b16;
									}
								}
							} else {
								(v161, v162, v163) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v161, v162, v163) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v164 = bic_r(v120, v119);
					v165 = any(&v164);
					if v165 {
						'b27: {
							v203 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v203 != 0u32)) {
								v214 = 0u32;
								break 'b27;
							} else {
								v209 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v64, v209);
								v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v214 = v212;
								break 'b27;
							}
						}
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v64, v216);
						v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v220 = 4u32.wrapping_mul(v134);
						v225 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v214 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v164) & 15] as u64);
						v226 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v89, 4u32, v225);
						if ((!v226)) {
							return ;
						} else {
							if v165 {
								v235 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v219 as u32), v162))), R([vdupq_n_u32(0); 1])))[first(&v164) & 15] as u64);
								v236 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v89, 7u32, v235);
								if ((!v236)) {
									return ;
								} else {
									if v165 {
										'b48: {
											v243 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v244 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v64, v243);
											v245 = (((v215 as u64)) as *const u32).read_unaligned();
											v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v64, v245);
											v248 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v164, v64, v248);
											if v165 {
												if ((0u32 < v131)) {
													(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v164, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32), splat(v43 as u32), splat(v43 as u32), splat(v214 as u32));
													'l49: loop {
														'b54: {
															v262 = v129.wrapping_add(324u64);
															v263 = (((base_on(&v252, (v262 as u64)) as u64)) as *const u32).read_unaligned();
															v264 = bsl_r(v252, splat(v263 as u32), v254);
															v265 = v263;
															v269 = 384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v253).wrapping_add(3u32)));
															v270 = bsl_r(v252, splat(v269 as u32), v255);
															v271 = v269;
															v274 = (((base_on(&v252, (v129.wrapping_add(((v271 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v274.wrapping_shr(28u32 as u32) != 2u32)) {
																(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
																break 'b54;
															} else {
																v298 = any(&v252);
																if v298 {
																	v300 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v252, v126, v129, v253, v135);
																	if v300 {
																		v303 = (((v262 as u64)) as *const u32).read_unaligned();
																		v304 = bsl_r(v252, splat(v303 as u32), v256);
																		v305 = v303;
																		v309 = 384u32.wrapping_add(4u32.wrapping_mul(v305.wrapping_mul(v253).wrapping_add(3u32)));
																		v310 = bsl_r(v252, splat(v309 as u32), v257);
																		v311 = v309;
																		v313 = v129.wrapping_add(((v311 as u64)));
																		(((v313 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v258))[last(&v252)] as u32));
																		v318 = bsl_r(v252, add_r(v258, splat(((v274 & 268435455u32)) as u32)), v258);
																		(v288, v289, v290, v291, v292, v293) = (v304, v310, v318, v259, v260, v261);
																		break 'b54;
																	} else {
																		v320 = (((v262 as u64)) as *const u32).read_unaligned();
																		v321 = bsl_r(v252, splat(v320 as u32), v259);
																		v322 = v320;
																		v326 = 384u32.wrapping_add(4u32.wrapping_mul(v322.wrapping_mul(v253).wrapping_add(3u32)));
																		v327 = bsl_r(v252, splat(v326 as u32), v260);
																		v328 = v326;
																		v330 = v129.wrapping_add(((v328 as u64)));
																		(((v330 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v261))[last(&v252)] as u32));
																		v335 = bsl_r(v252, add_r(v261, splat(((v274 & 268435455u32)) as u32)), v261);
																		(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v321, v327, v335);
																		break 'b54;
																	}
																} else {
																	(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
																	break 'b54;
																}
															}
														}
														v294 = bic_r(v252, v119);
														v295 = any(&v294);
														if v295 {
															v337 = v253.wrapping_add(1u32);
															if v295 {
																if ((v337 < v131)) {
																	(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v294, v337, v264, v270, v288, v289, v290, v291, v292, v293);
																	continue 'l49;
																} else {
																	(v278, v279) = (v293, v290);
																	break 'b48;
																}
															} else {
																(v278, v279) = (v293, v290);
																break 'b48;
															}
														} else {
															(v278, v279) = (v293, v290);
															break 'b48;
														}
													}
												} else {
													(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
													break 'b48;
												}
											} else {
												(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
												break 'b48;
											}
										}
										v280 = bic_r(v164, v119);
										v281 = any(&v280);
										if v281 {
											(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v280)] as u32));
											(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
											(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v279)[last(&v280)] as u32));
											(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
											v353 = v249.wrapping_add(336u64);
											v354 = cat_w(v163, R([vdupq_n_u32(0); 1]));
											v355 = (((v353 as u64)) as *const u64).read_unaligned();
											(((v353 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v355 as u64), v354))[last(&v280)] as u64));
											v358 = v249.wrapping_add(328u64);
											v359 = cat_w(v161, R([vdupq_n_u32(0); 1]));
											v360 = (((v358 as u64)) as *const u64).read_unaligned();
											(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v280)] as u64));
											return ;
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

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib64ce6f021e3329f(cx: Cx) {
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
	iaea62c6480a4d0e1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib66b72fd71608d0f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v7, v5);
			'l3: loop {
				'b7: {
					v28 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v27, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v27, v26);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v46, v45);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v7);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6a002a25d907ca4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v189: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: i64;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: u64;
	let mut v170: R<2>;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v322: u64;
	let mut v324: R<1>;
	let mut v177: u32;
	let mut v232: i64;
	let mut v233: u64;
	let mut v237: u8;
	let mut v239: bool;
	let mut v240: i64;
	let mut v242: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: u64;
	let mut v341: R<1>;
	let mut v251: u32;
	let mut v258: u32;
	let mut v256: u32;
	let mut v262: u32;
	let mut v266: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: R<1>;
	let mut v281: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v289: R<1>;
	let mut v292: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v300: R<1>;
	let mut v303: u64;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v311: R<1>;
	let mut v314: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = i96d49930bd7b30ef(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = (((v40 as u32)) & v46);
	(v50, v51, v52, v53, v54) = (v18, splat(v48 as u32), splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = i2bdb511a17d272fa(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), a1);
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words1(v100)[last(&v18)] as u32));
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b27: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b27;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v114, a0, a1, v123);
											v155 = bsl_r(v114, splat(((((((((((((v147 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v46)) as u32), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v114); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, splat64(v108 as u64))), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b27;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b27;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
											continue 'l19;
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
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v121 = any(&v18);
			if v121 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v189)) {
								(v225, v226, v227, v228, v229, v230, v231) = (0u32, v24, v24, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
								'l36: loop {
									'b44: {
										v232 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1, v225);
										v233 = (v232 as u64);
										v237 = (((a0.wrapping_add(((376u32.wrapping_add(v225) as u64))) as u64)) as *const u8).read_unaligned();
										v239 = (((v237 as u32)) == 1u32);
										v240 = (v233 as i64);
										v242 = (((v240 as u64)) ^ 9223372036854775808u64);
										if v239 {
											v251 = if any(&v18) { ((v242 as u32)) } else { v226 };
											v258 = v251;
											break 'b44;
										} else {
											v256 = if any(&v18) { ((((((v240 as i32)) as u32)) ^ 2147483648u32)) } else { v226 };
											v258 = v256;
											break 'b44;
										}
									}
									'b47: {
										if v239 {
											v262 = if any(&v18) { ((v242.wrapping_shr(32u64 as u32) as u32)) } else { v227 };
											v266 = v262;
											break 'b47;
										} else {
											v264 = if any(&v18) { 0u32 } else { v227 };
											v266 = v264;
											break 'b47;
										}
									}
									'b50: {
										v267 = a0.wrapping_add(776u64);
										v270 = v267.wrapping_add(((16u32.wrapping_mul(v225) as u64)));
										v271 = { let a = [(v270 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v272 = bsl_r(v18, v271, v228);
										v274 = clt_r(splat(v258 as u32), v272);
										v275 = and_r(v18, v274);
										v276 = any(&v275);
										if v276 {
											{ let b = bits(&v275); let xs = words1(splat(v258 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v281 = v270.wrapping_add(4u64);
										v282 = { let a = [(v281 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v283 = bsl_r(v18, v282, v229);
										v285 = cgt_r(splat(v258 as u32), v283);
										v286 = and_r(v18, v285);
										v287 = any(&v286);
										if v287 {
											{ let b = bits(&v286); let xs = words1(splat(v258 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v292 = v270.wrapping_add(8u64);
										v293 = { let a = [(v292 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v294 = bsl_r(v18, v293, v230);
										v296 = clt_r(splat(v266 as u32), v294);
										v297 = and_r(v18, v296);
										v298 = any(&v297);
										if v298 {
											{ let b = bits(&v297); let xs = words1(splat(v266 as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v292 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v303 = v270.wrapping_add(12u64);
										v304 = { let a = [(v303 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v305 = bsl_r(v18, v304, v231);
										v307 = cgt_r(splat(v266 as u32), v305);
										v308 = and_r(v18, v307);
										v309 = any(&v308);
										if v309 {
											{ let b = bits(&v308); let xs = words1(splat(v266 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v303 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v121 {
										v314 = v225.wrapping_add(1u32);
										if v121 {
											if ((v314 < v189)) {
												(v225, v226, v227, v228, v229, v230, v231) = (v314, v258, v266, v272, v283, v294, v305);
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v193 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v195 = a0.wrapping_add(((v193 as u64)));
					v198 = add64(splat64(v195 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v200 = { let a = at(0u64.wrapping_add((v195 as u64)), v100, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v203 = v200;
					v204 = ceq_r(v203, splat((0i64 as i32) as u32));
					v207 = and_r(v204, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v208 = bic_r(v18, v207);
					v209 = bsl_r(v208, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v210 = cne_r(v203, splat((0i64 as i32) as u32));
					v214 = and_r(v210, ceq_r(add_r(v203, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v215 = bic_r(v18, v214);
					v219 = sub_r(v209, bsl_r(v215, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = and_r(v18, v221);
					v223 = any(&v222);
					if v223 {
						v322 = a0.wrapping_add(644u64);
						{ let a = [(v322 as u64); 16]; let xs = words1(v219); let ys = [0; 16]; let b = bits(&v222); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v328 = v40.wrapping_mul(((a2 as u64)));
				v329 = a0.wrapping_add(636u64);
				v330 = (v328 as u32);
				v331 = { let b = bits(&v18); let x = (v330 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v329 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v334 = clt_r(add_r(v331, splat(v330 as u32)), v331);
				v335 = bic_r(v18, v334);
				v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
				v337 = a0.wrapping_add(640u64);
				{ let a = [(v337 as u64); 16]; let xs = words1(add_r(splat(((v328.wrapping_shr(32u64 as u32) as u32)) as u32), v336)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6d513c5ec4b64a8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v46: bool;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	'b5: {
		v3 = k;
		v12 = add_r(a1, splat(4u32 as u32));
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v12), 1);
		v16 = add_r(a1, splat(20u32 as u32));
		v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v16), 1);
		v21 = and_r(clt_r(a2, v15), splat(1));
		v28 = cne_r(and_r(and_r(v21, and_r(clt_r(splat(a3 as u32), v19), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v29 = and_r(v3, v28);
		v30 = bic_r(v3, v28);
		v31 = any(&v29);
		if v31 {
			'b6: {
				v33 = i711b18f6d123ebd2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a2, a3);
				v34 = bsl_r(v29, v33, splat(0u32 as u32));
				v35 = i6057f3ab5501df65(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, a0, a1, a3);
				v39 = cne_r(and_r(ceq_r(v35, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v40 = and_r(v29, v39);
				v41 = bic_r(v29, v39);
				v42 = any(&v40);
				if v42 {
					v48 = lo::<1, 2>(a4);
					v49 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					i9705fa8a5a1c2c72(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, a0, v49, cat_w(v48, R([vdupq_n_u32(0); 1])));
					v52 = bsl_r(v40, splat(1u32 as u32), splat(0u32 as u32));
					v55 = v52;
					break 'b6;
				} else {
					v55 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b12: {
				v56 = any(&v41);
				if v56 {
					ibc748ec559180d27(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v41, a0, cat_w(v34, R([vdupq_n_u32(0); 1])), a4);
					v60 = bsl_r(v41, splat(1u32 as u32), v55);
					v63 = v60;
					break 'b12;
				} else {
					v63 = v55;
					break 'b12;
				}
			}
			v64 = bsl_r(v29, v63, splat(0u32 as u32));
			v45 = v64;
			break 'b5;
		} else {
			v45 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b11: {
		v46 = any(&v30);
		if v46 {
			v68 = i90a43fb4cceba996(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v30, a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), 1u32);
			v69 = bsl_r(v30, splat(0u32 as u32), v45);
			v72 = v69;
			break 'b11;
		} else {
			v72 = v45;
			break 'b11;
		}
	}
	return v72;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib75fc344de2ed0b9(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<1> {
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
	v10 = i54c2c5b33c22646e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, splat(a1 as u32));
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `sk_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib77337d73d40b6ee(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v11: R<1>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: bool;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u8;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v94: u32;
	let mut v84: i64;
	let mut v86: u64;
	let mut v89: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v101: u32;
	let mut v105: bool;
	let mut v107: u64;
	let mut v111: i64;
	let mut v113: u32;
	let mut v189: bool;
	let mut v191: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: bool;
	let mut v195: bool;
	let mut v295: bool;
	let mut v126: u32;
	let mut v197: bool;
	let mut v200: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v134: u32;
	let mut v203: u64;
	let mut v204: bool;
	let mut v207: bool;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: i64;
	let mut v169: u32;
	let mut v148: u64;
	let mut v149: i64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v173: u8;
	let mut v230: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v153: i64;
	let mut v154: i64;
	let mut v181: u32;
	let mut v231: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v215: u64;
	let mut v220: bool;
	let mut v159: u32;
	let mut v222: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v240: bool;
	let mut v245: i64;
	let mut v251: i64;
	let mut v256: u32;
	let mut v266: bool;
	let mut v269: i64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u64;
	let mut v276: u8;
	let mut v279: u64;
	let mut v287: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b6: {
			v37 = (a1 as u64);
			v38 = ib1a3991c0190b643(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, 0u64, 0u32, v37);
			v40 = (((v38 as i64)) as u64);
			v42 = (v40.wrapping_shr(56u64 as u32) as u32);
			v44 = (v40.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v44 & 9223372036854775808u64)) == 0u64)) {
				(v48, v49) = (v44, 0u32);
				'l5: loop {
					v50 = v48.wrapping_shl(1u64 as u32);
					v51 = v49.wrapping_add(1u32);
					v52 = any(&v11);
					if v52 {
						if ((((v50 & 9223372036854775808u64)) == 0u64)) {
							(v48, v49) = (v50, v51);
							continue 'l5;
						} else {
							v54 = v51;
							break 'b6;
						}
					} else {
						v54 = v51;
						break 'b6;
					}
				}
			} else {
				v54 = 0u32;
				break 'b6;
			}
		}
		'b13: {
			v55 = v54.wrapping_add(1u32);
			v56 = a0.wrapping_add(80u64);
			v58 = v56.wrapping_add(((v42 as u64)));
			v59 = (((v58 as u64)) as *const u8).read_unaligned();
			if ((v55 > ((v59 as u32)))) {
				(((v58 as u64)) as *mut u8).write_unaligned(((v55 as u8)));
				break 'b13;
			} else {
				break 'b13;
			}
		}
		'b18: {
			v75 = a0.wrapping_add(8u64);
			v76 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v76 == 3u64)) {
				'b19: {
					v79 = a0.wrapping_add(51536u64);
					v80 = v42.wrapping_mul(32u32);
					if ((v55 < 32u32)) {
						v94 = v55;
						break 'b19;
					} else {
						v94 = 32u32;
						break 'b19;
					}
				}
				v99 = v79.wrapping_add((((v80.wrapping_add(v94).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
				v100 = (a2 as u32);
				v101 = (((v99 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v101.wrapping_add(v100));
				break 'b18;
			} else {
				break 'b18;
			}
		}
		v84 = (a2 as i64);
		ia3ac3e628112139c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v38, v84);
		v86 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v86.wrapping_add(a2));
		v89 = (((v75 as u64)) as *const u64).read_unaligned();
		if ((v89 == 2u64)) {
			v105 = i98b14e168734a140(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
			if v105 {
				return ;
			} else {
				v111 = (a0 as i64);
				v113 = 0u32;
				'l26: loop {
					'b39: {
						v114 = (v111 as u64);
						v115 = v114.wrapping_add(51536u64);
						(((v115.wrapping_add((((v113 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						v120 = any(&v11);
						if v120 {
							v126 = v113.wrapping_add(1u32);
							if v120 {
								if ((v126 < 8192u32)) {
									v113 = v126;
									continue 'l26;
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
					'b48: {
						v122 = a0.wrapping_add(48u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						if ((0u64 < v123)) {
							v134 = 0u32;
							'l47: loop {
								'b57: {
									v135 = a0.wrapping_add(18768u64);
									v138 = v135.wrapping_add((((v134 as u64)).wrapping_mul(16u64)));
									v139 = v138.wrapping_add(0u64);
									v140 = (((v139 as u64)) as *const i64).read_unaligned();
									if ((v140 != (-1i64 as i64))) {
										v148 = v138.wrapping_add(8u64);
										v149 = (((v148 as u64)) as *const i64).read_unaligned();
										if ((v149 > (0i64 as i64))) {
											v153 = (((v139 as u64)) as *const i64).read_unaligned();
											v154 = (((v148 as u64)) as *const i64).read_unaligned();
											i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v153, ((v154 as u64)));
											break 'b57;
										} else {
											break 'b57;
										}
									} else {
										break 'b57;
									}
								}
								if v120 {
									v159 = v134.wrapping_add(1u32);
									if v120 {
										v162 = (v159 as u64);
										v163 = (((v122 as u64)) as *const u64).read_unaligned();
										if ((v162 < v163)) {
											v134 = v159;
											continue 'l47;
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
						} else {
							break 'b48;
						}
					}
					i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
					v169 = 0u32;
					'l52: loop {
						'b66: {
							v170 = v114.wrapping_add(80u64);
							v172 = v170.wrapping_add(((v169 as u64)));
							v173 = ie1db1a0ea7bae38d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, v114, v169);
							(((v172 as u64)) as *mut u8).write_unaligned(v173);
							if v120 {
								v181 = v169.wrapping_add(1u32);
								if v120 {
									if ((v181 < 256u32)) {
										v169 = v181;
										continue 'l52;
									} else {
										break 'b66;
									}
								} else {
									break 'b66;
								}
							} else {
								break 'b66;
							}
						}
						(((v114.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
						(((v114.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
						return ;
					}
				}
			}
		} else {
			v107 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v107 == 1u64)) {
				v189 = i364af8ee298c7bf0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
				if v189 {
					return ;
				} else {
					'b40: {
						v195 = (a1 >= (0i64 as i64));
						if v195 {
							v197 = (v37 < 4294967296u64);
							v200 = v197;
							break 'b40;
						} else {
							v200 = v195;
							break 'b40;
						}
					}
					'b49: {
						if v200 {
							v203 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
							v204 = (v203 < 1024u64);
							v207 = v204;
							break 'b49;
						} else {
							v207 = v200;
							break 'b49;
						}
					}
					'b60: {
						if v207 {
							ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0);
							v230 = 0u32;
							break 'b60;
						} else {
							v211 = (a0 as i64);
							v213 = 0u32;
							'l61: loop {
								v215 = ((v211 as u64)).wrapping_add(51536u64);
								(((v215.wrapping_add((((v213 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								v220 = any(&v11);
								if v220 {
									v222 = v213.wrapping_add(1u32);
									if v220 {
										if ((v222 < 8192u32)) {
											v213 = v222;
											continue 'l61;
										} else {
											v230 = 0u32;
											break 'b60;
										}
									} else {
										v230 = 0u32;
										break 'b60;
									}
								} else {
									v230 = 0u32;
									break 'b60;
								}
							}
						}
					}
					'l60: loop {
						'b75: {
							v231 = a0.wrapping_add(2384u64);
							v235 = (((v231.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v236 = (v235 as u64);
							if ((v236 == 0u64)) {
								break 'b75;
							} else {
								if v207 {
									v245 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									i777ce92c617f84b6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v245.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								} else {
									v251 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, v251.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								}
							}
						}
						'b88: {
							v240 = any(&v11);
							if v240 {
								v256 = v230.wrapping_add(1u32);
								if v240 {
									if ((v256 < 4096u32)) {
										v230 = v256;
										continue 'l60;
									} else {
										break 'b88;
									}
								} else {
									break 'b88;
								}
							} else {
								break 'b88;
							}
						}
						if v240 {
							if v207 {
								v266 = i98b14e168734a140(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
								return ;
							} else {
								'b98: {
									i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
									v269 = (a0 as i64);
									if v240 {
										v271 = 0u32;
										'l97: loop {
											v272 = (v269 as u64);
											v273 = v272.wrapping_add(80u64);
											v275 = v273.wrapping_add(((v271 as u64)));
											v276 = ie1db1a0ea7bae38d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v11, v272, v271);
											(((v275 as u64)) as *mut u8).write_unaligned(v276);
											if v240 {
												v287 = v271.wrapping_add(1u32);
												if v240 {
													if ((v287 < 256u32)) {
														v271 = v287;
														continue 'l97;
													} else {
														break 'b98;
													}
												} else {
													break 'b98;
												}
											} else {
												break 'b98;
											}
										}
									} else {
										break 'b98;
									}
								}
								v279 = (v269 as u64);
								(((v279.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v279.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
								return ;
							}
						} else {
							return ;
						}
					}
				}
			} else {
				v191 = (((v75 as u64)) as *const u64).read_unaligned();
				if ((v191 == 0u64)) {
					v295 = ibcf59b45a862d5ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, v84);
					if ((!v295)) {
						ia758073610e39753(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, a0, a1, a2);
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

/// `runs_net`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7c89851bceab743(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v12: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(608u64 as u64)), v1);
			v18 = lda_u32_o(add64(a0, add64(v12, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v1);
			v19 = ibdb3007e40784af0(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v18);
			v23 = v19;
			break 'b3;
		} else {
			v21 = iac360c74297cda5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7e7bff4f3302520(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = idbf5db4e9d2e505b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i06188cf96e7da295(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib82aa8fb37c6f81b(cx: Cx) {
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
	i72e2d100c3873c7b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib832f669b2d377e8(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			i07799b95c2de6478(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							i041c58e0c8e8c4e3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = lt64s(a4, v53);
								v66 = eq64(a4, v53);
								v70 = bsl_r(v61, orr_r(v65, and_r(v66, lt64s(a5, v58))), v35);
								v72 = bsl_r(v61, ceq_r(v70, R([vdupq_n_u32(0); 1])), v59);
								(v75, v76) = (v72, v70);
								break 'b11;
							} else {
								(v75, v76) = (v59, v35);
								break 'b11;
							}
						}
						'b16: {
							v77 = v75;
							v78 = and_r(v43, v77);
							v79 = bic_r(v43, v78);
							v80 = any(&v79);
							if v80 {
								'b17: {
									v82 = ceq_r(v36, splat(4294967295u32 as u32));
									v83 = v82;
									v84 = bic_r(v79, v83);
									v85 = any(&v84);
									if v85 {
										v92 = lt64s(v53, v37);
										v93 = eq64(v53, v37);
										v97 = bsl_r(v84, orr_r(v92, and_r(v93, lt64s(v58, v38))), v82);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v82;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v79, v101);
								v103 = bsl_r(v102, v32, v36);
								v104 = bsl_w(v102, v53, v37);
								v105 = bsl_w(v102, v58, v38);
								(v88, v89, v90) = (v103, v104, v105);
								break 'b16;
							} else {
								(v88, v89, v90) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v107 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v107, v53, v58, v76, v88, v89, v90);
							continue 'l4;
						} else {
							v29 = v88;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib841d5fffa50abd8(cx: Cx) {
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
	ic6db8fd720212101(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib86af6f1e3b930c2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i7e1163f124135628(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i0b73dd9cdbd048db(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i614435de77edaa2a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i69ff3a3204be0dbc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib8726cfead3fcb10(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i658c0d836a1addb8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
		v15 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
		v20 = i67c9bf19913f241f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

