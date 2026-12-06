//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ee15b9bde6a4d1e(cx: Cx) {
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
	ib3cdaabc3aed2cdf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_len`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f17a59eab2beca2(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v28: R<1>;
	v0 = k;
	v5 = 0u32;
	v6 = fla((cx.fp as u64).wrapping_add(768), 4);
	v8 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(1024), 4);
			v17 = i9cfd7a22d99963b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, a0, v6, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f5f72aabfaaa41a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v62: i64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v77: u64;
	let mut v78: i64;
	let mut v79: R<2>;
	let mut v80: i64;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v75: R<1>;
	let mut v105: u32;
	let mut v95: R<1>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v167: bool;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v182: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v175: R<2>;
	let mut v179: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v68 = cge_r(v36, v24);
									v69 = v68;
									v70 = bic_r(v32, v69);
									v71 = any(&v70);
									if v71 {
										v77 = a0.wrapping_add(24u64);
										v78 = (((v77 as u64)) as *const i64).read_unaligned();
										v79 = sub64(v51, splat64(v78 as u64));
										v80 = (((v77 as u64)) as *const i64).read_unaligned();
										v81 = ge64s(v51, splat64(v80 as u64));
										v83 = and_r(v81, ge64s(v79, splat64((0i64 as i64) as u64)));
										v86 = and_r(v83, lt64s(v79, splat64((4096i64 as i64) as u64)));
										v87 = bic_r(v70, v86);
										v91 = bsl_r(v70, cne_r(bsl_r(v87, splat(4294967295u32 as u32), (lo::<1, 2>(v79))), splat(4294967295u32 as u32)), v68);
										v94 = v91;
										break 'b20;
									} else {
										v94 = v68;
										break 'b20;
									}
								}
								v95 = bsl_r(v32, v94, splat(if v55 { u32::MAX } else { 0 }));
								v74 = v95;
								break 'b18;
							} else {
								v74 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v75 = bsl_r(v32, v74, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v75;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = icf7e59d117a7c558(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v62 = (a5 as i64);
					v64 = ceq_r(a3, splat(0u32 as u32));
					v65 = and_r(v32, v64);
					v66 = any(&v65);
					if v66 {
						((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v105 = ((((((v62 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					if ((v105 != 0u32)) {
						'b27: {
							if v44 {
								v113 = i023156818c29dc49(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v42, a0, v51);
								v116 = v113;
								break 'b27;
							} else {
								v116 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v117 = bsl_w(v43, splat64(0u64 as u64), v116);
						v120 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, (lo::<1, 2>(and_r(v117, splat64(65535u64 as u64)))), a3, a4, a5);
						v123 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, (lo::<1, 2>(shr64(v117, (16u64 as u32) % 64))), a3, a4, a5);
						v125 = eq64(v117, splat64(1u64 as u64));
						v126 = bic_r(v32, v125);
						v128 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v32, bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v66 {
							v130 = sub_r(v24, splat(v27 as u32));
							v132 = clt_r(v130, splat(a4 as u32));
							v133 = bic_r(v65, v132);
							v135 = cat_w(bsl_r(v133, splat(a4 as u32), v130), R([vdupq_n_u32(0); 1]));
							v136 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v136 as u64), v135))[last(&v65)] as u64));
							if ((v39 == 1u32)) {
								v142 = a0.wrapping_add(40u64);
								v143 = (v120 as u64);
								v146 = v143.wrapping_add((((v123 as u64)).wrapping_shl(16u64 as u32)));
								v147 = (((v142 as u64)) as *const u64).read_unaligned();
								(((v142 as u64)) as *mut u64).write_unaligned(v147.wrapping_add(v146));
								v150 = a0.wrapping_add(32u64);
								v151 = (v128 as u64);
								v152 = (((v150 as u64)) as *const u64).read_unaligned();
								(((v150 as u64)) as *mut u64).write_unaligned(v152.wrapping_add(v151));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v66 {
							v159 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v160 = bic_r(v65, v159);
							v162 = bsl_r(v160, splat(v27.wrapping_add(a4) as u32), v24);
							(v165, v166) = (v65, v27);
							'l28: loop {
								v167 = any(&v165);
								if v167 {
									v170 = clt_r(splat(v166 as u32), v162);
									v171 = and_r(v165, v170);
									v172 = any(&v171);
									if v172 {
										v175 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v171, a1, splat(v166 as u32), splat(a2 as u32));
										i5b2b43b13c6d9d31(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v171, a0, v175, 1u64);
										if v172 {
											v179 = v166.wrapping_add(1u32);
											(v165, v166) = (v171, v179);
											continue 'l28;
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
					}
				}
				if v33 {
					v182 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v182);
					continue 'l1;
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

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f64fb932c364b56(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v8: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<1>;
	let mut v132: R<2>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words1(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 15] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 36);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words1(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								i736206edced818bd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v161, v120, (lo::<1, 2>(v169)), v132);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v181 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v179 as u64))) as *const u8, iota(0), 36);
							v182 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
		}
	}
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f7b7698f98dd03e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fda94892b0e6959(cx: Cx) {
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
	i2c93609944a89a41(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ffabcf8c2fa1d03(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v42: R<1>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(v13)[first(&v36) & 15] as u32);
			v39 = (words1(a2)[first(&v36) & 15] as u32);
			v40 = i1794b5914ca40e6b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1022181d2a1d077a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: u32;
	let mut v179: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v228: u32;
	let mut v201: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v205: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v239: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v209: bool;
	let mut v224: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v250: u64;
	let mut v251: bool;
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v218: u32;
	let mut v260: u64;
	let mut v261: bool;
	let mut v222: R<1>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v281: u64;
	let mut v282: bool;
	let mut v291: u64;
	let mut v292: bool;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v328: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v399: bool;
	let mut v386: u32;
	let mut v350: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v352: R<1>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v410: u64;
	let mut v411: u32;
	let mut v418: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v361: u32;
	let mut v359: u32;
	let mut v428: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v366: u32;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v436: u32;
	let mut v442: u64;
	let mut v448: R<1>;
	let mut v450: u32;
	let mut v456: u64;
	let mut v462: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v382: u32;
	let mut v380: u32;
	let mut v464: u32;
	let mut v384: R<1>;
	v12 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v12, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v12, v112);
		v114 = bic_r(v12, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				v135 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v135);
				v138 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v138);
				v141 = (((v139.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v136.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v144 = 4u32.wrapping_add(v143);
				v145 = (((v84 as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				(((v146 as u64)) as *mut u32).write_unaligned(0u32);
				v148 = (cx.fp as u64).wrapping_add(22528);
				(((v148 as u64)) as *mut u32).write_unaligned(0u32);
				(v152, v153, v154, v155, v156, v157) = (v130, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v158 = any(&v152);
						if v158 {
							v166 = splat(if ((v153 < v141)) { u32::MAX } else { 0 });
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b25: {
									v172 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v179 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v172.wrapping_mul(v153).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v182 = splat(if ((v179.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
									v183 = and_r(v167, v182);
									v184 = bic_r(v167, v183);
									v185 = bic_r(v184, v129);
									v186 = any(&v185);
									if v186 {
										'b28: {
											v189 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145);
											if v189 {
												v201 = bsl_r(v185, add_r(v154, splat(((v179 & 268435455u32)) as u32)), v154);
												(v207, v208) = (v201, v155);
												break 'b28;
											} else {
												v205 = bsl_r(v185, add_r(v155, splat(((v179 & 268435455u32)) as u32)), v155);
												(v207, v208) = (v154, v205);
												break 'b28;
											}
										}
										v209 = ibd256bb8e36b0794(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145, v146, v148);
										if v209 {
											'b40: {
												v212 = bsl_r(v185, add_r(v156, splat(1u32 as u32)), v156);
												v213 = (((v148 as u64)) as *const u32).read_unaligned();
												if ((v213 == 4294967295u32)) {
													v220 = 0u32;
													break 'b40;
												} else {
													v218 = (((v148 as u64)) as *const u32).read_unaligned();
													v220 = v218;
													break 'b40;
												}
											}
											v222 = bsl_r(v185, add_r(v157, splat(v220 as u32)), v157);
											(v192, v193, v194, v195) = (v207, v208, v212, v222);
											break 'b25;
										} else {
											(v192, v193, v194, v195) = (v207, v208, v156, v157);
											break 'b25;
										}
									} else {
										(v192, v193, v194, v195) = (v154, v155, v156, v157);
										break 'b25;
									}
								}
								v196 = bic_r(v167, v129);
								v197 = any(&v196);
								if v197 {
									v224 = v153.wrapping_add(1u32);
									(v152, v153, v154, v155, v156, v157) = (v196, v224, v192, v193, v194, v195);
									continue 'l13;
								} else {
									(v160, v161, v162, v163) = (v193, v192, v194, v195);
									break 'b18;
								}
							} else {
								(v160, v161, v162, v163) = (v155, v154, v156, v157);
								break 'b18;
							}
						} else {
							(v160, v161, v162, v163) = (v155, v154, v156, v157);
							break 'b18;
						}
					}
					if v131 {
						'b31: {
							v228 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v228 != 0u32)) {
								v239 = 0u32;
								break 'b31;
							} else {
								v234 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v234);
								v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v239 = v237;
								break 'b31;
							}
						}
						v240 = v81.wrapping_add(28u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v241);
						v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v245 = 4u32.wrapping_mul(v144);
						v250 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v239 as u32), v160))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
						v251 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 4u32, v250);
						if ((!v251)) {
							return ;
						} else {
							if v131 {
								v260 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v244 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
								v261 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 7u32, v260);
								if ((!v261)) {
									return ;
								} else {
									if v131 {
										v267 = v81.wrapping_add(72u64);
										v268 = (((v267 as u64)) as *const u32).read_unaligned();
										v269 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v268);
										v271 = (((v269.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v272 = v81.wrapping_add(76u64);
										v273 = (((v272 as u64)) as *const u32).read_unaligned();
										v274 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v273);
										v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v281 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v271 as u32), v162))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
										v282 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 18u32, v281);
										if ((!v282)) {
											return ;
										} else {
											if v131 {
												v291 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v276) as u32), v163), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
												v292 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 19u32, v291);
												if ((!v292)) {
													return ;
												} else {
													if v131 {
														v299 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
														v300 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v299);
														i91c433684b9b872f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v136, v139, v300, v141, v145, 9u32);
														v302 = (((v267 as u64)) as *const u32).read_unaligned();
														v303 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v302);
														v304 = (((v272 as u64)) as *const u32).read_unaligned();
														v305 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v304);
														v307 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
														v308 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v307);
														v309 = (((v240 as u64)) as *const u32).read_unaligned();
														v310 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v309);
														(v313, v314, v315, v316) = (v130, 0u32, splat(v271 as u32), splat(v276 as u32));
														'l53: loop {
															'b58: {
																v317 = any(&v313);
																if v317 {
																	v323 = splat(if ((v314 < v141)) { u32::MAX } else { 0 });
																	v324 = and_r(v313, v323);
																	v325 = any(&v324);
																	if v325 {
																		'b63: {
																			v328 = ibd256bb8e36b0794(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v324, v136, v139, v314, v145, v146, v148);
																			if ((!v328)) {
																				(v334, v335) = (v315, v316);
																				break 'b63;
																			} else {
																				if v325 {
																					'b73: {
																						v340 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v315));
																						v341 = add_r(v340, splat(8u32 as u32));
																						v343 = add64(splat64(v303 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
																						v344 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v344 == 4294967295u32)) {
																							v350 = splat(4294967295u32 as u32);
																							break 'b73;
																						} else {
																							v350 = v316;
																							break 'b73;
																						}
																					}
																					'b83: {
																						{ let i = words1(v341); stj_u32(v324, v350, |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v352 = add_r(v340, splat(12u32 as u32));
																						v354 = add64(splat64(v303 as u64), cat_w(v352, R([vdupq_n_u32(0); 1])));
																						v355 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v355 == 4294967295u32)) {
																							v361 = 0u32;
																							break 'b83;
																						} else {
																							v359 = (((v148 as u64)) as *const u32).read_unaligned();
																							v361 = v359;
																							break 'b83;
																						}
																					}
																					'b91: {
																						{ let i = words1(v352); stj_u32(v324, splat(v361 as u32), |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v363 = (((v146 as u64)) as *const u32).read_unaligned();
																						v364 = 4u32.wrapping_add(v363);
																						v366 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						(((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v366.wrapping_mul(v314).wrapping_add(v364))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v315)[last(&v324)] as u32));
																						v375 = bsl_r(v324, add_r(v315, splat(1u32 as u32)), v315);
																						v376 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v376 == 4294967295u32)) {
																							v382 = 0u32;
																							break 'b91;
																						} else {
																							v380 = (((v148 as u64)) as *const u32).read_unaligned();
																							v382 = v380;
																							break 'b91;
																						}
																					}
																					v384 = bsl_r(v324, add_r(v316, splat(v382 as u32)), v316);
																					(v334, v335) = (v375, v384);
																					break 'b63;
																				} else {
																					(v334, v335) = (v315, v316);
																					break 'b63;
																				}
																			}
																		}
																		v336 = bic_r(v324, v129);
																		v337 = any(&v336);
																		if v337 {
																			v386 = v314.wrapping_add(1u32);
																			(v313, v314, v315, v316) = (v336, v386, v334, v335);
																			continue 'l53;
																		} else {
																			(v319, v320) = (v334, v335);
																			break 'b58;
																		}
																	} else {
																		(v319, v320) = (v315, v316);
																		break 'b58;
																	}
																} else {
																	(v319, v320) = (v315, v316);
																	break 'b58;
																}
															}
															if v131 {
																(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v319)[last(&v130)] as u32));
																(((v305.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v130)] as u32));
																(v395, v396, v397, v398) = (v130, 0u32, splat(v244 as u32), splat(v239 as u32));
																'l66: loop {
																	'b76: {
																		v399 = any(&v395);
																		if v399 {
																			v405 = splat(if ((v396 < v141)) { u32::MAX } else { 0 });
																			v406 = and_r(v395, v405);
																			v407 = any(&v406);
																			if v407 {
																				'b86: {
																					v410 = v139.wrapping_add(324u64);
																					v411 = (((v410 as u64)) as *const u32).read_unaligned();
																					v418 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v411.wrapping_mul(v396).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v421 = splat(if ((v418.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																					v422 = and_r(v406, v421);
																					v423 = bic_r(v406, v422);
																					v424 = bic_r(v423, v129);
																					v425 = any(&v424);
																					if v425 {
																						v428 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v424, v136, v139, v396, v145);
																						if v428 {
																							v436 = (((v410 as u64)) as *const u32).read_unaligned();
																							v442 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v436.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v442 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v397))[last(&v424)] as u32));
																							v448 = bsl_r(v424, add_r(v397, splat(((v418 & 268435455u32)) as u32)), v397);
																							(v431, v432) = (v448, v398);
																							break 'b86;
																						} else {
																							v450 = (((v410 as u64)) as *const u32).read_unaligned();
																							v456 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v450.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v456 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v398))[last(&v424)] as u32));
																							v462 = bsl_r(v424, add_r(v398, splat(((v418 & 268435455u32)) as u32)), v398);
																							(v431, v432) = (v397, v462);
																							break 'b86;
																						}
																					} else {
																						(v431, v432) = (v397, v398);
																						break 'b86;
																					}
																				}
																				v433 = bic_r(v406, v129);
																				v434 = any(&v433);
																				if v434 {
																					v464 = v396.wrapping_add(1u32);
																					(v395, v396, v397, v398) = (v433, v464, v431, v432);
																					continue 'l66;
																				} else {
																					(v401, v402) = (v432, v431);
																					break 'b76;
																				}
																			} else {
																				(v401, v402) = (v398, v397);
																				break 'b76;
																			}
																		} else {
																			(v401, v402) = (v398, v397);
																			break 'b76;
																		}
																	}
																	if v131 {
																		(((v308.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v130)] as u32));
																		(((v308.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
																		(((v310.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v130)] as u32));
																		(((v310.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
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

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i104762fdfc8a456f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i89c31b85bcb3fc3e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1053654c9cdba1fa(cx: Cx, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i107a724572e7c609(cx: Cx) {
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
	i7c752dc6aac93a29(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10a3085794c25439(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v55: R<1>;
	let mut v58: u32;
	'b4: {
		v2 = k;
		v11 = (l64(a0)[first(&v2) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(488u64 as u64)), v2);
			v23 = lda_u32(add64(a0, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lda_u32(add64(a0, cat_w(add_r(v23, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v28 = add_r(v23, splat(48u32 as u32));
			(v34, v35, v36) = (v2, 0u32, v28);
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = clt_r(splat(v35 as u32), a2);
					v42 = and_r(v39, clt_r(splat(v35 as u32), v27));
					v43 = and_r(v34, v42);
					v44 = any(&v43);
					if v44 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v36, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
						v55 = bsl_r(v43, add_r(v36, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v50)))), v36);
						if v44 {
							v58 = v35.wrapping_add(1u32);
							(v34, v35, v36) = (v43, v58, v55);
							continue 'l3;
						} else {
							v32 = v55;
							break 'b4;
						}
					} else {
						v32 = v36;
						break 'b4;
					}
				} else {
					v32 = v36;
					break 'b4;
				}
			}
		} else {
			v30 = i55992c2acb1c34c5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10e1610848f42977(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i861ca94efe796b87(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i082d4a522d4c6917(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f5057578de72d6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110cbecc42a244d4(cx: Cx) {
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
	i1e5dc6505906b599(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i110d80dd23412898(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: R<1>) {
	let mut v5: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v150: u32;
	let mut v155: u32;
	let mut v163: u32;
	let mut v177: u32;
	let mut v185: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (cx.fp as u64).wrapping_add(7680);
		v78 = (cx.fp as u64).wrapping_add(13312);
		i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, a0, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23);
		v80 = (cx.fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
		core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v74, v77, v48);
		v84 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (cx.fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (cx.fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (cx.fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (cx.fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (cx.fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (cx.fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (cx.fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						v127 = v83.wrapping_add(320u64);
						v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
						v137 = (((v135 != 0u32)) as i32);
						v143 = splat(if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) { u32::MAX } else { 0 });
						v144 = and_r(v124, v143);
						v145 = bsl_r(v144, splat(if false { u32::MAX } else { 0 }), v105);
						v146 = bic_r(v124, v73);
						v147 = any(&v146);
						if v147 {
							v150 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v146, v150, v145);
							continue 'l3;
						} else {
							v108 = v145;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v155 = 0u32;
						'l20: loop {
							'b24: {
								if v113 {
									v163 = 0u32;
									'l23: loop {
										(((a2.wrapping_add((((v155.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v163) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v177 = v163.wrapping_add(1u32);
											if v113 {
												if ((v177 < 32u32)) {
													v163 = v177;
													continue 'l23;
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
								} else {
									break 'b24;
								}
							}
							if v113 {
								v185 = v155.wrapping_add(1u32);
								if v113 {
									if ((v185 < v70)) {
										v155 = v185;
										continue 'l20;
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
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `phase_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i117938a3f46ecf1f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (cx.fp as u64).wrapping_add(10240);
				i35e9cf4bea634520(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, a2);
				v38 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 248);
				v40 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = icef1722b9de22c34(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11801fbe418fdb31(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = lda_u64(a1, v0);
	v11 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	v16 = lda_u32(add64(v9, mul64(cat_w(add_r(v11, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
	v17 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11a8a55cb4747bc8(cx: Cx) {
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
	i380756b1b57b2d95(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11be2fa113c414de(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11c7a65a345bdbb8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v19 = ceq_r(v17, splat(17u32 as u32));
		v20 = and_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = i5b02da119fd4acc7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v20, a0, a1, a2, a3);
			(v26, v27) = (v20, v23);
			break 'b3;
		} else {
			(v26, v27) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v28 = bic_r(v0, v26);
		v29 = any(&v28);
		if v29 {
			v31 = icc4167bf3eac60df(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, a0, a1, a2, a3);
			v33 = cgt_r(v31, splat(1u32 as u32));
			v34 = bic_r(v28, v33);
			v37 = bsl_r(v28, bsl_r(v34, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32))), v27);
			v40 = v37;
			break 'b6;
		} else {
			v40 = v27;
			break 'b6;
		}
	}
	return v40;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11c8fdf74aee4482(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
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
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	'b5: {
		v1 = k;
		v10 = 0u32;
		v13 = (l64(a0)[first(&v1) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v1) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v33 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v34 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v33, a3, 1u32);
			v35 = lo::<1, 2>(v34);
			v40 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v42 = clt_r(v35, v40);
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v43);
			v45 = any(&v44);
			if v45 {
				v51 = sub_r(v35, v40);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v44);
				v58 = add_r(v40, mul_r(v51, v56));
				(v61, v62, v63) = (v44, v44, splat(v10 as u32));
				'l6: loop {
					v64 = any(&v61);
					if v64 {
						v66 = iota(cx.lid0 % 32);
						v67 = (words1(v66)[first(&v61) & 15] as u32);
						v69 = ceq_r(v66, splat(v67 as u32));
						v70 = and_r(v61, v69);
						v71 = (l64(a0)[first(&v70) & 15] as u64);
						v72 = (l64(a1)[first(&v70) & 15] as u64);
						v73 = (l64(a2)[first(&v70) & 15] as u64);
						v74 = (words1(a3)[first(&v70) & 15] as u32);
						v75 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v70, v71, v72, v73, 0u32, v74);
						v76 = bsl_r(v70, splat(v75 as u32), v63);
						v77 = bic_r(v61, v70);
						(v61, v62, v63) = (v77, v70, v76);
						continue 'l6;
					} else {
						v80 = bsl_r(v44, add_r(v58, v63), v35);
						v49 = v80;
						break 'b5;
					}
				}
			} else {
				v49 = v35;
				break 'b5;
			}
		} else {
			v47 = i43d8794126475c5c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, v22, a3);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i124eed84d0b473fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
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
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: u32;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(54272);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v118 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v119 = i97be24043ad2a3c5(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(30208), 152);
				zrob((cx.fp as u64).wrapping_add(30208), &v103, 152);
				zro(at((cx.fp as u64).wrapping_add(30208), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(30244), 152);
				zro(at((cx.fp as u64).wrapping_add(30244), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30244)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(30280), 152);
				zro(at((cx.fp as u64).wrapping_add(30280), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(30280)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(30352), 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(30352)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(30356), 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(30356)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = i0dcc2831859533cc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(37376);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
						v158 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64).wrapping_add(30208).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v188 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `change_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i128842aa58bbe6e6(cx: Cx) {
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
	i97b00a9f34612425(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

