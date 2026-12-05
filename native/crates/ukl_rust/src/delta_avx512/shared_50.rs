//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9ad9b18643c1494(cx: Cx) {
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
	i605b3e3946963478(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c2f7182d9f0fe8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9e103a2b07008dc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = v17.wrapping_add(48u32);
	(v24, v25, v26) = (v2, splat(0u32 as u32), splat(v22 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, a2);
				v34 = and_r(v31, clt_r(v25, splat(v21 as u32)));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9e9e2e95a9f06f2(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v37: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v38: u32;
	let mut v56: R<1>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(15));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
		v11 = a2.checked_div(16u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let i = words1(v10); stj_u32(v19, splat(v16 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v43, v33), 4);
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v56 = bsl_r(v43, add_r(v33, splat(16u32 as u32)), v33);
								(v32, v33, v34) = (v43, v56, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words1(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `src_written`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f04f01bdb36707(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica41ef8627d7f143(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v21: R<1>;
	let mut v52: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(0), 104);
	cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((cx.fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(v14, v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v36 = add64(v33, mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v37 = lda_u32(v36, v29);
					v38 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a1, v37);
					v39 = lda_u32(v36, v29);
					v40 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v52 = bsl_r(v47, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15, v16) = (v47, v52, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb00f55747f46282(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i5aa43955fc0a59ea(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i8eb327fcf450ede1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i5aa43955fc0a59ea(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i349d20310ea7d6e7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `text_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb068b82b4bd40dd(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = i59e2c7dfde5f9d5a(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

/// `wv_xfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb288f2fe823f588(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v38: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v21 = false;
	v23 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v27, v28, v29, v30, v31, v32, v33) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v21 { u32::MAX } else { 0 }), v10, splat(if v21 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v27);
			if v34 {
				v41 = add_r(a1, splat(8u32 as u32));
				v44 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v27, v41), 1);
				v45 = bsl_r(v27, v44, v29);
				v47 = clt_r(v28, v45);
				v48 = and_r(v27, v47);
				v49 = any(&v48);
				if v49 {
					'b9: {
						v56 = bsl_r(v48, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v28)))), v30);
						v58 = add64(splat64(v23 as u64), cat_w(v56, R([vdupq_n_u32(0); 1])));
						v59 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v48, v56), 1);
						v61 = ceq_r(v59, splat(3u32 as u32));
						v62 = and_r(v48, v61);
						v63 = bic_r(v48, v61);
						v64 = any(&v62);
						if v64 {
							v67 = ie6b2adfc38d74d90(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, v28);
							v68 = add_r(v56, splat(4u32 as u32));
							v71 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v62, v68), 1);
							v74 = ie6b2adfc38d74d90(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v62, a0, v25, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v71.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v76 = ne64(v67, v74);
							v77 = and_r(v62, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v31);
							v79 = orr_r(v32, v77);
							(v82, v83) = (v78, v79);
							break 'b9;
						} else {
							(v82, v83) = (v31, v32);
							break 'b9;
						}
					}
					'b14: {
						v84 = any(&v63);
						if v84 {
							'b15: {
								v86 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v63, v56), 1);
								v87 = ceq_r(v86, splat(2u32 as u32));
								v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
								v92 = bsl_r(v63, orr_r(v89, ceq_r(v86, splat(5u32 as u32))), v33);
								v93 = v92;
								v94 = and_r(v63, v93);
								v95 = any(&v94);
								if v95 {
									v104 = ie6b2adfc38d74d90(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v25, a2, a3, a4, v28);
									v105 = i5599f14fd9ad33f5(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v94, a0, v56);
									v107 = bsl_r(v94, ne64(v104, v105), v92);
									v110 = v107;
									break 'b15;
								} else {
									v110 = v92;
									break 'b15;
								}
							}
							v111 = v110;
							v112 = and_r(v63, v111);
							v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v82);
							v114 = orr_r(v83, v112);
							(v98, v99, v100) = (v114, v113, v92);
							break 'b14;
						} else {
							(v98, v99, v100) = (v83, v82, v33);
							break 'b14;
						}
					}
					v101 = bic_r(v48, v98);
					v102 = any(&v101);
					if v102 {
						v117 = bsl_r(v101, add_r(v28, splat(1u32 as u32)), v28);
						(v27, v28, v29, v30, v31, v32, v33) = (v101, v117, v45, v56, v99, v98, v100);
						continue 'l1;
					} else {
						(v36, v37) = (v98, v99);
						break 'b6;
					}
				} else {
					(v36, v37) = (v32, v31);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v31);
				break 'b6;
			}
		}
		v38 = bic_r(v2, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb311cbd66d6183c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<1, 2>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 1])));
}

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb39801460eeb9ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i81644fe2d8c41d60(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `k0_args`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb7c1b87f35f9e2b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: i64;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0) & 15] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i8d40a63cef348363(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = iaac7dd73f2b3798d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i1d50b4bceaabca17(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, v74, v77, cat_w(v44, R([vdupq_n_u32(0); 1])));
									v80 = i71624cf98f8871fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = ifdde37bc85738160(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = i6d18665b4c46395c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `src_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb83128542780dd9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v28: R<1>;
	let mut v60: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v17 = (((v15.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	(v19, v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(v12 as u32), splat(v12 as u32), v6);
	'l1: loop {
		'b6: {
			v24 = any(&v19);
			if v24 {
				v32 = clt_r(v20, splat(v17 as u32));
				v33 = and_r(v19, v32);
				v34 = any(&v33);
				if v34 {
					v37 = add_r(splat(48u32 as u32), v20);
					v40 = ld_u8((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v33, v37), 1);
					v41 = v40;
					v42 = id0b44a0dc965c77f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a1, v41);
					v43 = id0b44a0dc965c77f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v33, a0, a2, v41);
					v45 = ne64(v42, v43);
					v46 = and_r(v33, v45);
					v48 = lt64s(v42, v43);
					v49 = and_r(v46, v48);
					v50 = bic_r(v46, v48);
					v52 = bsl_r(v50, splat((1i64 as i32) as u32), bsl_r(v49, splat((-1i64 as i32) as u32), v21));
					v53 = bsl_r(v46, v52, v22);
					v54 = orr_r(v23, v46);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v20, splat(1u32 as u32)), v20);
						(v19, v20, v21, v22, v23) = (v55, v60, v52, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v1, v26);
		return bsl_r(v28, splat((0i64 as i32) as u32), v27);
	}
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icba5d604087ff610(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = ie0c629c5561de43b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbec35f605d5e603(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			i13e56a98e35fa586(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbf2e2121cbf2d8f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = if48033fe8f2e1304(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wave_retract_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc11a035059a0f82(cx: Cx) {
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
	ifa7d21deb8745a70(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc3597f7b3e3114f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc53d83e9854af1a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = id7fb8f96af5ebd32(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_f17_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc6285edcd9e917d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = if2b366d342bdbda5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc9db2be8c7ecb0c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v233: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(143360);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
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
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v112 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(145920), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(145920), &v99, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v99, 208);
				v117 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v123 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(129536), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(129536), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(126464), 64);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(40960), 104);
				idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v133, v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(152064), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(152064), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v146 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v147 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v148 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v150 = lda_u32(add64(v144, splat64(36u64 as u64)), v99);
				v152 = cne_r(v150, splat(0u32 as u32));
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, v146, v148);
				v155 = fla((cx.fp as u64).wrapping_add(20152), 208);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(20152)) as *const u8, iota(0), 208);
				v157 = i36cec8d837045efd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v156);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v159 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v161 = lda_u32(add64(v159, splat64(4u64 as u64)), v99);
				v164 = clt_r(v80, mul_r(v157, v161));
				v165 = and_r(v99, v164);
				v166 = any(&v165);
				if v166 {
					v169 = fla((cx.fp as u64).wrapping_add(44544), 472);
					i2616944cffc7453f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v111, v129);
					v171 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(163328), &v165, 472);
					i3968540dbd974afc(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v165, v111, v129, v169, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v177 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v179 = lda_u32(add64(v177, splat64(0u64 as u64)), v99);
				v181 = clt_r(v80, v179);
				v182 = and_r(v99, v181);
				v183 = any(&v182);
				if v183 {
					i5c44361736e1da90(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v182, v111, v117, v129, v80);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v188 = fla((cx.fp as u64).wrapping_add(59648), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				v190 = fla((cx.fp as u64).wrapping_add(141824), 216);
				cpyb((cx.fp as u64).wrapping_add(59648), (cx.fp as u64).wrapping_add(141824), &v99, 216);
				v192 = ld_u32(((cx.fp as u64).wrapping_add(59648)) as *const u8, iota(0), 216);
				v193 = fla((cx.fp as u64).wrapping_add(66560), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
				cpyb((cx.fp as u64).wrapping_add(66560), (cx.fp as u64).wrapping_add(141824), &v99, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v198 = add_r(v192, v197);
				cpyb((cx.fp as u64).wrapping_add(126464), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v200 = ld_u64(((cx.fp as u64).wrapping_add(126464)) as *const u8, iota(0), 64);
				v202 = lda_u32(add64(v200, splat64(4u64 as u64)), v99);
				v205 = clt_r(v80, mul_r(v198, v202));
				v206 = and_r(v99, v205);
				v207 = any(&v206);
				if v207 {
					v209 = fla((cx.fp as u64).wrapping_add(73472), 472);
					i2616944cffc7453f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v206, v111, v129);
					v211 = fla((cx.fp as u64).wrapping_add(163328), 472);
					cpyb((cx.fp as u64).wrapping_add(73472), (cx.fp as u64).wrapping_add(163328), &v206, 472);
					i91cd43a22b001a0c(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v206, v129, v130, v209, v154, v80);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v216 = fla((cx.fp as u64).wrapping_add(88576), 216);
			i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
			cpyb((cx.fp as u64).wrapping_add(88576), (cx.fp as u64).wrapping_add(141824), &v99, 216);
			v219 = ld_u32(((cx.fp as u64).wrapping_add(88576)) as *const u8, iota(0), 216);
			v220 = fla((cx.fp as u64).wrapping_add(95488), 472);
			i2616944cffc7453f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, v129);
			v222 = fla((cx.fp as u64).wrapping_add(163328), 472);
			cpyb((cx.fp as u64).wrapping_add(95488), (cx.fp as u64).wrapping_add(163328), &v99, 472);
			v225 = ld_u32(((cx.fp as u64).wrapping_add(95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v229 = clt_r(v80, mul_r(v219, add_r(v225, splat(1u32 as u32))));
			v230 = and_r(v99, v229);
			v231 = any(&v230);
			if v231 {
				v233 = fla((cx.fp as u64).wrapping_add(110592), 472);
				i2616944cffc7453f(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v230, v111, v129);
				cpyb((cx.fp as u64).wrapping_add(110592), (cx.fp as u64).wrapping_add(163328), &v230, 472);
				i4b62071c73239dd7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v230, v129, v130, v233, v154, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccf1af52990d8169(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i8d06c08f4ea0c26c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = iee1281b472827f01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccfec5c5635d33a7(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = if0e41c0c7fae25c8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd1307a9823206bf(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v25: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v41: u64;
	let mut v43: bool;
	let mut v46: bool;
	let mut v34: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v10 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v12 = (((v10.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v10);
		if ((v12 < v13)) {
			(v16, v17) = (v12, v13);
			'l3: loop {
				'b9: {
					v19 = v16.wrapping_add(v17).checked_div(2u32).unwrap_or(0);
					v20 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v19, 0u32, 0u64);
					if ((((v20 as i64)) < a1)) {
						v29 = v19.wrapping_add(1u32);
						(v32, v33) = (v29, v17);
						break 'b9;
					} else {
						(v32, v33) = (v16, v19);
						break 'b9;
					}
				}
				v34 = any(&v1);
				if v34 {
					if ((v32 < v33)) {
						(v16, v17) = (v32, v33);
						continue 'l3;
					} else {
						v24 = v32;
						break 'b4;
					}
				} else {
					v24 = v32;
					break 'b4;
				}
			}
		} else {
			v24 = v12;
			break 'b4;
		}
	}
	'b10: {
		v25 = (v24 < v13);
		if v25 {
			v41 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, v10, 0u32, v24, 0u32, 0u64);
			v43 = (((v41 as i64)) == a1);
			v46 = v43;
			break 'b10;
		} else {
			v46 = v25;
			break 'b10;
		}
	}
	'b17: {
		if v46 {
			v50 = v24;
			break 'b17;
		} else {
			v50 = 4294967295u32;
			break 'b17;
		}
	}
	return v50;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd1ba2cb6214e5da(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: i64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v43: bool;
	let mut v50: bool;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v62: i64;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: i64;
	let mut v66: u32;
	let mut v68: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: u64;
	let mut v78: R<1>;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: i64;
	let mut v82: u32;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v97: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(7424);
	v19 = (cx.fp as u64).wrapping_add(9984);
	i2a6b26f4b294c44c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v15);
	v21 = (cx.fp as u64).wrapping_add(27136);
	core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
	core::ptr::copy((v19 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, a1, 0u32, v9, v13, v9, v10);
	'l1: loop {
		'b12: {
			'b4: {
				v32 = (cx.fp as u64).wrapping_add(7472);
				v33 = (((base_on(&v25, (v32 as u64)) as u64)) as *const u32).read_unaligned();
				v34 = (cx.fp as u64).wrapping_add(7468);
				v35 = (((base_on(&v25, (v34 as u64)) as u64)) as *const u32).read_unaligned();
				v36 = v33.wrapping_sub(v35);
				v37 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v25, v18);
				v38 = v36.wrapping_add(v37);
				if ((v26 < v38)) {
					break 'b4;
				} else {
					if ((v27.wrapping_add(1u32) == v17)) {
						break 'b4;
					} else {
						v50 = any(&v25);
						if v50 {
							v87 = if any(&v25) { v26.wrapping_sub(v38) } else { v26 };
							v88 = (cx.fp as u64).wrapping_add(7476);
							v89 = (((v88 as u64)) as *const u32).read_unaligned();
							v90 = (cx.fp as u64).wrapping_add(13312);
							i2a6b26f4b294c44c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v25, a0, v89);
							core::ptr::copy((v21 as u64) as *const u8, (v90 as u64) as *mut u8, 80);
							core::ptr::copy((v90 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
							(v78, v79, v80, v81, v82) = (v31, v87, v28, v29, v30);
							break 'b12;
						} else {
							(v78, v79, v80, v81, v82) = (v31, v26, v28, v29, v30);
							break 'b12;
						}
					}
				}
			}
			'b11: {
				if any(&v25) { (((a3 as u64)) as *mut u8).write_unaligned((((v26 >= v36)) as u8)); }
				v43 = ((((base_on(&v25, (a3 as u64)) as u64)) as *const u8).read_unaligned() != 0);
				if v43 {
					v52 = (cx.fp as u64).wrapping_add(7440);
					v53 = (((base_on(&v25, (v52 as u64)) as u64)) as *const u64).read_unaligned();
					v54 = (((base_on(&v25, (v52 as u64)) as u64)) as *const u64).read_unaligned();
					v56 = (((base_on(&v25, (v54.wrapping_add(8u64) as u64)) as u64)) as *const u32).read_unaligned();
					v57 = if any(&v25) { v56 } else { v28 };
					v60 = ia20bfae6ce418044(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v25, v53, 0u32, v57.wrapping_add(v26).wrapping_sub(v36), 1u32, 0u64);
					v62 = if any(&v25) { ((v60 as i64)) } else { v29 };
					v64 = if any(&v25) { ((v62 as u32)) } else { v30 };
					(v70, v71, v72) = (v64, v57, v62);
					break 'b11;
				} else {
					v66 = (((base_on(&v25, (v34 as u64)) as u64)) as *const u32).read_unaligned();
					v68 = if any(&v25) { v66.wrapping_add(v26) } else { v30 };
					(v70, v71, v72) = (v68, v28, v29);
					break 'b11;
				}
			}
			if any(&v25) { (((a2 as u64)) as *mut u32).write_unaligned(v70); }
			v74 = (cx.fp as u64).wrapping_add(15872);
			if any(&v25) { core::ptr::copy((v18 as u64) as *const u8, (v74 as u64) as *mut u8, 80); }
			v76 = orr_r(v31, v25);
			(v78, v79, v80, v81, v82) = (v76, v26, v71, v72, v70);
			break 'b12;
		}
		v83 = bic_r(v25, v78);
		v84 = any(&v83);
		if v84 {
			v97 = if any(&v83) { v27.wrapping_add(1u32) } else { v27 };
			if v84 {
				(v25, v26, v27, v28, v29, v30, v31) = (v83, v79, v97, v80, v81, v82, v78);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd2bc2e8d4ac24d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = i973bc2c86ddd31e3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd35f57b2842fa43(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i37ec507b748b6fd4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd812c1b647d2193(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v143 = i59643a14d180dbc9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdd51b17242f3683(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: bool;
	let mut v30: i64;
	let mut v33: i64;
	let mut v36: u32;
	let mut v37: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(32u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = i95a4361202d6cc47(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b11: {
						v25 = any(&v1);
						if v25 {
							v27 = ieadd29497a3f0626(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16);
							if v27 {
								v33 = if any(&v1) { v17.wrapping_add((1i64 as i64)) } else { v17 };
								v30 = v33;
								break 'b11;
							} else {
								v30 = v17;
								break 'b11;
							}
						} else {
							v30 = v17;
							break 'b11;
						}
					}
					if v25 {
						v36 = i6996bc01535fd315(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, v16);
						v37 = if any(&v1) { v36 } else { v16 };
						if v25 {
							if ((v37 != 4294967295u32)) {
								(v16, v17) = (v37, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

