//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefcfae92e447470d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

/// `change_rows_change_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0244f60e651e693(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v125);
			ie5892c4377da514e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v7, v52, v69, false, v123, v126, 0u64, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if045a382479dc3fa(cx: Cx) {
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
	ica1fe147a9371018(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04dad1af271f43a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if08840865e1e898f(cx: Cx) {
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
	i6491d5ecdf948576(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0e41c0c7fae25c8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0e49dc794d81917(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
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
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v122: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v147: u32;
	let mut v166: R<1>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((cx.fp as u64).wrapping_add(22016), 5200);
			v136 = i1336482744f56846(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words1(v136)[first(&v151) & 15] as u32);
							v161 = ia5f9b8742e7ca3b8(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v166 = add_r(v142, splat(a31 as u32));
								(v141, v142, v143) = (v151, v166, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = i9ac18a9799858bd9(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v146, a30, a31, a27);
					if v86 {
						v169 = a28.wrapping_add(0u64);
						v170 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v85, v132, v147);
						(((v169 as u64)) as *mut u32).write_unaligned(v170);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v176 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v176 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v139)) {
						(v182, v183) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v184 = add_r(splat(v182 as u32), a30);
								v186 = clt_r(v184, splat(v139 as u32));
								v187 = and_r(v7, v186);
								v188 = bic_r(v7, v186);
								v189 = any(&v187);
								if v189 {
									v194 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v197 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v187, v194), 1);
									v198 = (words1(v136)[first(&v187) & 15] as u32);
									v199 = ia5f9b8742e7ca3b8(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v187, v135, v198, v197, 0u64, splat(0u32 as u32), (0i64 as i32));
									v202 = v199;
									break 'b32;
								} else {
									v202 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v203 = bsl_r(v188, splat(0u32 as u32), v202);
								v204 = fla((cx.fp as u64).wrapping_add(190464), 8);
								v205 = fla((cx.fp as u64).wrapping_add(190720), 8);
								i80e7224cce312de5(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v203, a30, a31, a27);
								v207 = fla((cx.fp as u64).wrapping_add(194560), 8);
								cpyb((cx.fp as u64).wrapping_add(190720), (cx.fp as u64).wrapping_add(194560), &v7, 8);
								cpyb((cx.fp as u64).wrapping_add(190464), (cx.fp as u64).wrapping_add(190720), &v7, 8);
								v211 = cne_r(v203, splat(0u32 as u32));
								v212 = and_r(v7, v211);
								v213 = any(&v212);
								if v213 {
									v216 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v219 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v212, v216), 1);
									v220 = add_r(splat(v176 as u32), v183);
									v221 = ld_u32(((cx.fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v220, v221);
									v223 = (cx.fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words1(v136)[first(&v212) & 15] as u32);
									v227 = ia5f9b8742e7ca3b8(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v212, v135, v226, v219, v132, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((cx.fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((cx.fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v183, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v182.wrapping_add(a31);
								if v233 {
									if ((v235 < v139)) {
										(v182, v183) = (v235, v232);
										continue 'l29;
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
		}
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0f35d90882ac8d6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v25: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v199: R<1>;
	let mut v215: u32;
	let mut v216: bool;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v219: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v238: u64;
	let mut v239: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v231: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v259: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v279: u32;
	let mut v281: u32;
	let mut v287: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v303: R<1>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v788: u32;
	let mut v789: R<2>;
	let mut v791: R<2>;
	let mut v321: u32;
	let mut v323: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v795: R<1>;
	let mut v796: u32;
	let mut v797: R<1>;
	let mut v326: u32;
	let mut v347: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v341: R<1>;
	let mut v798: bool;
	let mut v949: R<1>;
	let mut v950: u32;
	let mut v951: R<1>;
	let mut v354: u32;
	let mut v360: u32;
	let mut v361: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v800: R<1>;
	let mut v952: bool;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v814: u32;
	let mut v815: bool;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: bool;
	let mut v954: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v431: bool;
	let mut v818: u32;
	let mut v825: u32;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u32;
	let mut v855: u32;
	let mut v859: R<2>;
	let mut v962: u32;
	let mut v963: bool;
	let mut v375: u32;
	let mut v381: u32;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v863: R<1>;
	let mut v864: u32;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v971: R<1>;
	let mut v967: bool;
	let mut v969: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v433: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: u32;
	let mut v441: u32;
	let mut v442: u32;
	let mut v456: R<1>;
	let mut v457: u32;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v836: u32;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v867: bool;
	let mut v939: u32;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v976: bool;
	let mut v1003: u32;
	let mut v1004: R<2>;
	let mut v1006: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v405: R<1>;
	let mut v460: bool;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v979: u32;
	let mut v985: u64;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v1010: R<1>;
	let mut v1011: u32;
	let mut v1012: R<1>;
	let mut v409: R<2>;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: R<1>;
	let mut v416: u32;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v845: u32;
	let mut v875: u32;
	let mut v876: bool;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1013: bool;
	let mut v1126: u64;
	let mut v1127: u64;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v472: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v483: u32;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v464: bool;
	let mut v892: R<1>;
	let mut v880: u32;
	let mut v887: u32;
	let mut v890: R<1>;
	let mut v996: u32;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1015: R<1>;
	let mut v490: bool;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: bool;
	let mut v1029: u32;
	let mut v1030: bool;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v574: R<1>;
	let mut v575: u64;
	let mut v578: R<1>;
	let mut v581: R<1>;
	let mut v897: u32;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v1033: bool;
	let mut v1035: R<1>;
	let mut v1038: R<1>;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1060: R<2>;
	let mut v503: u32;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1042: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1064: R<1>;
	let mut v1065: u32;
	let mut v1066: R<1>;
	let mut v1067: R<2>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v508: bool;
	let mut v564: u32;
	let mut v586: u64;
	let mut v587: bool;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: bool;
	let mut v922: R<1>;
	let mut v923: R<2>;
	let mut v1046: u32;
	let mut v1068: bool;
	let mut v1118: u32;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v591: R<1>;
	let mut v927: u32;
	let mut v929: R<1>;
	let mut v930: u32;
	let mut v933: R<2>;
	let mut v924: R<1>;
	let mut v925: bool;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: bool;
	let mut v561: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v527: u32;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: R<1>;
	let mut v599: u32;
	let mut v936: u32;
	let mut v1076: u32;
	let mut v1077: bool;
	let mut v532: u32;
	let mut v535: u32;
	let mut v600: bool;
	let mut v1084: R<1>;
	let mut v1081: bool;
	let mut v1082: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: bool;
	let mut v539: bool;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v626: R<1>;
	let mut v627: u32;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v1092: u32;
	let mut v1098: u64;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1105: R<1>;
	let mut v1107: R<2>;
	let mut v1110: R<1>;
	let mut v1111: R<2>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: bool;
	let mut v623: u32;
	let mut v630: bool;
	let mut v1112: R<1>;
	let mut v1113: bool;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v547: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: bool;
	let mut v1115: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v646: u32;
	let mut v650: u32;
	let mut v653: R<1>;
	let mut v654: u32;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v670: u32;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v675: bool;
	let mut v779: u32;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v776: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v688: R<1>;
	let mut v693: u32;
	let mut v694: u64;
	let mut v696: u32;
	let mut v701: u32;
	let mut v704: u32;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v717: R<2>;
	let mut v720: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v730: R<2>;
	let mut v747: R<1>;
	let mut v748: u32;
	let mut v749: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: bool;
	let mut v764: u32;
	let mut v765: R<1>;
	let mut v769: R<1>;
	let mut v770: bool;
	let mut v754: R<1>;
	let mut v756: R<1>;
	let mut v773: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v25, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v25, v132);
		v134 = bic_r(v25, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v182);
				v185 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v185);
				v187 = (cx.fp as u64).wrapping_add(24320);
				idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32, v186);
				v189 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
				core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
				(v194, v195, v196) = (v150, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v197 = any(&v194);
						if v197 {
							v210 = splat(if ((v195 < v176)) { u32::MAX } else { 0 });
							v211 = and_r(v194, v210);
							v212 = any(&v211);
							if v212 {
								'b23: {
									v215 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172, v174);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172);
										v220 = bsl_r(v211, splat(if v219 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v211, v224);
								v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
								v228 = bic_r(v211, v149);
								v229 = any(&v228);
								if v229 {
									v231 = v195.wrapping_add(1u32);
									(v194, v195, v196) = (v228, v231, v227);
									continue 'l13;
								} else {
									v199 = v227;
									break 'b18;
								}
							} else {
								v199 = v196;
								break 'b18;
							}
						} else {
							v199 = v196;
							break 'b18;
						}
					}
					'b24: {
						v200 = (((v178 as u64)) as *const u32).read_unaligned();
						v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = cgt_r(v199, splat(0u32 as u32));
						v205 = v204;
						v206 = and_r(v150, v205);
						v207 = any(&v206);
						if v207 {
							v238 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v203 as u32), v199))), R([vdupq_n_u32(0); 1])))[first(&v206) & 15] as u64);
							v239 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v112, 14u32, v238);
							v241 = bsl_r(v206, splat(if ((!v239)) { u32::MAX } else { 0 }), v204);
							v244 = v241;
							break 'b24;
						} else {
							v244 = v204;
							break 'b24;
						}
					}
					v245 = v244;
					v246 = and_r(v150, v245);
					v247 = orr_r(v149, v246);
					v248 = bic_r(v150, v247);
					v249 = any(&v248);
					if v249 {
						'b31: {
							v251 = (((v178 as u64)) as *const u32).read_unaligned();
							v252 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v87, v251);
							v254 = (((v252.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v255 = (v254 != 0u32);
							if v255 {
								v259 = (((v252.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = (v259 == 0u32);
								v263 = v260;
								break 'b31;
							} else {
								v263 = v255;
								break 'b31;
							}
						}
						'b36: {
							v264 = splat(if v263 { u32::MAX } else { 0 });
							v265 = and_r(v248, v264);
							v266 = any(&v265);
							if v266 {
								'b38: {
									if v266 {
										(v274, v275, v276, v277) = (v265, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v279 = v174.wrapping_mul(8u32).wrapping_add(v275);
												v281 = (((base_on(&v274, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v287 = (((base_on(&v274, (v165.wrapping_add(((v281.wrapping_add(128u32.wrapping_mul(v279)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v290 = splat(if ((!((v287 != 0u32)))) { u32::MAX } else { 0 });
												v291 = and_r(v274, v290);
												v292 = bic_r(v274, v291);
												v293 = bic_r(v292, v247);
												v294 = any(&v293);
												if v294 {
													v303 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v276);
													v308 = (((v101.wrapping_add((((5u32.wrapping_add(v275) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v309 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v293, v87, v308);
													v311 = (((v309.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v311 == 810440018u32)) {
														v321 = (((v309.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v323 = bsl_r(v293, add_r(v277, splat(v321 as u32)), v277);
														(v315, v316) = (v303, v323);
														break 'b49;
													} else {
														(v315, v316) = (v303, v277);
														break 'b49;
													}
												} else {
													(v315, v316) = (v276, v277);
													break 'b49;
												}
											}
											v317 = bic_r(v274, v247);
											v318 = any(&v317);
											if v318 {
												v326 = v275.wrapping_add(1u32);
												if v318 {
													if ((v326 < 8u32)) {
														(v274, v275, v276, v277) = (v317, v326, v315, v316);
														continue 'l37;
													} else {
														(v296, v297) = (v316, v315);
														break 'b38;
													}
												} else {
													(v296, v297) = (v316, v315);
													break 'b38;
												}
											} else {
												(v296, v297) = (v316, v315);
												break 'b38;
											}
										}
									} else {
										(v296, v297) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v298 = bic_r(v265, v247);
								v299 = any(&v298);
								if v299 {
									(v336, v337, v338) = (v298, 0u32, v296);
									'l50: loop {
										'b64: {
											v339 = any(&v336);
											if v339 {
												v347 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v349 = splat(if ((v337 < v347)) { u32::MAX } else { 0 });
												v350 = and_r(v336, v349);
												v351 = any(&v350);
												if v351 {
													'b79: {
														v354 = 8u32.wrapping_mul(v337);
														v360 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v361 = (v360 != 4294967295u32);
														if v361 {
															v366 = bsl_r(v350, splat(if ((v360.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v361 { u32::MAX } else { 0 }));
															v369 = v366;
															break 'b79;
														} else {
															v369 = splat(if v361 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v370 = v369;
														v371 = and_r(v350, v370);
														v372 = any(&v371);
														if v372 {
															v375 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v381 = (((v165.wrapping_add(((v375.wrapping_add(128u32.wrapping_mul(v360)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v383 = bsl_r(v371, splat(if ((v381 != 0u32)) { u32::MAX } else { 0 }), v369);
															v386 = v383;
															break 'b100;
														} else {
															v386 = v369;
															break 'b100;
														}
													}
													'b126: {
														v387 = v386;
														v388 = and_r(v350, v387);
														v389 = any(&v388);
														if v389 {
															'b139: {
																v396 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v397 = fla((cx.fp as u64).wrapping_add(32256), 176);
																cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v87 as u64); 16], &v388, 176);
																v400 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
																v401 = bic_r(v388, v400);
																v402 = any(&v401);
																if v402 {
																	v409 = fla((cx.fp as u64).wrapping_add(38144), 80);
																	v410 = (l64(v397)[first(&v401) & 15] as u64);
																	i73d3ca0a68241ced(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v401, v410, v396);
																	v412 = (cx.fp as u64).wrapping_add(50176);
																	cpy(at((cx.fp as u64).wrapping_add(38144), iota(0), 80), [(v412 as u64); 16], &v401, 80);
																	v415 = ld_u32(((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v416 = (((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64).wrapping_add(first(&v401) as u64 * 80)) as *const u32).read_unaligned();
																	v417 = bsl_r(v401, splat(v416 as u32), splat(0u32 as u32));
																	v420 = v417;
																	break 'b139;
																} else {
																	v420 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v422 = bsl_r(v388, add_r(v338, v420), v338);
															v405 = v422;
															break 'b126;
														} else {
															v405 = v338;
															break 'b126;
														}
													}
													v406 = bic_r(v350, v247);
													v407 = any(&v406);
													if v407 {
														v424 = v337.wrapping_add(1u32);
														(v336, v337, v338) = (v406, v424, v405);
														continue 'l50;
													} else {
														v341 = v405;
														break 'b64;
													}
												} else {
													v341 = v338;
													break 'b64;
												}
											} else {
												v341 = v338;
												break 'b64;
											}
										}
										v342 = v297;
										v343 = and_r(v298, v342);
										v344 = any(&v343);
										if v344 {
											(v429, v430) = (v343, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v431 = any(&v429);
													if v431 {
														v446 = clt_r(v430, mul_r(splat(2u32 as u32), v341));
														v447 = and_r(v429, v446);
														v448 = any(&v447);
														if v448 {
															v452 = bsl_r(v447, mul_r(v430, splat(2u32 as u32)), v430);
															v453 = bic_r(v447, v247);
															(v429, v430) = (v453, v452);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v433 = bic_r(v343, v247);
												v435 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v430));
												v436 = add_r(v435, splat(4u32 as u32));
												v437 = add_r(v436, splat(160u32 as u32));
												v439 = (((base_on(&v433, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v441 = (((base_on(&v433, (v156.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v442 = v439.wrapping_add(v441);
												(v456, v457, v458, v459) = (v433, 0u32, splat(0u32 as u32), v437);
												'l114: loop {
													'b144: {
														v460 = any(&v456);
														if v460 {
															v467 = splat(if ((v457 < v442)) { u32::MAX } else { 0 });
															v468 = and_r(v456, v467);
															v469 = any(&v468);
															if v469 {
																v472 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v468, v156, v457);
																v474 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v479 = (((v156.wrapping_add(((v474.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as *const u32).read_unaligned();
																v483 = (((v156.wrapping_add(((v479.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v486, v487, v488, v489) = (v468, 1u32, v458, v459);
																'l151: loop {
																	'b170: {
																		v490 = any(&v486);
																		if v490 {
																			v498 = splat(if ((v487 < v483)) { u32::MAX } else { 0 });
																			v499 = and_r(v486, v498);
																			v500 = any(&v499);
																			if v500 {
																				'b190: {
																					v503 = i27ac92e985202ef3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487);
																					if ((v503 == 0u32)) {
																						(v513, v514) = (v488, v489);
																						break 'b190;
																					} else {
																						v508 = i6de0f1a2bf71f1d9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487, v503);
																						if ((!v508)) {
																							(v513, v514) = (v488, v489);
																							break 'b190;
																						} else {
																							if v500 {
																								'b219: {
																									v524 = (((v101.wrapping_add((((5u32.wrapping_add(((v503.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v525 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v87, v524);
																									v527 = (((v525.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v527 == 810440018u32)) {
																										v532 = (((v525.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v535 = v532;
																										break 'b219;
																									} else {
																										v535 = 0u32;
																										break 'b219;
																									}
																								}
																								(v537, v538) = (v499, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v539 = any(&v537);
																										if v539 {
																											v551 = clt_r(v538, splat(2u32.wrapping_mul(v535) as u32));
																											v552 = and_r(v537, v551);
																											v553 = any(&v552);
																											if v553 {
																												v557 = bsl_r(v552, mul_r(v538, splat(2u32 as u32)), v538);
																												v558 = bic_r(v552, v247);
																												(v537, v538) = (v558, v557);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v541 = bic_r(v499, v247);
																									v543 = bsl_r(v541, add_r(v488, splat(1u32 as u32)), v488);
																									v547 = bsl_r(v541, add_r(v489, mul_r(splat(4u32 as u32), add_r(v538, splat(v535 as u32)))), v489);
																									(v513, v514) = (v543, v547);
																									break 'b190;
																								}
																							} else {
																								(v513, v514) = (v488, v489);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v515 = bic_r(v499, v247);
																				v516 = any(&v515);
																				if v516 {
																					v561 = v487.wrapping_add(1u32);
																					(v486, v487, v488, v489) = (v515, v561, v513, v514);
																					continue 'l151;
																				} else {
																					(v492, v493) = (v513, v514);
																					break 'b170;
																				}
																			} else {
																				(v492, v493) = (v488, v489);
																				break 'b170;
																			}
																		} else {
																			(v492, v493) = (v488, v489);
																			break 'b170;
																		}
																	}
																	v494 = bic_r(v468, v247);
																	v495 = any(&v494);
																	if v495 {
																		v564 = v457.wrapping_add(1u32);
																		(v456, v457, v458, v459) = (v494, v564, v492, v493);
																		continue 'l114;
																	} else {
																		(v462, v463) = (v492, v493);
																		break 'b144;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b144;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b144;
														}
													}
													v464 = any(&v433);
													if v464 {
														'b171: {
															v568 = cgt_r(v462, splat(8u32 as u32));
															v569 = and_r(v433, v568);
															v570 = any(&v569);
															if v570 {
																{ let a = [(v252.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v569); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v575 = v112.wrapping_add(360u64);
																(((v575 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v578 = orr_r(v247, v569);
																v581 = v578;
																break 'b171;
															} else {
																v581 = v247;
																break 'b171;
															}
														}
														v582 = bic_r(v433, v581);
														v583 = any(&v582);
														if v583 {
															v586 = (l64(cat_w(v463, R([vdupq_n_u32(0); 1])))[first(&v582) & 15] as u64);
															v587 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v112, 15u32, v586);
															if ((!v587)) {
																v591 = orr_r(v581, v582);
																v270 = v591;
																break 'b36;
															} else {
																if v583 {
																	v594 = (((v181 as u64)) as *const u32).read_unaligned();
																	v595 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v87, v594);
																	(v598, v599) = (v582, 0u32);
																	'l216: loop {
																		'b226: {
																			v600 = any(&v598);
																			if v600 {
																				v609 = clt_r(splat(v599 as u32), v430);
																				v610 = and_r(v598, v609);
																				v611 = any(&v610);
																				if v611 {
																					(((v595.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v599)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v619 = bic_r(v610, v581);
																					v620 = any(&v619);
																					if v620 {
																						v623 = v599.wrapping_add(1u32);
																						(v598, v599) = (v619, v623);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v595.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																		{ let i = words1(v435); stj_u32(v582, v462, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v626, v627, v628, v629) = (v582, 0u32, splat(0u32 as u32), v437);
																		'l233: loop {
																			'b244: {
																				v630 = any(&v626);
																				if v630 {
																					v634 = splat(if ((v627 < v442)) { u32::MAX } else { 0 });
																					v635 = and_r(v626, v634);
																					v636 = any(&v635);
																					if v636 {
																						v639 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v635, v156, v627);
																						v641 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v646 = (((v156.wrapping_add(((v641.wrapping_add(4u32.wrapping_mul(v639)) as u64))) as u64)) as *const u32).read_unaligned();
																						v650 = (((v156.wrapping_add(((v646.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v653, v654, v655, v656) = (v635, 1u32, v628, v629);
																						'l245: loop {
																							'b252: {
																								v657 = any(&v653);
																								if v657 {
																									v665 = splat(if ((v654 < v650)) { u32::MAX } else { 0 });
																									v666 = and_r(v653, v665);
																									v667 = any(&v666);
																									if v667 {
																										'b257: {
																											v670 = i27ac92e985202ef3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654);
																											if ((v670 == 0u32)) {
																												(v680, v681) = (v655, v656);
																												break 'b257;
																											} else {
																												v675 = i6de0f1a2bf71f1d9(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654, v670);
																												if ((!v675)) {
																													(v680, v681) = (v655, v656);
																													break 'b257;
																												} else {
																													if v667 {
																														'b266: {
																															v685 = v670.wrapping_sub(1u32);
																															v686 = (v685 & 255u32);
																															v688 = add_r(v436, mul_r(splat(20u32 as u32), v655));
																															v693 = (((v101.wrapping_add((((5u32.wrapping_add(v686) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v694 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v87, v693);
																															v696 = (((v694.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v696 == 810440018u32)) {
																																v701 = (((v694.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v704 = v701;
																																break 'b266;
																															} else {
																																v704 = 0u32;
																																break 'b266;
																															}
																														}
																														(v706, v707) = (v666, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v708 = any(&v706);
																																if v708 {
																																	v737 = clt_r(v707, splat(2u32.wrapping_mul(v704) as u32));
																																	v738 = and_r(v706, v737);
																																	v739 = any(&v738);
																																	if v739 {
																																		v743 = bsl_r(v738, mul_r(v707, splat(2u32 as u32)), v707);
																																		v744 = bic_r(v738, v581);
																																		(v706, v707) = (v744, v743);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v710 = bic_r(v666, v581);
																															v711 = add_r(v688, splat(0u32 as u32));
																															{ let i = words1(v711); stj_u32(v710, splat(v686 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v715 = add_r(v688, splat(4u32 as u32));
																															v717 = add64(splat64(v595 as u64), cat_w(v715, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v715); stj_u32(v710, splat(v685.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v688, splat(8u32 as u32));
																															{ let i = words1(v720); stj_u32(v710, v707, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v724 = add_r(v688, splat(12u32 as u32));
																															{ let i = words1(v724); stj_u32(v710, v656, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v728 = add_r(v688, splat(16u32 as u32));
																															v730 = add64(splat64(v595 as u64), cat_w(v728, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v728); stj_u32(v710, add_r(v656, mul_r(splat(4u32 as u32), v707)), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v747, v748) = (v710, 0u32);
																															'l273: loop {
																																'b278: {
																																	v749 = any(&v747);
																																	if v749 {
																																		v759 = clt_r(splat(v748 as u32), v707);
																																		v760 = and_r(v747, v759);
																																		v761 = any(&v760);
																																		if v761 {
																																			v764 = 4u32.wrapping_mul(v748);
																																			v765 = add_r(v656, splat(v764 as u32));
																																			{ let i = words1(v765); stj_u32(v760, splat(0u32 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v769 = bic_r(v760, v581);
																																			v770 = any(&v769);
																																			if v770 {
																																				v773 = v748.wrapping_add(1u32);
																																				(v747, v748) = (v769, v773);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v754 = bsl_r(v710, add_r(v656, mul_r(splat(4u32 as u32), add_r(v707, splat(v704 as u32)))), v656);
																																v756 = bsl_r(v710, add_r(v655, splat(1u32 as u32)), v655);
																																(v680, v681) = (v756, v754);
																																break 'b257;
																															}
																														}
																													} else {
																														(v680, v681) = (v655, v656);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v682 = bic_r(v666, v581);
																										v683 = any(&v682);
																										if v683 {
																											v776 = v654.wrapping_add(1u32);
																											(v653, v654, v655, v656) = (v682, v776, v680, v681);
																											continue 'l245;
																										} else {
																											(v659, v660) = (v680, v681);
																											break 'b252;
																										}
																									} else {
																										(v659, v660) = (v655, v656);
																										break 'b252;
																									}
																								} else {
																									(v659, v660) = (v655, v656);
																									break 'b252;
																								}
																							}
																							v661 = bic_r(v635, v581);
																							v662 = any(&v661);
																							if v662 {
																								v779 = v627.wrapping_add(1u32);
																								(v626, v627, v628, v629) = (v661, v779, v659, v660);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v583 {
																				(((v252.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v430)[last(&v582)] as u32));
																				v270 = v581;
																				break 'b36;
																			} else {
																				v270 = v581;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v270 = v581;
																	break 'b36;
																}
															}
														} else {
															v270 = v581;
															break 'b36;
														}
													} else {
														v270 = v247;
														break 'b36;
													}
												}
											}
										} else {
											v270 = v247;
											break 'b36;
										}
									}
								} else {
									v270 = v247;
									break 'b36;
								}
							} else {
								v270 = v247;
								break 'b36;
							}
						}
						v271 = bic_r(v248, v270);
						v272 = any(&v271);
						if v272 {
							'b52: {
								if v272 {
									(v788, v789) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v795, v796, v797) = (v271, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v798 = any(&v795);
												if v798 {
													v809 = splat(if ((v796 < v176)) { u32::MAX } else { 0 });
													v810 = and_r(v795, v809);
													v811 = any(&v810);
													if v811 {
														'b92: {
															v814 = i78a118e65de6e04e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v810, v87, v156, v159, v162, v165, v177, v168, v171, v796, v172, v174);
															v815 = (v814 != 4294967295u32);
															if v815 {
																v818 = ica6518930628cafe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v810, v156, v165, v168, v796, v172);
																v825 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v818).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v828 = bsl_r(v810, splat(if ((v825.checked_rem(8u32).unwrap_or(0) == v788)) { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																v831 = v828;
																break 'b92;
															} else {
																v831 = splat(if v815 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v832 = v831;
															v833 = and_r(v810, v832);
															v834 = any(&v833);
															if v834 {
																v836 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v171, v814);
																v838 = bsl_r(v833, add_r(v797, splat(v836 as u32)), v797);
																v841 = v838;
																break 'b115;
															} else {
																v841 = v797;
																break 'b115;
															}
														}
														v842 = bic_r(v810, v270);
														v843 = any(&v842);
														if v843 {
															v845 = v796.wrapping_add(1u32);
															(v795, v796, v797) = (v842, v845, v841);
															continue 'l57;
														} else {
															v800 = v841;
															break 'b76;
														}
													} else {
														v800 = v797;
														break 'b76;
													}
												} else {
													v800 = v797;
													break 'b76;
												}
											}
											'b95: {
												v802 = ceq_r(v800, splat(0u32 as u32));
												v803 = and_r(v271, v802);
												v804 = bic_r(v271, v803);
												v805 = bic_r(v804, v270);
												v806 = any(&v805);
												if v806 {
													'b106: {
														v852 = (((v101.wrapping_add((((5u32.wrapping_add(v788) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v853 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v87, v852);
														v854 = (words1(v800)[first(&v805) & 15] as u32);
														v855 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v853, v854);
														if ((v855 == 4294967295u32)) {
															(v863, v864, v865, v866) = (v805, 0u32, splat(268435455u32 as u32), v789);
															break 'b106;
														} else {
															(v863, v864, v865, v866) = (v805, 0u32, splat(v855 as u32), v789);
															break 'b106;
														}
													}
													'l106: loop {
														v867 = any(&v863);
														if v867 {
															v870 = splat(if ((v864 < v176)) { u32::MAX } else { 0 });
															v871 = and_r(v863, v870);
															v872 = any(&v871);
															if v872 {
																'b154: {
																	v875 = i78a118e65de6e04e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v871, v87, v156, v159, v162, v165, v177, v168, v171, v864, v172, v174);
																	v876 = (v875 == 4294967295u32);
																	if v876 {
																		v892 = splat(if v876 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v880 = ica6518930628cafe(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v871, v156, v165, v168, v864, v172);
																		v887 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v880).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v890 = bsl_r(v871, splat(if ((v887.checked_rem(8u32).unwrap_or(0) != v788)) { u32::MAX } else { 0 }), splat(if v876 { u32::MAX } else { 0 }));
																		v892 = v890;
																		break 'b154;
																	}
																}
																'b172: {
																	v893 = v892;
																	v894 = bic_r(v871, v893);
																	v895 = any(&v894);
																	if v895 {
																		v897 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v894, v171, v875);
																		v899 = bsl_r(v894, splat(if ((v897 == 0u32)) { u32::MAX } else { 0 }), v892);
																		v902 = v899;
																		break 'b172;
																	} else {
																		v902 = v892;
																		break 'b172;
																	}
																}
																'b197: {
																	v903 = v902;
																	v904 = and_r(v871, v903);
																	v905 = bic_r(v871, v904);
																	v906 = bic_r(v905, v270);
																	v907 = any(&v906);
																	if v907 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v875).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v865)[last(&v906)] as u32));
																		v917 = cne_r(v865, splat(268435455u32 as u32));
																		v918 = and_r(v906, v917);
																		v919 = any(&v918);
																		if v919 {
																			v927 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v929 = bsl_r(v918, add_r(v865, splat(v927 as u32)), v865);
																			v930 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v933 = bsl_w(v918, add64(v866, splat64(((v930 as u64)) as u64)), v866);
																			(v922, v923) = (v929, v933);
																			break 'b197;
																		} else {
																			(v922, v923) = (v865, v866);
																			break 'b197;
																		}
																	} else {
																		(v922, v923) = (v865, v866);
																		break 'b197;
																	}
																}
																v924 = bic_r(v871, v270);
																v925 = any(&v924);
																if v925 {
																	v936 = v864.wrapping_add(1u32);
																	(v863, v864, v865, v866) = (v924, v936, v922, v923);
																	continue 'l106;
																} else {
																	v859 = v923;
																	break 'b95;
																}
															} else {
																v859 = v866;
																break 'b95;
															}
														} else {
															v859 = v866;
															break 'b95;
														}
													}
												} else {
													v859 = v789;
													break 'b95;
												}
											}
											if v272 {
												v939 = v788.wrapping_add(1u32);
												if v272 {
													if ((v939 < 8u32)) {
														(v788, v789) = (v939, v859);
														continue 'l51;
													} else {
														v791 = v859;
														break 'b52;
													}
												} else {
													v791 = v859;
													break 'b52;
												}
											} else {
												v791 = v859;
												break 'b52;
											}
										}
									}
								} else {
									v791 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v272 {
								(v949, v950, v951) = (v271, 0u32, splat(v203 as u32));
								'l67: loop {
									'b87: {
										v952 = any(&v949);
										if v952 {
											v957 = splat(if ((v950 < v176)) { u32::MAX } else { 0 });
											v958 = and_r(v949, v957);
											v959 = any(&v958);
											if v959 {
												'b109: {
													v962 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172, v174);
													v963 = (v962 == 4294967295u32);
													if v963 {
														v971 = splat(if v963 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v967 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172);
														v969 = bsl_r(v958, splat(if ((!v967)) { u32::MAX } else { 0 }), splat(if v963 { u32::MAX } else { 0 }));
														v971 = v969;
														break 'b109;
													}
												}
												'b135: {
													v972 = v971;
													v973 = and_r(v958, v972);
													v974 = bic_r(v958, v973);
													v975 = bic_r(v974, v270);
													v976 = any(&v975);
													if v976 {
														v979 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v985 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v979.wrapping_mul(v950).wrapping_add(3u32))) as u64)));
														(((v985 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v951))[last(&v975)] as u32));
														v989 = bsl_r(v975, add_r(v951, splat(1u32 as u32)), v951);
														v992 = v989;
														break 'b135;
													} else {
														v992 = v951;
														break 'b135;
													}
												}
												v993 = bic_r(v958, v270);
												v994 = any(&v993);
												if v994 {
													v996 = v950.wrapping_add(1u32);
													(v949, v950, v951) = (v993, v996, v992);
													continue 'l67;
												} else {
													v954 = v992;
													break 'b87;
												}
											} else {
												v954 = v951;
												break 'b87;
											}
										} else {
											v954 = v951;
											break 'b87;
										}
									}
									if v272 {
										'b123: {
											(((v252.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v954)[last(&v271)] as u32));
											if v272 {
												(v1003, v1004) = (0u32, v791);
												'l122: loop {
													(v1010, v1011, v1012) = (v271, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1013 = any(&v1010);
															if v1013 {
																v1024 = splat(if ((v1011 < v176)) { u32::MAX } else { 0 });
																v1025 = and_r(v1010, v1024);
																v1026 = any(&v1025);
																if v1026 {
																	'b173: {
																		v1029 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172, v174);
																		v1030 = (v1029 == v1003);
																		if v1030 {
																			v1033 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172);
																			v1035 = bsl_r(v1025, splat(if ((!v1033)) { u32::MAX } else { 0 }), splat(if v1030 { u32::MAX } else { 0 }));
																			v1038 = v1035;
																			break 'b173;
																		} else {
																			v1038 = splat(if v1030 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1039 = v1038;
																	v1040 = and_r(v1025, v1039);
																	v1042 = bsl_r(v1040, add_r(v1012, splat(1u32 as u32)), v1012);
																	v1043 = bic_r(v1025, v270);
																	v1044 = any(&v1043);
																	if v1044 {
																		v1046 = v1011.wrapping_add(1u32);
																		(v1010, v1011, v1012) = (v1043, v1046, v1042);
																		continue 'l136;
																	} else {
																		v1015 = v1042;
																		break 'b157;
																	}
																} else {
																	v1015 = v1012;
																	break 'b157;
																}
															} else {
																v1015 = v1012;
																break 'b157;
															}
														}
														'b176: {
															v1017 = ceq_r(v1015, splat(0u32 as u32));
															v1018 = and_r(v271, v1017);
															v1019 = bic_r(v271, v1018);
															v1020 = bic_r(v1019, v270);
															v1021 = any(&v1020);
															if v1021 {
																'b187: {
																	v1053 = (((v101.wrapping_add((((5u32.wrapping_add(v1003) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1054 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v87, v1053);
																	v1055 = (words1(v1015)[first(&v1020) & 15] as u32);
																	v1056 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v1054, v1055);
																	if ((v1056 == 4294967295u32)) {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(268435455u32 as u32), v1004);
																		break 'b187;
																	} else {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(v1056 as u32), v1004);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1068 = any(&v1064);
																	if v1068 {
																		v1071 = splat(if ((v1065 < v176)) { u32::MAX } else { 0 });
																		v1072 = and_r(v1064, v1071);
																		v1073 = any(&v1072);
																		if v1073 {
																			'b222: {
																				v1076 = iadcad4a70c075e40(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172, v174);
																				v1077 = (v1076 != v1003);
																				if v1077 {
																					v1084 = splat(if v1077 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1081 = i08b67f70a9ab31b0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172);
																					v1082 = bsl_r(v1072, splat(if v1081 { u32::MAX } else { 0 }), splat(if v1077 { u32::MAX } else { 0 }));
																					v1084 = v1082;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1085 = v1084;
																				v1086 = and_r(v1072, v1085);
																				v1087 = bic_r(v1072, v1086);
																				v1088 = bic_r(v1087, v270);
																				v1089 = any(&v1088);
																				if v1089 {
																					v1092 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1098 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1092.wrapping_mul(v1065).wrapping_add(3u32))) as u64)));
																					(((v1098 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1066))[last(&v1088)] as u32));
																					v1102 = cne_r(v1066, splat(268435455u32 as u32));
																					v1103 = and_r(v1088, v1102);
																					v1105 = bsl_r(v1103, add_r(v1066, splat(1u32 as u32)), v1066);
																					v1107 = bsl_w(v1103, add64(v1067, splat64(1u64 as u64)), v1067);
																					(v1110, v1111) = (v1105, v1107);
																					break 'b234;
																				} else {
																					(v1110, v1111) = (v1066, v1067);
																					break 'b234;
																				}
																			}
																			v1112 = bic_r(v1072, v270);
																			v1113 = any(&v1112);
																			if v1113 {
																				v1115 = v1065.wrapping_add(1u32);
																				(v1064, v1065, v1066, v1067) = (v1112, v1115, v1110, v1111);
																				continue 'l187;
																			} else {
																				v1060 = v1111;
																				break 'b176;
																			}
																		} else {
																			v1060 = v1067;
																			break 'b176;
																		}
																	} else {
																		v1060 = v1067;
																		break 'b176;
																	}
																}
															} else {
																v1060 = v1004;
																break 'b176;
															}
														}
														if v272 {
															v1118 = v1003.wrapping_add(1u32);
															if v272 {
																if ((v1118 < 8u32)) {
																	(v1003, v1004) = (v1118, v1060);
																	continue 'l122;
																} else {
																	v1006 = v1060;
																	break 'b123;
																}
															} else {
																v1006 = v1060;
																break 'b123;
															}
														} else {
															v1006 = v1060;
															break 'b123;
														}
													}
												}
											} else {
												v1006 = v791;
												break 'b123;
											}
										}
										if v272 {
											v1126 = v252.wrapping_add(344u64);
											v1127 = (((v1126 as u64)) as *const u64).read_unaligned();
											(((v1126 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1127 as u64), v1006))[last(&v271)] as u64));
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

/// `wave_map_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if10cfa02e1ee3fe2(cx: Cx) {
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
	i7b620f9cbc21e8c1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if11fbbc777158c4f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1262ca77a0d9f08(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `merge_stats_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if147289e8287f319(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(72704);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i47f5dbeed8c18096(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(75776), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(75776), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			icf6c154e9c638239(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(58880), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(58880), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(55808), 64);
			cpyb((cx.fp as u64).wrapping_add(55808), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			ie232ef1d4e2127b0(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(81920), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			v155 = fla((cx.fp as u64).wrapping_add(45824), 288);
			ia60f7b35004e20fc(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, v122, splat64(v140 as u64));
			v157 = fla((cx.fp as u64).wrapping_add(80896), 288);
			cpyb((cx.fp as u64).wrapping_add(45824), (cx.fp as u64).wrapping_add(80896), &v7, 288);
			i105bc21e700c217a(Cx { fp: cx.fp.wrapping_add(55808), ..cx }, v7, splat64(v140 as u64), v141, v155, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if16affe79daef3e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	'b5: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v18 = ceq_r(a1, splat(1u32 as u32));
			v19 = and_r(v0, v18);
			v20 = bic_r(v0, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v28 = ceq_r(a1, splat(2u32 as u32));
					v29 = and_r(v20, v28);
					v30 = any(&v29);
					if v30 {
						v33 = add64(a0, splat64(8u64 as u64));
						v34 = lda_u64(v33, v29);
						v35 = add64(a0, splat64(40u64 as u64));
						v36 = lda_u64(v33, v29);
						v37 = i1d2e28c256f88442(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v29, v34, v35, v36, a2);
						v38 = bsl_r(v29, v37, a2);
						v39 = orr_r(v19, v29);
						(v42, v43) = (v39, v38);
						break 'b8;
					} else {
						(v42, v43) = (v19, a2);
						break 'b8;
					}
				}
				v44 = bic_r(v20, v42);
				v46 = ceq_r(a1, splat(3u32 as u32));
				v47 = and_r(v44, v46);
				v48 = bsl_r(v47, splat(0u32 as u32), v43);
				v49 = orr_r(v42, v47);
				v50 = bic_r(v44, v49);
				v51 = bsl_r(v50, splat(4294967295u32 as u32), v48);
				v25 = v51;
				break 'b5;
			} else {
				v25 = a2;
				break 'b5;
			}
		} else {
			v23 = i7f800e952ac43d09(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, a2);
			v25 = v23;
			break 'b5;
		}
	}
	return v25;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if20bd8281ab156a8(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = i6558c13125d73d35(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = i931d9b60e741eafb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if22183491005fc79(cx: Cx) {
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
	i882be080b3796a77(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if245874995584f47(cx: Cx) {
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
	ib62b40ea12c81329(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2841456f390d445(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	v4 = k;
	v20 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v4);
	v22 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(15u32 as u32));
	v24 = i6f0d15b63bb22358(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v29 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v22), 8u32);
	v31 = cge_r(v22, splat(8u32 as u32));
	v32 = bic_r(v4, v31);
	v33 = (!0u64);
	return and_r(v29, bsl_w(v32, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v22, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v33 as u64)));
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2b366d342bdbda5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v30: u32;
	'b4: {
		v1 = k;
		v10 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
		v12 = (v10.wrapping_shr(32u64 as u32) as u32);
		v13 = (v10 as u32);
		v14 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
		v15 = (v14 as u32);
		if ((1u32 <= v13)) {
			(v18, v19) = (1u32, v15);
			'l3: loop {
				v22 = i973bc2c86ddd31e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v12, v18, 1u32, 2u32, a3.wrapping_sub(v13).wrapping_add(v18));
				v23 = v19.wrapping_add(v22);
				v24 = any(&v1);
				if v24 {
					v30 = v18.wrapping_add(1u32);
					if v24 {
						if ((v30 <= v13)) {
							(v18, v19) = (v30, v23);
							continue 'l3;
						} else {
							v26 = v23;
							break 'b4;
						}
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = v15;
			break 'b4;
		}
	}
	return v26;
}

