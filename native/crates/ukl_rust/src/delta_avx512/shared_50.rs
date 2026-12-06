//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia59955c79dacef66(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v58, a0, v17, v46, 2u32);
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v65, a0, v17, v46, 3u32);
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v76, a0, v17, v46, 4u32);
									v81 = bsl_r(v76, eq64(v79, a5), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, a0, v17, v46, 5u32);
									v91 = bsl_r(v86, (lo::<1, 2>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i096b3a91dd643407(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia5a452f180b8fde3(cx: Cx) {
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
	id99549daf6f4834e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia66d4a0ffc48d536(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6898880ec64718b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v63: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14336);
		ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, false);
		v14 = (cx.fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v28 = (((v20 as u64)) as *const u32).read_unaligned();
		v29 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			v38 = (cx.fp as u64).wrapping_add(39936);
			core::ptr::copy((v11 as u64) as *const u8, (v38 as u64) as *mut u8, 216);
			v40 = (cx.fp as u64).wrapping_add(40120);
			v41 = (((v40 as u64)) as *const u64).read_unaligned();
			v43 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v43.wrapping_add(8u32);
			v45 = (cx.fp as u64).wrapping_add(25600);
			i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			v47 = (cx.fp as u64).wrapping_add(55808);
			core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
			v49 = (((v45 as u64)) as *const u32).read_unaligned();
			v50 = (cx.fp as u64).wrapping_add(32512);
			i75a994a4a26ba549(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v11);
			core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
			v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v55 = v49.wrapping_add(v54);
			core::ptr::copy((v19 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v57 = (((v30 as u64)) as *const u64).read_unaligned();
			v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v60 = v55.wrapping_mul(v59);
			if ((v44 > v60)) {
				v63 = v44;
				break 'b3;
			} else {
				v63 = v60;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ab3cd7d2fff58f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v63: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v128: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 16], &v3, 56);
		v30 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v31 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v36 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words1(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = i9af4b02fe48cab70(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = (cx.fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v63 as u64) as *mut u8, 56);
				v65 = (((v63 as u64)) as *const u64).read_unaligned();
				v66 = (cx.fp as u64).wrapping_add(19488);
				v67 = (((v66 as u64)) as *const u32).read_unaligned();
				v68 = add_r(splat(v67 as u32), a2);
				v72 = ld_u32((0u64.wrapping_add((v65 as u64))) as *const u8, ix_on(v57, v68), 4);
				v73 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, a6, a6);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = i0b94128e0dc9d441(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 1])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), [(v27 as u64); 16], &v124, 56);
											v132 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = i756d1a6f8b625952(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = ie3357cfa1ebf3456(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v170, a0, a1, orr_r(v102, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									(v83, v84, v85, v86, v87) = (v147, v187, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v61 = a6;
			break 'b5;
		}
	}
	return v61;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6d7b9c92d9d92af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v20: u32;
	let mut v25: u32;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = icddd7b450fa1db79(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = v18;
			break 'b3;
		} else {
			v20 = i0d1b43e00198776c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			if ((v20 > 1u32)) {
				v25 = a3.wrapping_add(1u32);
				v23 = v25;
				break 'b3;
			} else {
				v23 = 4294967295u32;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `sk_end_few`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6de13142dd315c4(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v8: R<1>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: i64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: i64;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v76: bool;
	let mut v98: u32;
	let mut v96: bool;
	let mut v84: R<1>;
	let mut v86: u32;
	let mut v99: u64;
	let mut v107: u64;
	let mut v109: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v114: u32;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v184: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v186: u32;
	let mut v198: R<1>;
	let mut v212: i64;
	let mut v142: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: i64;
	let mut v194: i64;
	let mut v215: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v151: R<1>;
	let mut v154: R<2>;
	let mut v155: i64;
	let mut v158: i64;
	let mut v159: u64;
	let mut v160: i64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v204: u32;
	let mut v217: u64;
	let mut v167: u32;
	let mut v226: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u64;
	let mut v240: i64;
	let mut v242: i64;
	let mut v260: u32;
	let mut v252: u32;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v265: u8;
	let mut v268: u64;
	let mut v276: u32;
	'b4: {
		v8 = k;
		v29 = and_r(a1, splat64(((!(4095i64 as i64))) as u64));
		v30 = a0.wrapping_add(16u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v32 = (v31 as u32);
		v33 = ge64s(a1, splat64((0i64 as i64) as u64));
		v36 = and_r(v33, lt64(a1, splat64(4294967296u64 as u64)));
		v37 = (0u32 < v32);
		if v37 {
			(v39, v40, v41) = (v36, 0u32, v36);
			'l3: loop {
				'b11: {
					v42 = v39;
					v43 = and_r(v8, v42);
					v44 = a0.wrapping_add(1360u64);
					v48 = v44.wrapping_add((((v40 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
					v49 = (((base_on(&v43, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v51 = and_r(v39, ge64s(splat64(v49 as u64), v29));
					v52 = v51;
					v53 = and_r(v8, v52);
					v54 = (((base_on(&v53, (v48 as u64)) as u64)) as *const i64).read_unaligned();
					v57 = and_r(v51, lt64s(sub64(splat64(v54 as u64), v29), splat64((4096i64 as i64) as u64)));
					v58 = v41;
					v59 = and_r(v8, v58);
					v60 = any(&v59);
					if v60 {
						'b15: {
							v71 = (((v48 as u64)) as *const i64).read_unaligned();
							v72 = (v71 >= (0i64 as i64));
							if v72 {
								v80 = bsl_r(v59, splat(if ((((v71 as u64)) < 4294967296u64)) { u32::MAX } else { 0 }), splat(if v72 { u32::MAX } else { 0 }));
								v83 = v80;
								break 'b15;
							} else {
								v83 = splat(if v72 { u32::MAX } else { 0 });
								break 'b15;
							}
						}
						v84 = bsl_r(v59, v83, v41);
						v75 = v84;
						break 'b11;
					} else {
						v75 = v41;
						break 'b11;
					}
				}
				v76 = any(&v8);
				if v76 {
					v86 = v40.wrapping_add(1u32);
					if v76 {
						if ((v86 < v32)) {
							(v39, v40, v41) = (v57, v86, v75);
							continue 'l3;
						} else {
							(v62, v63) = (v57, v75);
							break 'b4;
						}
					} else {
						(v62, v63) = (v57, v75);
						break 'b4;
					}
				} else {
					(v62, v63) = (v57, v75);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v36, v36);
			break 'b4;
		}
	}
	'b14: {
		v64 = v62;
		v65 = and_r(v8, v64);
		v66 = bic_r(v8, v64);
		v67 = any(&v65);
		if v67 {
			'b19: {
				if v67 {
					v98 = 0u32;
					'l18: loop {
						v99 = a0.wrapping_add(2384u64);
						(((v99.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v67 {
							v114 = v98.wrapping_add(1u32);
							if v67 {
								if ((v114 < 4096u32)) {
									v98 = v114;
									continue 'l18;
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					}
				} else {
					break 'b19;
				}
			}
			'b36: {
				(((a0.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned((l64(v29)[last(&v65)] as i64));
				v107 = a0.wrapping_add(32u64);
				(((v107 as u64)) as *mut u64).write_unaligned(0u64);
				v109 = a0.wrapping_add(40u64);
				(((v109 as u64)) as *mut u64).write_unaligned(0u64);
				if v67 {
					if v37 {
						v122 = 0u32;
						'l42: loop {
							'b53: {
								v123 = a0.wrapping_add(1360u64);
								v126 = v123.wrapping_add((((v122 as u64)).wrapping_mul(16u64)));
								v127 = v126.wrapping_add(8u64);
								v128 = (((v127 as u64)) as *const i64).read_unaligned();
								if ((v128 > (0i64 as i64))) {
									v142 = 1u32;
									break 'b53;
								} else {
									v142 = 0u32;
									break 'b53;
								}
							}
							v143 = (v142 as u64);
							v144 = (((v107 as u64)) as *const u64).read_unaligned();
							(((v107 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
							v147 = a0.wrapping_add(2384u64);
							v149 = (((v126.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v151 = lo::<1, 2>(sub64(splat64(v149 as u64), v29));
							v154 = add64(splat64(v147 as u64), mul64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v155 = (((v127 as u64)) as *const i64).read_unaligned();
							{ let i = words1(v151); stj_u32(v65, splat(((v155 as u32)) as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v158 = (((v127 as u64)) as *const i64).read_unaligned();
							v159 = (v158 as u64);
							v160 = (((v127 as u64)) as *const i64).read_unaligned();
							v162 = v159.wrapping_mul(((v160 as u64)));
							v163 = (((v109 as u64)) as *const u64).read_unaligned();
							(((v109 as u64)) as *mut u64).write_unaligned(v163.wrapping_add(v162));
							if v67 {
								v167 = v122.wrapping_add(1u32);
								if v67 {
									if ((v167 < v32)) {
										v122 = v167;
										continue 'l42;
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
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v131 = i03434eea15c775fb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v65, a0, a1, a2);
			(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
			(((v30 as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			break 'b14;
		} else {
			break 'b14;
		}
	}
	v96 = any(&v66);
	if v96 {
		'b39: {
			v175 = v63;
			v176 = and_r(v66, v175);
			v177 = bic_r(v66, v175);
			v178 = any(&v176);
			if v178 {
				'b45: {
					ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0);
					if v178 {
						if v37 {
							v186 = 0u32;
							'l50: loop {
								v187 = a0.wrapping_add(1360u64);
								v190 = v187.wrapping_add((((v186 as u64)).wrapping_mul(16u64)));
								v192 = (((v190.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v194 = (((v190.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								i777ce92c617f84b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, v192, ((v194 as u64)));
								if v178 {
									v204 = v186.wrapping_add(1u32);
									if v178 {
										if ((v204 < v32)) {
											v186 = v204;
											continue 'l50;
										} else {
											break 'b45;
										}
									} else {
										break 'b45;
									}
								} else {
									break 'b45;
								}
							}
						} else {
							break 'b45;
						}
					} else {
						break 'b45;
					}
				}
				v198 = i96ed1fe416c2bd52(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, a0, a1, a2);
				break 'b39;
			} else {
				break 'b39;
			}
		}
		v184 = any(&v177);
		if v184 {
			'b57: {
				v212 = (a0 as i64);
				if v184 {
					v215 = 0u32;
					'l56: loop {
						v217 = ((v212 as u64)).wrapping_add(51536u64);
						(((v217.wrapping_add((((v215 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v184 {
							v226 = v215.wrapping_add(1u32);
							if v184 {
								if ((v226 < 8192u32)) {
									v215 = v226;
									continue 'l56;
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						} else {
							break 'b57;
						}
					}
				} else {
					break 'b57;
				}
			}
			'b74: {
				if v184 {
					if v37 {
						v234 = 0u32;
						'l79: loop {
							v235 = a0.wrapping_add(1360u64);
							v238 = v235.wrapping_add((((v234 as u64)).wrapping_mul(16u64)));
							v240 = (((v238.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
							v242 = (((v238.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
							i7a3f49b9df624ce5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, v240, ((v242 as u64)));
							if v184 {
								v252 = v234.wrapping_add(1u32);
								if v184 {
									if ((v252 < v32)) {
										v234 = v252;
										continue 'l79;
									} else {
										break 'b74;
									}
								} else {
									break 'b74;
								}
							} else {
								break 'b74;
							}
						}
					} else {
						break 'b74;
					}
				} else {
					break 'b74;
				}
			}
			'b85: {
				i99aa1d748aae770f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v177, a0, a1, a2);
				if v184 {
					v260 = 0u32;
					'l84: loop {
						v261 = (v212 as u64);
						v262 = v261.wrapping_add(80u64);
						v264 = v262.wrapping_add(((v260 as u64)));
						v265 = i09a001baea42c96c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v177, v261, v260);
						(((v264 as u64)) as *mut u8).write_unaligned(v265);
						if v184 {
							v276 = v260.wrapping_add(1u32);
							if v184 {
								if ((v276 < 256u32)) {
									v260 = v276;
									continue 'l84;
								} else {
									break 'b85;
								}
							} else {
								break 'b85;
							}
						} else {
							break 'b85;
						}
					}
				} else {
					break 'b85;
				}
			}
			v268 = (v212 as u64);
			(((v268.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
			(((v268.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_fn_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia6ed5150b631c350(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: u32;
	let mut v28: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	(v16, v17, v18, v19) = (v0, 0u32, splat(v10 as u32), v5);
	'l1: loop {
		'b4: {
			v21 = 1200u32.wrapping_add(16u32.wrapping_mul(v17));
			v25 = (((base_on(&v16, (a0.wrapping_add(((v21.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
			v26 = (v25 != 0u32);
			if v26 {
				v33 = bsl_r(v16, eq64(splat64(((v25 as i64)) as u64), a1), splat(if v26 { u32::MAX } else { 0 }));
				v36 = v33;
				break 'b4;
			} else {
				v36 = splat(if v26 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b7: {
			v37 = v36;
			v38 = and_r(v16, v37);
			v39 = any(&v38);
			if v39 {
				v44 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v48 = bsl_r(v38, ceq_r(splat(((v44.wrapping_shr(8u32 as u32) & 255u32)) as u32), a2), v36);
				v51 = v48;
				break 'b7;
			} else {
				v51 = v36;
				break 'b7;
			}
		}
		'b12: {
			v52 = v51;
			v53 = and_r(v16, v52);
			v54 = bsl_r(v53, splat(v17 as u32), v18);
			v55 = orr_r(v19, v53);
			v56 = bic_r(v16, v55);
			v57 = any(&v56);
			if v57 {
				v59 = v17.wrapping_add(1u32);
				if v57 {
					if ((v59 < 99u32)) {
						(v16, v17, v18, v19) = (v56, v59, v54, v55);
						continue 'l1;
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
		v28 = bic_r(v0, v55);
		return bsl_r(v28, splat(4294967295u32 as u32), v54);
	}
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia72173c5cf72712e(cx: Cx) {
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
	iac973580d79833ed(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7300ad2ad410409(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	v1 = k;
	v9 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
	v11 = lo::<1, 2>(shr64(v9, (32u64 as u32) % 64));
	v13 = i6f628ccb328c4c0a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, (lo::<1, 2>(v9)), 0u32, 1u32, a3);
	v15 = clt_r(v13, splat(1u32 as u32));
	v16 = bic_r(v1, v15);
	v19 = cgt_r(bsl_r(v16, v13, splat(1u32 as u32)), splat(1u32 as u32));
	v20 = bic_r(v1, v19);
	return bsl_r(v20, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia737f46827c14972(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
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
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v39 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v44 = lda_u32(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v2);
			v48 = lda_u32(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i10a3085794c25439(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v51);
				v63 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i1cd7acb996fe9116(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia78a97c35b133b86(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: u64;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<2>;
	let mut v128: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u64;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: u64;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v212: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v213: R<1>;
	let mut v267: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v269: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v316: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v40 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v6);
		v41 = ceq_r(v40, splat(6u32 as u32));
		v44 = orr_r(v41, ceq_r(v40, splat(8u32 as u32)));
		v45 = and_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			v49 = ne64(a11, splat64(0u64 as u64));
			v50 = and_r(v45, v49);
			v51 = any(&v50);
			if v51 {
				i9771db7cd48d6d80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
				(v54, v55) = (v45, 1u32);
				break 'b5;
			} else {
				(v54, v55) = (v45, 1u32);
				break 'b5;
			}
		} else {
			(v54, v55) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			'b13: {
				v62 = add64(a7, splat64(324u64 as u64));
				v63 = lda_u32(v62, v56);
				v70 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
				v72 = lda_u32(add64(a1, splat64(488u64 as u64)), v56);
				v77 = lda_u32(add64(a1, cat_w(add_r(v72, mul_r(splat(4u32 as u32), v70)), R([vdupq_n_u32(0); 1]))), v56);
				v81 = lda_u32(add64(a1, cat_w(add_r(v77, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
				v83 = cne_r(v81, splat(0u32 as u32));
				v84 = and_r(v56, v83);
				v85 = any(&v84);
				if v85 {
					'b14: {
						v90 = fla((cx.fp as u64).wrapping_add(41728), 288);
						v91 = (l64(a0)[first(&v84) & 15] as u64);
						v93 = eq64(a0, splat64(v91 as u64));
						v94 = bic_r(v84, v93);
						v95 = (l64(a1)[first(&v84) & 15] as u64);
						v97 = eq64(a1, splat64(v95 as u64));
						v98 = bic_r(v84, v97);
						v99 = orr_r(v94, v98);
						v100 = (l64(a4)[first(&v84) & 15] as u64);
						v102 = eq64(a4, splat64(v100 as u64));
						v103 = bic_r(v84, v102);
						v104 = orr_r(v99, v103);
						v105 = (l64(a7)[first(&v84) & 15] as u64);
						v107 = eq64(a7, splat64(v105 as u64));
						v108 = bic_r(v84, v107);
						v109 = orr_r(v104, v108);
						v110 = (l64(a6)[first(&v84) & 15] as u64);
						v112 = eq64(a6, splat64(v110 as u64));
						v113 = bic_r(v84, v112);
						v114 = orr_r(v109, v113);
						v115 = any(&v114);
						if v115 {
							ia0f35db14d15cc8b(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v124 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						} else {
							i632d3887dfc1923a(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, v91, v95, v100, v105, a8, v110, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v128 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						}
					}
					v131 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(41728), &v84, 288);
					v133 = fla((cx.fp as u64).wrapping_add(10240), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v84, 288);
					v135 = i11021a63d62f5c66(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v84, v133, a5, a9, a11, a12);
					v136 = bsl_r(v84, v135, splat(v55 as u32));
					v137 = orr_r(v54, v84);
					(v118, v119) = (v137, v136);
					break 'b13;
				} else {
					(v118, v119) = (v54, splat(v55 as u32));
					break 'b13;
				}
			}
			v120 = bic_r(v56, v118);
			v121 = any(&v120);
			if v121 {
				'b19: {
					v139 = lda_u32(v62, v120);
					v146 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v139, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
					v147 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v149 = lda_u64(add64(a6, splat64(24u64 as u64)), v120);
					v150 = fla((cx.fp as u64).wrapping_add(25344), 176);
					v151 = (l64(a0)[first(&v120) & 15] as u64);
					v153 = eq64(a0, splat64(v151 as u64));
					v154 = bic_r(v120, v153);
					v155 = (l64(a2)[first(&v120) & 15] as u64);
					v157 = eq64(a2, splat64(v155 as u64));
					v158 = bic_r(v120, v157);
					v159 = orr_r(v154, v158);
					v160 = (l64(a3)[first(&v120) & 15] as u64);
					v162 = eq64(a3, splat64(v160 as u64));
					v163 = bic_r(v120, v162);
					v164 = orr_r(v159, v163);
					v165 = (l64(v149)[first(&v120) & 15] as u64);
					v167 = eq64(v149, splat64(v165 as u64));
					v168 = bic_r(v120, v167);
					v169 = orr_r(v164, v168);
					v170 = any(&v169);
					if v170 {
						i73d9b8bf0c0bf679(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a0, a2, v146, a3, v149);
						v174 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					} else {
						i3dc1cfd586422c70(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, splat64(v151 as u64), v155, v146, v160, v165);
						v178 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					}
				}
				'b22: {
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v120, 176);
					v188 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v146), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
					v189 = v188;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v121 {
								'b36: {
									if ((a10 == 3u32)) {
										v250 = ieaa4aa5429aa2635(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v251 = lo::<1, 2>(v250);
										v253 = lo::<1, 2>(shr64(v250, (32u64 as u32) % 64));
										v254 = ib6736d69a2650eed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v253, v251);
										(v263, v264, v265, v266) = (v120, v254, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v267 = any(&v263);
												if v267 {
													v272 = cne_r(v264, splat(4294967295u32 as u32));
													v273 = and_r(v263, v272);
													v274 = any(&v273);
													if v274 {
														v277 = iab39364a61230a9b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, a1, v147, v189, a7, a8, a9, v264);
														v278 = v277;
														v279 = and_r(v273, v278);
														v280 = bsl_r(v279, splat(if true { u32::MAX } else { 0 }), v265);
														v281 = orr_r(v266, v279);
														v282 = bic_r(v273, v281);
														v283 = bic_r(v282, v118);
														v284 = any(&v283);
														if v284 {
															v287 = iacaf6c9c9993ea6e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v283, v147, v253, v251, v264);
															(v263, v264, v265, v266) = (v283, v287, v280, v281);
															continue 'l35;
														} else {
															v269 = v280;
															break 'b48;
														}
													} else {
														v269 = v265;
														break 'b48;
													}
												} else {
													v269 = v265;
													break 'b48;
												}
											}
											if v121 {
												v290 = and_r(v269, splat(1));
												v294 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v120);
												v300 = cne_r(v290, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v301 = bic_r(v120, v300);
												v302 = bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32));
												v261 = v302;
												break 'b36;
											} else {
												v261 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v256 = i37055e224a415e09(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v257 = v256;
										v258 = bic_r(v120, v257);
										v259 = bsl_r(v258, splat(0u32 as u32), splat(1u32 as u32));
										v261 = v259;
										break 'b36;
									}
								}
								if v121 {
									'b58: {
										v305 = ceq_r(v261, splat(1u32 as u32));
										v308 = and_r(v305, ne64(a11, splat64(0u64 as u64)));
										v309 = and_r(v120, v308);
										v310 = any(&v309);
										if v310 {
											i9771db7cd48d6d80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v316 = bsl_r(v120, v261, v119);
									v88 = v316;
									break 'b10;
								} else {
									v88 = v119;
									break 'b10;
								}
							} else {
								v88 = v119;
								break 'b10;
							}
						}
					}
				}
				v195 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v120);
				v196 = ieaa4aa5429aa2635(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
				v197 = lo::<1, 2>(v196);
				v199 = lo::<1, 2>(shr64(v196, (32u64 as u32) % 64));
				v200 = ib6736d69a2650eed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v199, v197);
				(v207, v208, v209) = (v120, v200, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v210 = any(&v207);
						if v210 {
							v216 = cne_r(v208, splat(4294967295u32 as u32));
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b45: {
									v221 = iab39364a61230a9b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, a1, v147, v189, a7, a8, a9, v208);
									v222 = v221;
									v223 = and_r(v217, v222);
									v224 = any(&v223);
									if v224 {
										'b51: {
											v228 = ne64(a11, splat64(0u64 as u64));
											v229 = and_r(v223, v228);
											v230 = any(&v229);
											if v230 {
												i9771db7cd48d6d80(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v229, a7, a8, a11, add_r(a12, v209), splat((1i64 as i32) as u32), v195, v208);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v242 = bsl_r(v223, add_r(v209, splat(1u32 as u32)), v209);
										v233 = v242;
										break 'b45;
									} else {
										v233 = v209;
										break 'b45;
									}
								}
								v234 = bic_r(v217, v118);
								v235 = any(&v234);
								if v235 {
									v244 = iacaf6c9c9993ea6e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v234, v147, v199, v197, v208);
									(v207, v208, v209) = (v234, v244, v233);
									continue 'l25;
								} else {
									v212 = v233;
									break 'b34;
								}
							} else {
								v212 = v209;
								break 'b34;
							}
						} else {
							v212 = v209;
							break 'b34;
						}
					}
					v213 = bsl_r(v120, v212, v119);
					v88 = v213;
					break 'b10;
				}
			} else {
				v88 = v119;
				break 'b10;
			}
		} else {
			v88 = splat(v55 as u32);
			break 'b10;
		}
	}
	return v88;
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

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c7afbb1405bc14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
				v61 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

