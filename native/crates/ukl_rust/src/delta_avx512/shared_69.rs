//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie405449bf5fac6dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie42adf4d993a2a7e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie432bf15f8dbbe54(cx: Cx) {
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
	i639eeac9aeee2936(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43f0ca3111f43ba(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie44c73a2d1fb6cbc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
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

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie455c75107f9554f(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v7 = ceq_r(a1, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(5888), 80);
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v8, a0, a1);
			v13 = fla((cx.fp as u64).wrapping_add(17920), 80);
			cpyb((cx.fp as u64).wrapping_add(5888), (cx.fp as u64).wrapping_add(17920), &v8, 80);
			v16 = ld_u32(((cx.fp as u64).wrapping_add(5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v17 = bsl_r(v8, v16, splat(0u32 as u32));
			v20 = v17;
			break 'b3;
		} else {
			v20 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie45d37acdc738cf3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v63: bool;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v15 = add64(a0, splat64(176u64 as u64));
				v16 = lda_u64(v15, v1);
				v18 = ne64(v16, splat64(0u64 as u64));
				v19 = and_r(v1, v18);
				v20 = any(&v19);
				if v20 {
					v26 = lda_u64(v15, v19);
					v27 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, v26, a1, a2);
					(v30, v31) = (v19, v27);
					break 'b6;
				} else {
					(v30, v31) = (v5, splat64(v7 as u64));
					break 'b6;
				}
			}
			v32 = bic_r(v1, v30);
			v33 = any(&v32);
			if v33 {
				'b13: {
					v35 = fla((cx.fp as u64).wrapping_add(7936), 80);
					v36 = fla((cx.fp as u64).wrapping_add(7424), 4);
					v37 = fla((cx.fp as u64).wrapping_add(7680), 1);
					v38 = fla((cx.fp as u64).wrapping_add(10496), 80);
					i8c7dc4838e3f0412(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v32, a0, a1, v36, v37);
					v40 = fla((cx.fp as u64).wrapping_add(30208), 80);
					cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v32, 80);
					cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v32, 80);
					v43 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v44 = v43;
					v45 = and_r(v32, v44);
					v46 = bic_r(v32, v44);
					v47 = any(&v45);
					if v47 {
						'b14: {
							v51 = lda_u32(add64(a0, splat64(200u64 as u64)), v45);
							v52 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(16 * r))));
							v53 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v45, a0, v51, v52);
							v54 = fla((cx.fp as u64).wrapping_add(20224), 80);
							v55 = (l64(a0)[first(&v45) & 15] as u64);
							v57 = eq64(a0, splat64(v55 as u64));
							v58 = bic_r(v45, v57);
							v59 = any(&v58);
							if v59 {
								i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v45, a0, v53);
								v66 = fla((cx.fp as u64).wrapping_add(32256), 80);
								cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v45, 80);
								break 'b14;
							} else {
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v45, v55, v53);
								v70 = fla((cx.fp as u64).wrapping_add(32256), 80);
								cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v45, 80);
								break 'b14;
							}
						}
						v73 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v45, v54, v52, a2);
						v62 = v73;
						break 'b13;
					} else {
						v62 = splat64(v7 as u64);
						break 'b13;
					}
				}
				'b17: {
					v63 = any(&v46);
					if v63 {
						v75 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(16 * r))));
						v76 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v46, v35, v75, a2);
						v77 = bsl_w(v46, v76, v62);
						v80 = v77;
						break 'b17;
					} else {
						v80 = v62;
						break 'b17;
					}
				}
				v81 = bsl_w(v32, v80, v31);
				v24 = v81;
				break 'b5;
			} else {
				v24 = v31;
				break 'b5;
			}
		} else {
			v22 = i50053a26f2395a45(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4be3a925c168be8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i986de8317a0e17b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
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

/// `consolidate_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4eeb0a1364319fb(cx: Cx) {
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
	if0bc44bf670d589a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie50569c6743562a0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10240);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(10272);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10276);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i1db3d8d457601319(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie511e547f39eb82f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 15] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 15] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = i1bc8e3a5eab2617c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = i1bc8e3a5eab2617c(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i41270c76119fd6b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie52affabfe7f9d26(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	'b4: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25) = (v3, a1, splat64(0u64 as u64));
			'l3: loop {
				v26 = any(&v23);
				if v26 {
					v29 = cne_r(v24, splat(4294967295u32 as u32));
					v30 = and_r(v23, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v34 = fla((cx.fp as u64).wrapping_add(6912), 80);
							v35 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v36 = (l64(a0)[first(&v30) & 15] as u64);
							v38 = eq64(a0, splat64(v36 as u64));
							v39 = bic_r(v30, v38);
							v40 = any(&v39);
							if v40 {
								i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, a0, v24);
								v44 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
								break 'b11;
							} else {
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v30, v36, v24);
								v48 = fla((cx.fp as u64).wrapping_add(22016), 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v30, 80);
								break 'b11;
							}
						}
						'b14: {
							cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v30, 80);
							v53 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
							v54 = fla((cx.fp as u64).wrapping_add(6976), 80);
							v55 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v56 = v55;
							v57 = and_r(v30, v56);
							v58 = bic_r(v30, v56);
							v59 = cgt_r(a3, splat(0u32 as u32));
							v60 = v59;
							v61 = and_r(v57, v60);
							v62 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
							v67 = lda_u64(add64(v62, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v53)), R([vdupq_n_u32(0); 1]))), v61);
							v70 = and_r(and_r(v59, ne64(v67, splat64(0u64 as u64))), splat(1));
							v71 = any(&v58);
							if v71 {
								v73 = i1084d29d491c50e6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v58, v34, a2, a3);
								v75 = bsl_r(v58, and_r(v73, splat(1)), v70);
								v78 = v75;
								break 'b14;
							} else {
								v78 = v70;
								break 'b14;
							}
						}
						v80 = cne_r(v78, R([vdupq_n_u32(0); 1]));
						v81 = bic_r(v30, v80);
						v82 = fla((cx.fp as u64).wrapping_add(6960), 80);
						v83 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 80);
						v84 = fla((cx.fp as u64).wrapping_add(6956), 80);
						v85 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 80);
						v90 = bsl_w(v30, add64(v25, bsl_w(v81, cat_w(sub_r(v83, v85), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v25);
						v91 = fla((cx.fp as u64).wrapping_add(6964), 80);
						v92 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
						v93 = bsl_r(v30, v92, v24);
						(v23, v24, v25) = (v30, v93, v90);
						continue 'l3;
					} else {
						v21 = v25;
						break 'b4;
					}
				} else {
					v21 = v25;
					break 'b4;
				}
			}
		} else {
			v19 = i3b41b94906a4f2fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, a1, a2, a3);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie556e1cbada3e71a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie558fc8ab1a0ec42(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = id3fa0617f6062d66(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = icefd704256446d0e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5623404423c7c66(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i96176c8799e1bb4e(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5623dfd3ec75608(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: u64;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v175: R<1>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v112 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v66, v69, false);
				v114 = fla((cx.fp as u64).wrapping_add(58880), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v99, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v99, 216);
				v117 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v123 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(41984), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(38912), 64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v134 = lda_u32(add64(v132, splat64(8u64 as u64)), v99);
				v137 = ceq_r(cne_r(v134, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v138 = and_r(v99, v137);
				v139 = any(&v138);
				if v139 {
					i56b3799b5e88c8a9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v138, v111, v129);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				ie1aab73dbca39947(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v99, v111, v117, v129, 0u64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
				v147 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(8u64 as u64)), v99);
				v152 = ceq_r(cne_r(v149, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v153 = and_r(v99, v152);
				v154 = any(&v153);
				if v154 {
					v156 = v77.wrapping_add(372u64);
					v158 = (((v129.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v156 as u64)) as *mut u32).write_unaligned(((v158 as u32)));
					break 'b16;
				} else {
					break 'b16;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v99, 64);
			v164 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
			v166 = lda_u32(add64(v164, splat64(8u64 as u64)), v99);
			v168 = cne_r(v166, splat(0u32 as u32));
			v169 = and_r(v99, v168);
			v170 = any(&v169);
			if v170 {
				v172 = v77.wrapping_add(360u64);
				v173 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v175 = lda_u32(add64(v173, splat64(8u64 as u64)), v169);
				(((v172 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v175))[last(&v169)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie563a2ccff61e560(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v14 = (l64(a0)[first(&v0) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 15] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = (l64(a2)[first(&v0) & 15] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v0, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			v34 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v38 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v34)), a4), 1u32);
			v39 = lo::<1, 2>(v38);
			v41 = cne_r(v39, splat(255u32 as u32));
			v42 = bic_r(v0, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i7d132eff407e66f6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v42, a0, a1, a2, a6, a7);
				v50 = bsl_r(v42, v49, v39);
				v47 = v50;
				break 'b5;
			} else {
				v47 = v39;
				break 'b5;
			}
		} else {
			v45 = iab052b3f3eb76406(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, v23, a3, a4, a5, a6, a7);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie564ac4fb69f97a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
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
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i8b611fdb6faaf0b3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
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
			v32 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie58d1e1a9c96a681(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5d61df8444aef2d(cx: Cx) {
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
	ic73bf69b33b9467d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie5f14be64505ad01(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<2>, a7: bool, a8: R<2>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v46: R<2>;
	let mut v50: u32;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v56: R<1>;
	let mut v62: bool;
	let mut v81: bool;
	let mut v64: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v102: bool;
	let mut v636: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v643: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v647: u64;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v273: R<1>;
	let mut v660: R<2>;
	let mut v664: R<1>;
	let mut v667: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v255: R<1>;
	let mut v294: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v296: R<1>;
	let mut v669: u32;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v346: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v223: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v337: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v594: R<2>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v595: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v551: R<1>;
	let mut v600: R<2>;
	let mut v601: R<1>;
	let mut v604: R<1>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v620: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: u64;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v626: R<2>;
	let mut v628: R<2>;
	let mut v630: R<2>;
	let mut v632: R<1>;
	let mut v438: R<2>;
	let mut v442: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v473: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v486: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v496: R<1>;
	let mut v487: R<1>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v498: R<1>;
	let mut v525: R<1>;
	'b4: {
		v7 = k;
		v21 = R([vdupq_n_u32(0); 1]);
		v34 = false;
		v36 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v37 = add64(a1, splat64(52u64 as u64));
		v38 = lda_u32(v37, v7);
		v40 = ceq_r(v38, splat(64u32 as u32));
		v41 = bic_r(v7, v40);
		v42 = lda_u32(v37, v41);
		v46 = bsl_w(v41, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v50 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), splat(v50 as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u8 as u32));
				v56 = add_r(v36, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v56, splat(4u32.wrapping_mul(v50) as u32)), R([vdupq_n_u32(0); 1]))), v7, splat(0u32 as u32));
				v62 = any(&v7);
				if v62 {
					v64 = v50.wrapping_add(1u32);
					if v62 {
						if ((v64 < 64u32)) {
							v50 = v64;
							continue 'l3;
						} else {
							(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v7, a2, v21, splat(if v34 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v81 = any(&v72);
			if v81 {
				v87 = ne64(v73, v46);
				v88 = and_r(v72, v87);
				v89 = any(&v88);
				if v89 {
					(v94, v95, v96, v97, v98, v99, v100, v101) = (v88, splat(0u32 as u32), v73, v74, v75, v76, v77, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v102 = any(&v94);
							if v102 {
								v113 = lda_u32(v37, v94);
								v115 = clt_r(v95, v113);
								v116 = and_r(v94, v115);
								v117 = any(&v116);
								if v117 {
									'b37: {
										v120 = cat_w(v95, R([vdupq_n_u32(0); 1]));
										v124 = ne64(and_r(shrv64(v96, and_r(lo::<1, 2>(v120), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
										v125 = and_r(v116, v124);
										v126 = bic_r(v116, v125);
										v127 = bic_r(v126, v97);
										v128 = any(&v127);
										if v128 {
											'b43: {
												v131 = fla((cx.fp as u64).wrapping_add(13056), 4);
												v132 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v127, a0, a1, v95, v96, v131);
												v133 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13056)) as *const u32).add(16 * r))));
												v134 = ceq_r(v133, splat(0u32 as u32));
												v135 = v134;
												v136 = bic_r(v127, v135);
												v137 = any(&v136);
												if v137 {
													v149 = i648cd6e999b7e682(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v136, a0, a1, v95, v96);
													v151 = bsl_r(v136, ceq_r(v149, R([vdupq_n_u32(0); 1])), v134);
													v154 = v151;
													break 'b43;
												} else {
													v154 = v134;
													break 'b43;
												}
											}
											v155 = v154;
											v156 = and_r(v127, v155);
											v157 = orr_r(v125, v156);
											v158 = bic_r(v127, v157);
											v159 = bic_r(v158, v97);
											v160 = any(&v159);
											if v160 {
												'b61: {
													v162 = fla((cx.fp as u64).wrapping_add(13312), 48);
													v163 = fla((cx.fp as u64).wrapping_add(14848), 48);
													v164 = (l64(a0)[first(&v159) & 15] as u64);
													v166 = eq64(a0, splat64(v164 as u64));
													v167 = bic_r(v159, v166);
													v168 = (l64(a1)[first(&v159) & 15] as u64);
													v170 = eq64(a1, splat64(v168 as u64));
													v171 = bic_r(v159, v170);
													v172 = orr_r(v167, v171);
													v173 = any(&v172);
													if v173 {
														id57c9c79ac43acb3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, a0, a1, v95, v96);
														v177 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													} else {
														i2621018a2ccc7880(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v159, v164, v168, v95, v96);
														v181 = fla((cx.fp as u64).wrapping_add(34304), 48);
														cpyb((cx.fp as u64).wrapping_add(14848), (cx.fp as u64).wrapping_add(34304), &v159, 48);
														break 'b61;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(14848), &v159, 48);
												v185 = fla((cx.fp as u64).wrapping_add(13356), 48);
												v186 = ld_u32(((cx.fp as u64).wrapping_add(13356)) as *const u8, iota(0), 48);
												v188 = ceq_r(v186, splat(0u32 as u32));
												v189 = and_r(v159, v188);
												v190 = bsl_r(v189, splat(if false { u32::MAX } else { 0 }), v98);
												v191 = orr_r(v97, v189);
												v192 = bic_r(v159, v157);
												v193 = bic_r(v192, v191);
												v194 = any(&v193);
												if v194 {
													'b79: {
														v196 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v193, v162, v99, v100);
														v197 = bsl_w(v193, v196, v99);
														v198 = fla((cx.fp as u64).wrapping_add(13320), 48);
														v199 = ld_u64(((cx.fp as u64).wrapping_add(13320)) as *const u8, iota(0), 48);
														v200 = ge64(splat64(4294967295u64 as u64), v100);
														v203 = and_r(v200, ge64(splat64(4294967295u64 as u64), v199));
														v204 = and_r(v193, v203);
														v206 = shr64(mul64(v100, v199), (16u64 as u32) % 64);
														v207 = bic_r(v193, v157);
														v208 = bic_r(v207, v204);
														v209 = any(&v208);
														if v209 {
															v213 = ge64(v100, v199);
															v214 = bic_r(v208, v213);
															v215 = bsl_w(v214, v199, v100);
															v216 = bsl_w(v214, v100, v199);
															v218 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v208, shr64(v215, (16u64 as u32) % 64), v216);
															v219 = bsl_w(v208, v218, v206);
															v222 = v219;
															break 'b79;
														} else {
															v222 = v206;
															break 'b79;
														}
													}
													'b92: {
														v223 = bsl_w(v193, v222, v100);
														if a7 {
															v228 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v95), R([vdupq_n_u32(0); 1])));
															v229 = fla((cx.fp as u64).wrapping_add(13352), 48);
															v230 = ld_u32(((cx.fp as u64).wrapping_add(13352)) as *const u8, iota(0), 48);
															sta_u8(v228, v193, and_r(v230, splat(0xff)));
															v233 = add_r(v36, splat(152u32 as u32));
															v237 = add64(a6, cat_w(add_r(v233, mul_r(splat(4u32 as u32), v95)), R([vdupq_n_u32(0); 1])));
															v238 = fla((cx.fp as u64).wrapping_add(13336), 48);
															v239 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															v241 = lt64(splat64(4294967295u64 as u64), v239);
															v242 = bic_r(v193, v241);
															v243 = ld_u64(((cx.fp as u64).wrapping_add(13336)) as *const u8, iota(0), 48);
															sta_u32(v237, v193, bsl_r(v242, (lo::<1, 2>(v243)), splat(4294967295u32 as u32)));
															break 'b92;
														} else {
															break 'b92;
														}
													}
													v251 = bsl_w(v193, orr_r(v96, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v120), splat(63)))), v96);
													v252 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v101);
													(v140, v141, v142, v143, v144, v145) = (v191, v251, v190, v197, v223, v252);
													break 'b37;
												} else {
													(v140, v141, v142, v143, v144, v145) = (v191, v96, v190, v99, v100, v101);
													break 'b37;
												}
											} else {
												(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
												break 'b37;
											}
										} else {
											(v140, v141, v142, v143, v144, v145) = (v97, v96, v98, v99, v100, v101);
											break 'b37;
										}
									}
									v146 = bic_r(v116, v140);
									v147 = any(&v146);
									if v147 {
										v255 = bsl_r(v146, add_r(v95, splat(1u32 as u32)), v95);
										(v94, v95, v96, v97, v98, v99, v100, v101) = (v146, v255, v141, v140, v142, v143, v144, v145);
										continue 'l16;
									} else {
										(v104, v105, v106, v107, v108, v109) = (v140, v145, v141, v142, v143, v144);
										break 'b26;
									}
								} else {
									(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
									break 'b26;
								}
							} else {
								(v104, v105, v106, v107, v108, v109) = (v97, v101, v96, v98, v99, v100);
								break 'b26;
							}
						}
						'b40: {
							v110 = bic_r(v88, v104);
							v111 = any(&v110);
							if v111 {
								v258 = v105;
								v259 = and_r(v110, v258);
								v260 = bic_r(v110, v259);
								v261 = bic_r(v260, v104);
								v262 = any(&v261);
								if v262 {
									v275 = fla((cx.fp as u64).wrapping_add(13056), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v277 = fla((cx.fp as u64).wrapping_add(13064), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v279 = fla((cx.fp as u64).wrapping_add(13072), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v281 = fla((cx.fp as u64).wrapping_add(13080), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v283 = fla((cx.fp as u64).wrapping_add(13088), 48);
									{ let i = words1(iota(0)); stj_u64(v261, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v285 = fla((cx.fp as u64).wrapping_add(13096), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									v287 = fla((cx.fp as u64).wrapping_add(13100), 48);
									{ let i = words1(iota(0)); stj_u32(v261, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
									(v291, v292, v293) = (v261, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
									'l46: loop {
										'b58: {
											v294 = any(&v291);
											if v294 {
												v298 = lda_u32(v37, v291);
												v299 = clt_r(v292, v298);
												v302 = and_r(v299, ceq_r(v293, R([vdupq_n_u32(0); 1])));
												v303 = and_r(v291, v302);
												v304 = any(&v303);
												if v304 {
													'b69: {
														v310 = eq64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v292, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
														v311 = v310;
														v312 = and_r(v303, v311);
														v313 = any(&v312);
														if v313 {
															v316 = i392283d633fb7faa(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v312, a0, a1, v292);
															v317 = bsl_r(v312, v316, v310);
															v320 = v317;
															break 'b69;
														} else {
															v320 = v310;
															break 'b69;
														}
													}
													'b80: {
														v321 = v320;
														v322 = and_r(v303, v321);
														v323 = any(&v322);
														if v323 {
															v325 = i648cd6e999b7e682(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v322, a0, a1, v292, v106);
															v326 = bsl_r(v322, v325, v320);
															v329 = v326;
															break 'b80;
														} else {
															v329 = v320;
															break 'b80;
														}
													}
													v330 = v329;
													v331 = and_r(v303, v330);
													v332 = bsl_r(v331, splat(if true { u32::MAX } else { 0 }), v293);
													v333 = bic_r(v303, v104);
													v334 = any(&v333);
													if v334 {
														v337 = bsl_r(v333, add_r(v292, splat(1u32 as u32)), v292);
														(v291, v292, v293) = (v333, v337, v332);
														continue 'l46;
													} else {
														v296 = v332;
														break 'b58;
													}
												} else {
													v296 = v293;
													break 'b58;
												}
											} else {
												v296 = v293;
												break 'b58;
											}
										}
										(v340, v341, v342, v343, v344, v345) = (v261, splat(0u32 as u32), v104, v107, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }));
										'l64: loop {
											'b78: {
												v346 = any(&v340);
												if v346 {
													v356 = clt_r(v341, splat(64u32 as u32));
													v357 = and_r(v340, v356);
													v358 = any(&v357);
													if v358 {
														'b89: {
															v362 = ceq_r(a3, splat(2u32 as u32));
															v363 = and_r(v357, v362);
															v364 = bic_r(v357, v362);
															v366 = lda_u64(add64(a1, splat64(16u64 as u64)), v363);
															v371 = lda_u8(add64(v366, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v341), R([vdupq_n_u32(0); 1]))), v363);
															v373 = bsl_r(v364, v341, v371);
															v374 = lda_u32(v37, v357);
															v375 = cge_r(v373, v374);
															v380 = orr_r(v375, ne64(and_r(shrv64(v106, and_r(lo::<1, 2>(cat_w(v373, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
															v381 = v380;
															v382 = bic_r(v357, v381);
															v383 = any(&v382);
															if v383 {
																v386 = i392283d633fb7faa(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v382, a0, a1, v373);
																v388 = bsl_r(v382, ceq_r(v386, R([vdupq_n_u32(0); 1])), v380);
																v391 = v388;
																break 'b89;
															} else {
																v391 = v380;
																break 'b89;
															}
														}
														'b99: {
															v392 = v391;
															v393 = and_r(v357, v392);
															v394 = bic_r(v357, v393);
															v395 = bic_r(v394, v342);
															v396 = any(&v395);
															if v396 {
																'b101: {
																	v398 = v296;
																	v399 = and_r(v395, v398);
																	v400 = any(&v399);
																	if v400 {
																		v410 = i648cd6e999b7e682(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v399, a0, a1, v373, v106);
																		v412 = bsl_r(v399, ceq_r(v410, R([vdupq_n_u32(0); 1])), v296);
																		v415 = v412;
																		break 'b101;
																	} else {
																		v415 = v296;
																		break 'b101;
																	}
																}
																v416 = v415;
																v417 = and_r(v395, v416);
																v418 = orr_r(v393, v417);
																v419 = bic_r(v395, v418);
																v420 = bic_r(v419, v342);
																v421 = any(&v420);
																if v421 {
																	'b111: {
																		v423 = fla((cx.fp as u64).wrapping_add(15616), 48);
																		v424 = fla((cx.fp as u64).wrapping_add(17152), 48);
																		v425 = (l64(a0)[first(&v420) & 15] as u64);
																		v427 = eq64(a0, splat64(v425 as u64));
																		v428 = bic_r(v420, v427);
																		v429 = (l64(a1)[first(&v420) & 15] as u64);
																		v431 = eq64(a1, splat64(v429 as u64));
																		v432 = bic_r(v420, v431);
																		v433 = orr_r(v428, v432);
																		v434 = any(&v433);
																		if v434 {
																			id57c9c79ac43acb3(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, a0, a1, v373, v106);
																			v438 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		} else {
																			i2621018a2ccc7880(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v420, v425, v429, v373, v106);
																			v442 = fla((cx.fp as u64).wrapping_add(34304), 48);
																			cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(34304), &v420, 48);
																			break 'b111;
																		}
																	}
																	cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(17152), &v420, 48);
																	v446 = fla((cx.fp as u64).wrapping_add(15660), 48);
																	v447 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																	v449 = ceq_r(v447, splat(0u32 as u32));
																	v450 = and_r(v420, v449);
																	v451 = bsl_r(v450, splat(if false { u32::MAX } else { 0 }), v343);
																	v452 = orr_r(v342, v450);
																	v453 = bic_r(v420, v418);
																	v454 = bic_r(v453, v452);
																	v455 = any(&v454);
																	if v455 {
																		'b118: {
																			v457 = fla((cx.fp as u64).wrapping_add(18688), 4);
																			v458 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v454, a0, a1, v373, v106, v457);
																			v459 = cne_r(v458, splat(0u32 as u32));
																			v460 = and_r(v459, splat(1));
																			v462 = ceq_r(v344, splat(4294967295u32 as u32));
																			v463 = bic_r(v454, v462);
																			v464 = any(&v463);
																			if v464 {
																				'b121: {
																					v468 = cne_r(a3, splat(1u32 as u32));
																					v469 = bic_r(v463, v468);
																					v470 = any(&v469);
																					if v470 {
																						'b126: {
																							v480 = and_r(v459, ceq_r(v345, R([vdupq_n_u32(0); 1])));
																							v481 = v480;
																							v482 = bic_r(v469, v481);
																							v483 = any(&v482);
																							if v483 {
																								'b127: {
																									v490 = ceq_r(v460, and_r(v345, splat(1)));
																									v491 = v490;
																									v492 = and_r(v482, v491);
																									v493 = any(&v492);
																									if v493 {
																										v500 = fla((cx.fp as u64).wrapping_add(19968), 48);
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(15616), &v492, 48);
																										v502 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v503 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v502, 65536u64);
																										v504 = fla((cx.fp as u64).wrapping_add(19976), 48);
																										v505 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v506 = add64(v503, v505);
																										v508 = lt64(v506, v503);
																										v509 = bic_r(v492, v508);
																										v510 = bsl_w(v509, v506, splat64(18446744073709551615u64 as u64));
																										cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(13056), &v492, 48);
																										v512 = ld_u64(((cx.fp as u64).wrapping_add(19968)) as *const u8, iota(0), 48);
																										v513 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v492, v512, 65536u64);
																										v514 = ld_u64(((cx.fp as u64).wrapping_add(19976)) as *const u8, iota(0), 48);
																										v515 = add64(v513, v514);
																										v517 = lt64(v515, v513);
																										v518 = bic_r(v492, v517);
																										v521 = bsl_r(v492, lt64(v510, bsl_w(v518, v515, splat64(18446744073709551615u64 as u64))), v490);
																										v524 = v521;
																										break 'b127;
																									} else {
																										v524 = v490;
																										break 'b127;
																									}
																								}
																								v525 = bsl_r(v482, v524, v480);
																								v496 = v525;
																								break 'b126;
																							} else {
																								v496 = v480;
																								break 'b126;
																							}
																						}
																						v498 = bsl_r(v469, and_r(v496, splat(1)), splat((0i64 as i32) as u32));
																						v486 = v498;
																						break 'b121;
																					} else {
																						v486 = splat((0i64 as i32) as u32);
																						break 'b121;
																					}
																				}
																				v487 = bsl_r(v463, v486, splat((1i64 as i32) as u32));
																				v473 = v487;
																				break 'b118;
																			} else {
																				v473 = splat((1i64 as i32) as u32);
																				break 'b118;
																			}
																		}
																		v475 = cne_r(v473, R([vdupq_n_u32(0); 1]));
																		v476 = and_r(v454, v475);
																		v477 = any(&v476);
																		if v477 {
																			v527 = bsl_r(v476, v373, v344);
																			v528 = ld_u64(((cx.fp as u64).wrapping_add(15616)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v528, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v530 = fla((cx.fp as u64).wrapping_add(15624), 48);
																			v531 = ld_u64(((cx.fp as u64).wrapping_add(15624)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v531, |j| (((cx.fp as u64).wrapping_add(13064)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v533 = fla((cx.fp as u64).wrapping_add(15632), 48);
																			v534 = ld_u64(((cx.fp as u64).wrapping_add(15632)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v534, |j| (((cx.fp as u64).wrapping_add(13072)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v536 = fla((cx.fp as u64).wrapping_add(15640), 48);
																			v537 = ld_u64(((cx.fp as u64).wrapping_add(15640)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v537, |j| (((cx.fp as u64).wrapping_add(13080)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v539 = fla((cx.fp as u64).wrapping_add(15648), 48);
																			v540 = ld_u64(((cx.fp as u64).wrapping_add(15648)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u64(v476, v540, |j| (((cx.fp as u64).wrapping_add(13088)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v542 = fla((cx.fp as u64).wrapping_add(15656), 48);
																			v543 = ld_u32(((cx.fp as u64).wrapping_add(15656)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v543, |j| (((cx.fp as u64).wrapping_add(13096)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v545 = ld_u32(((cx.fp as u64).wrapping_add(15660)) as *const u8, iota(0), 48);
																			{ let i = words1(iota(0)); stj_u32(v476, v545, |j| (((cx.fp as u64).wrapping_add(13100)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
																			v547 = bsl_r(v476, v459, v345);
																			(v403, v404, v405, v406) = (v452, v451, v527, v547);
																			break 'b99;
																		} else {
																			(v403, v404, v405, v406) = (v452, v451, v344, v345);
																			break 'b99;
																		}
																	} else {
																		(v403, v404, v405, v406) = (v452, v451, v344, v345);
																		break 'b99;
																	}
																} else {
																	(v403, v404, v405, v406) = (v342, v343, v344, v345);
																	break 'b99;
																}
															} else {
																(v403, v404, v405, v406) = (v342, v343, v344, v345);
																break 'b99;
															}
														}
														v407 = bic_r(v357, v403);
														v408 = any(&v407);
														if v408 {
															v551 = bsl_r(v407, add_r(v341, splat(1u32 as u32)), v341);
															(v340, v341, v342, v343, v344, v345) = (v407, v551, v403, v404, v405, v406);
															continue 'l64;
														} else {
															(v348, v349, v350, v351) = (v403, v405, v404, v406);
															break 'b78;
														}
													} else {
														(v348, v349, v350, v351) = (v342, v344, v343, v345);
														break 'b78;
													}
												} else {
													(v348, v349, v350, v351) = (v342, v344, v343, v345);
													break 'b78;
												}
											}
											v352 = bic_r(v261, v348);
											v353 = any(&v352);
											if v353 {
												v555 = ceq_r(v349, splat(4294967295u32 as u32));
												v556 = and_r(v352, v555);
												v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v350);
												v558 = orr_r(v348, v556);
												v559 = bic_r(v352, v259);
												v560 = bic_r(v559, v558);
												v561 = any(&v560);
												if v561 {
													'b100: {
														v565 = ceq_r(v351, R([vdupq_n_u32(0); 1]));
														v566 = and_r(v560, v565);
														v568 = bsl_r(v566, add_r(v78, splat(1u32 as u32)), v78);
														v569 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v560, v275, v108, v109);
														v570 = bsl_w(v560, v569, v108);
														v571 = ld_u64(((cx.fp as u64).wrapping_add(13064)) as *const u8, iota(0), 48);
														v572 = ge64(splat64(4294967295u64 as u64), v109);
														v575 = and_r(v572, ge64(splat64(4294967295u64 as u64), v571));
														v576 = and_r(v560, v575);
														v578 = shr64(mul64(v109, v571), (16u64 as u32) % 64);
														v579 = bic_r(v560, v259);
														v580 = bic_r(v579, v576);
														v581 = any(&v580);
														if v581 {
															v585 = ge64(v109, v571);
															v586 = bic_r(v580, v585);
															v587 = bsl_w(v586, v571, v109);
															v588 = bsl_w(v586, v109, v571);
															v590 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v580, shr64(v587, (16u64 as u32) % 64), v588);
															v591 = bsl_w(v580, v590, v578);
															v594 = v591;
															break 'b100;
														} else {
															v594 = v578;
															break 'b100;
														}
													}
													'b108: {
														v595 = bsl_w(v560, v594, v109);
														if a7 {
															v600 = add64(a6, cat_w(add_r(add_r(v36, splat(88u32 as u32)), v349), R([vdupq_n_u32(0); 1])));
															v601 = ld_u32(((cx.fp as u64).wrapping_add(13096)) as *const u8, iota(0), 48);
															sta_u8(v600, v560, and_r(v601, splat(0xff)));
															v604 = add_r(v36, splat(152u32 as u32));
															v608 = add64(a6, cat_w(add_r(v604, mul_r(splat(4u32 as u32), v349)), R([vdupq_n_u32(0); 1])));
															v609 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															v611 = lt64(splat64(4294967295u64 as u64), v609);
															v612 = bic_r(v560, v611);
															v613 = ld_u64(((cx.fp as u64).wrapping_add(13080)) as *const u8, iota(0), 48);
															sta_u32(v608, v560, bsl_r(v612, (lo::<1, 2>(v613)), splat(4294967295u32 as u32)));
															v620 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v79), R([vdupq_n_u32(0); 1])));
															sta_u8(v620, v560, and_r(v349, splat(0xff)));
															break 'b108;
														} else {
															break 'b108;
														}
													}
													v626 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v349, R([vdupq_n_u32(0); 1]))), splat(63)));
													v628 = bsl_w(v560, orr_r(v80, v626), v80);
													v630 = bsl_w(v560, orr_r(v106, v626), v106);
													v632 = bsl_r(v560, add_r(v79, splat(1u32 as u32)), v79);
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v630, v557, v570, v595, v568, v632, v628);
													break 'b40;
												} else {
													(v265, v266, v267, v268, v269, v270, v271, v272) = (v558, v106, v557, v108, v109, v78, v79, v80);
													break 'b40;
												}
											} else {
												(v265, v266, v267, v268, v269, v270, v271, v272) = (v348, v106, v350, v108, v109, v78, v79, v80);
												break 'b40;
											}
										}
									}
								} else {
									(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
									break 'b40;
								}
							} else {
								(v265, v266, v267, v268, v269, v270, v271, v272) = (v104, v106, v107, v108, v109, v78, v79, v80);
								break 'b40;
							}
						}
						v273 = bic_r(v88, v265);
						(v72, v73, v74, v75, v76, v77, v78, v79, v80) = (v273, v266, v265, v267, v268, v269, v270, v271, v272);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v83 = bic_r(v7, v74);
			v84 = any(&v83);
			if v84 {
				'b29: {
					if a7 {
						if v84 {
							(v645, v646) = (0u32, v79);
							'l34: loop {
								'b47: {
									v647 = (v645 as u64);
									v651 = eq64(and_r(shr64(v80, (v647 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v652 = and_r(v83, v651);
									v653 = any(&v652);
									if v653 {
										v660 = add64(a6, cat_w(add_r(add_r(v36, splat(24u32 as u32)), v646), R([vdupq_n_u32(0); 1])));
										sta_u8(v660, v652, splat(((v645 as u8)) as u32));
										v664 = bsl_r(v652, add_r(v646, splat(1u32 as u32)), v646);
										v667 = v664;
										break 'b47;
									} else {
										v667 = v646;
										break 'b47;
									}
								}
								if v84 {
									v669 = v645.wrapping_add(1u32);
									if v84 {
										if ((v669 < 64u32)) {
											(v645, v646) = (v669, v667);
											continue 'l34;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					} else {
						break 'b29;
					}
				}
				sta_u64(a4, v83, v76);
				sta_u32(a5, v83, v78);
				sta_u32(a8, v83, v79);
				v643 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v75);
				v636 = v643;
				break 'b23;
			} else {
				v636 = v75;
				break 'b23;
			}
		}
		return v636;
	}
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64565074f0b3fe7(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v83: bool;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v85: R<1>;
	let mut v67: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v209: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v215: R<1>;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v242: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				if ((0u32 < a1)) {
					v32 = 0u32;
					'l6: loop {
						'b11: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 15] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i2decc09ad52d8ebe(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							} else {
								i5cca6d7b1ca35a2c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				(v80, v81, v82) = (v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l10: loop {
					'b18: {
						v83 = any(&v80);
						if v83 {
							v96 = clt_r(v81, splat(a1 as u32));
							v97 = and_r(v80, v96);
							v98 = any(&v97);
							if v98 {
								'b29: {
									v101 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v102 = cat_w(v81, R([vdupq_n_u32(0); 1]));
									v103 = mul64(v102, splat64(4u64 as u64));
									v104 = add64(v101, v103);
									v105 = lda_u32(v104, v97);
									v106 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v108 = lda_u32(add64(v106, v103), v97);
									v109 = clt_r(v105, v108);
									v110 = v109;
									v111 = and_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b33: {
											v115 = ceq_r(v82, splat(4294967295u32 as u32));
											v116 = v115;
											v117 = bic_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v129 = add64(a0, mul64(v102, splat64(80u64 as u64)));
												v130 = lda_u32(v104, v117);
												v131 = cat_w(v82, R([vdupq_n_u32(0); 1]));
												v133 = add64(a0, mul64(v131, splat64(80u64 as u64)));
												v136 = lda_u32(add64(v101, mul64(v131, splat64(4u64 as u64))), v117);
												v137 = iaba1a51d328c658d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v117, v129, v130, v133, v136);
												v138 = bsl_r(v117, v137, v115);
												v141 = v138;
												break 'b33;
											} else {
												v141 = v115;
												break 'b33;
											}
										}
										v142 = bsl_r(v111, v141, v109);
										v121 = v142;
										break 'b29;
									} else {
										v121 = v109;
										break 'b29;
									}
								}
								v122 = v121;
								v123 = and_r(v97, v122);
								v124 = bsl_r(v123, v81, v82);
								v125 = bic_r(v97, v76);
								v126 = any(&v125);
								if v126 {
									v145 = bsl_r(v125, add_r(v81, splat(1u32 as u32)), v81);
									(v80, v81, v82) = (v125, v145, v124);
									continue 'l10;
								} else {
									v85 = v124;
									break 'b18;
								}
							} else {
								v85 = v82;
								break 'b18;
							}
						} else {
							v85 = v82;
							break 'b18;
						}
					}
					'b32: {
						v86 = bic_r(v75, v76);
						v88 = ceq_r(v85, splat(4294967295u32 as u32));
						v89 = and_r(v86, v88);
						v90 = bsl_r(v89, v77, v78);
						v91 = orr_r(v76, v89);
						v92 = bic_r(v86, v91);
						v93 = any(&v92);
						if v93 {
							'b38: {
								v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
								v149 = cat_w(v85, R([vdupq_n_u32(0); 1]));
								v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
								v152 = lda_u32(v151, v92);
								sta_u32(v151, v92, add_r(v152, splat(1u32 as u32)));
								v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
								v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v92), R([vdupq_n_u32(0); 1]));
								v159 = v158;
								v160 = and_r(v92, v159);
								v161 = any(&v160);
								if v161 {
									'b41: {
										v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
										cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
										v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
										v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v173 = ceq_r(v171, splat(4294967295u32 as u32));
										v174 = bic_r(v160, v173);
										v175 = any(&v174);
										if v175 {
											v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
											v186 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
											v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
											v190 = v187;
											break 'b41;
										} else {
											v190 = splat64((0i64 as i64) as u64);
											break 'b41;
										}
									}
									v192 = bsl_r(v160, ne64(v190, a2), v158);
									v178 = v192;
									break 'b38;
								} else {
									v178 = v158;
									break 'b38;
								}
							}
							v179 = v178;
							v180 = and_r(v92, v179);
							v181 = bic_r(v92, v180);
							v182 = bic_r(v181, v91);
							v183 = any(&v182);
							if v183 {
								v194 = i22bdc127ebf27b31(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v85, a2, v152);
								v195 = v194;
								v196 = and_r(v182, v195);
								v197 = orr_r(v180, v196);
								v198 = bic_r(v182, v197);
								v199 = bic_r(v198, v91);
								v200 = any(&v199);
								if v200 {
									'b49: {
										if ((a3 != 0u64)) {
											(v211, v212) = (v199, splat(0u32 as u32));
											'l48: loop {
												'b54: {
													v213 = any(&v211);
													if v213 {
														v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
														v229 = clt_r(v212, v227);
														v230 = and_r(v211, v229);
														v231 = any(&v230);
														if v231 {
															v234 = add_r(a4, v77);
															v235 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, v212);
															i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
															v237 = bic_r(v230, v91);
															v238 = any(&v237);
															if v238 {
																v242 = bsl_r(v237, add_r(v212, splat(1u32 as u32)), v212);
																(v211, v212) = (v237, v242);
																continue 'l48;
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
												v215 = add_r(a4, v77);
												v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
												v218 = mul_r(splat(4u32 as u32), v215);
												{ let i = words1(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												i7164eb0c55e8eae1(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
												break 'b49;
											}
										} else {
											break 'b49;
										}
									}
									v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
									v164 = v209;
									break 'b32;
								} else {
									v164 = v77;
									break 'b32;
								}
							} else {
								v164 = v77;
								break 'b32;
							}
						} else {
							v164 = v77;
							break 'b32;
						}
					}
					v165 = bic_r(v75, v91);
					v166 = any(&v165);
					if v166 {
						(v75, v76, v77, v78) = (v165, v91, v164, v90);
						continue 'l7;
					} else {
						v30 = v90;
						break 'b5;
					}
				}
			}
		} else {
			v28 = i6d714f006634071d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie64704991a1a47bf(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ide34a0ecea19b750(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie6690075e0b0c950(cx: Cx) {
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
	i75b6a4579f91cd59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ix_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie67e24860a887d5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = ic690fbec347eaed6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

