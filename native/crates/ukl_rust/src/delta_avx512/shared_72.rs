//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfa56fca5a35ae6f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = i4d41b77645fc83a3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			iba5ed152979fbb8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v9);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						iba5ed152979fbb8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v9, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla(cx.fp as u64 + 1280, 8);
							v100 = i839a545748a32fc4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64 + 1280) as u64);
							iba5ed152979fbb8e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							i025dcf092254ec12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v9 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfca8730536cb1d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v39: R<1>;
	let mut v37: R<1>;
	let mut v40: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v71: R<1>;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v95: R<1>;
	let mut v99: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 2304, 4);
			{ let i = words1(iota(0)); stj_u32(v30, splat(0u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v39 = v30;
			'l3: loop {
				'b9: {
					v40 = any(&v39);
					if v40 {
						v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
						v57 = clt_r(v55, splat(v25 as u32));
						v58 = and_r(v39, v57);
						v59 = any(&v58);
						if v59 {
							v62 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
							v63 = add_r(v26, v62);
							{ let i = words1(v63); stj_u64(v58, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v67 = bic_r(v58, v29);
							v68 = any(&v67);
							if v68 {
								v71 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2304)) as *const u32).add(16 * r))));
								{ let i = words1(iota(0)); stj_u32(v67, add_r(v71, splat(8u32 as u32)), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v39 = v67;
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
				'b14: {
					v42 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v42); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v46 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v46); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v52 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v53 = (a5 == 4294967295u32);
					if v53 {
						v78 = 0u32;
						break 'b14;
					} else {
						v78 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v78 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v81 = add_r(v26, splat(32u32 as u32));
					v83 = add64(splat64(a0 as u64), cat_w(v81, R([vdupq_n_u32(0); 1])));
					if v53 {
						v87 = 0u32;
						break 'b17;
					} else {
						v87 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v81); stj_u32(v30, splat(v87 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v89 = add_r(v26, splat(40u32 as u32));
				v90 = add_r(v26, splat(256u32 as u32));
				v91 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v89, v90, a3, a4, v91);
				zro(at((cx.fp as u64 + 2304), iota(0), 4), &v30, 4);
				{ let i = words1(iota(0)); stj_u32(v30, splat(4u32 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v95 = add_r(v26, splat(72u32 as u32));
				i5175c62cfe49746e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v95, add_r(v90, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v99 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v99;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfe20c69678db7cb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i61d5b55ea593ed08(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic06495496b402995(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 7936, 352);
			v18 = fla(cx.fp as u64 + 19200, 352);
			icdc67787e3ed456a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = fla(cx.fp as u64 + 60928, 352);
			cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v0, 352);
			cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v0, 352);
			v23 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, a3);
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, a4), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `gone_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0a1c1e5eb8e407b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = i4cdcdbddd986c326(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i4729da2a5dea7ff0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `src_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic0c223fe50244589(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v40: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v108: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v77: R<1>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = a4.wrapping_mul(16u32);
	v16 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v14 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v14 as u32));
	v18 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v20 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(a3, v16), splat(v14 as u32));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, splat(v14 as u32)), a3);
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), splat(a4 as u32));
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, splat(a4 as u32)), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(a2, mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = ie018804718af464b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, a0, v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v108 = bsl_r(v44, add_r(v34, splat(a4 as u32)), v34);
						(v33, v34, v35, v36, v37) = (v44, v108, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic117326dc76e2bde(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ib3464b11aa854e48(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i1297afc5f2d16d61(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i0ed98e5fa6da1de1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14b71609b8cce63(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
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
		v27 = (cx.fp as u64 + 7680);
		{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v27 as u64) as *mut u8, 176); }
		v29 = (cx.fp as u64 + 7856);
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
		v37 = (cx.fp as u64 + 7860);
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
		v45 = (cx.fp as u64 + 7864);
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
		v53 = (cx.fp as u64 + 7868);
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
		v61 = (cx.fp as u64 + 7872);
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
		v69 = (cx.fp as u64 + 7876);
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
		v77 = (cx.fp as u64 + 7880);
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
		v85 = (cx.fp as u64 + 7884);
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
	v93 = (cx.fp as u64 + 14336);
	{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v93 as u64) as *mut u8, 208); }
	return ;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1791394c55bd33c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v125: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v253: R<1>;
	let mut v254: R<2>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v311: u64;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: u64;
	let mut v317: u64;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v358: R<1>;
	let mut v359: R<2>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v366: R<1>;
	let mut v367: R<2>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v378: R<1>;
	let mut v379: R<2>;
	let mut v382: R<1>;
	let mut v383: R<2>;
	let mut v386: R<1>;
	let mut v387: R<2>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v398: R<1>;
	let mut v399: R<2>;
	let mut v402: R<1>;
	let mut v403: R<2>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v411: R<2>;
	let mut v414: R<1>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v423: R<2>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v430: R<1>;
	let mut v431: R<2>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v450: R<1>;
	let mut v451: R<2>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: u64;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: u64;
	let mut v466: u64;
	let mut v470: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v478: R<2>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v483: R<1>;
	let mut v484: R<2>;
	let mut v487: R<1>;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v507: R<1>;
	let mut v508: R<2>;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v515: R<1>;
	let mut v516: R<2>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v539: R<1>;
	let mut v540: R<2>;
	let mut v543: R<1>;
	let mut v544: R<2>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v551: R<1>;
	let mut v552: R<2>;
	let mut v555: R<1>;
	let mut v556: R<2>;
	let mut v559: R<1>;
	let mut v560: R<2>;
	let mut v563: R<1>;
	let mut v564: R<2>;
	let mut v567: R<1>;
	let mut v568: R<2>;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v575: R<1>;
	let mut v576: R<2>;
	let mut v579: R<1>;
	let mut v580: R<2>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v587: R<1>;
	let mut v588: R<2>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v599: R<1>;
	let mut v600: R<2>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v607: R<1>;
	let mut v608: R<2>;
	let mut v609: u64;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v614: u64;
	let mut v615: u64;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: R<2>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v636: R<1>;
	let mut v637: R<2>;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v648: R<1>;
	let mut v649: R<2>;
	let mut v652: R<1>;
	let mut v653: R<2>;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v661: R<2>;
	let mut v664: R<1>;
	let mut v665: R<2>;
	let mut v668: R<1>;
	let mut v669: R<2>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v676: R<1>;
	let mut v677: R<2>;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v684: R<1>;
	let mut v685: R<2>;
	let mut v688: R<1>;
	let mut v689: R<2>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v696: R<1>;
	let mut v697: R<2>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v704: R<1>;
	let mut v705: R<2>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v712: R<1>;
	let mut v713: R<2>;
	let mut v716: R<1>;
	let mut v717: R<2>;
	let mut v720: R<1>;
	let mut v721: R<2>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v728: R<1>;
	let mut v729: R<2>;
	let mut v732: R<1>;
	let mut v733: R<2>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v740: R<1>;
	let mut v741: R<2>;
	let mut v744: R<1>;
	let mut v745: R<2>;
	let mut v748: R<1>;
	let mut v749: R<2>;
	let mut v752: R<1>;
	let mut v753: R<2>;
	let mut v756: R<1>;
	let mut v757: R<2>;
	let mut v758: u64;
	let mut v759: R<1>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: u64;
	let mut v764: u64;
	let mut v768: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: bool;
	let mut v776: R<2>;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v781: R<1>;
	let mut v782: R<2>;
	let mut v785: R<1>;
	let mut v786: R<2>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v793: R<1>;
	let mut v794: R<2>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v801: R<1>;
	let mut v802: R<2>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v809: R<1>;
	let mut v810: R<2>;
	let mut v813: R<1>;
	let mut v814: R<2>;
	let mut v817: R<1>;
	let mut v818: R<2>;
	let mut v821: R<1>;
	let mut v822: R<2>;
	let mut v825: R<1>;
	let mut v826: R<2>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v833: R<1>;
	let mut v834: R<2>;
	let mut v837: R<1>;
	let mut v838: R<2>;
	let mut v841: R<1>;
	let mut v842: R<2>;
	let mut v845: R<1>;
	let mut v846: R<2>;
	let mut v849: R<1>;
	let mut v850: R<2>;
	let mut v853: R<1>;
	let mut v854: R<2>;
	let mut v857: R<1>;
	let mut v858: R<2>;
	let mut v861: R<1>;
	let mut v862: R<2>;
	let mut v865: R<1>;
	let mut v866: R<2>;
	let mut v869: R<1>;
	let mut v870: R<2>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v877: R<1>;
	let mut v878: R<2>;
	let mut v881: R<1>;
	let mut v882: R<2>;
	let mut v885: R<1>;
	let mut v886: R<2>;
	let mut v889: R<1>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<2>;
	let mut v897: R<1>;
	let mut v898: R<2>;
	let mut v901: R<1>;
	let mut v902: R<2>;
	let mut v905: R<1>;
	let mut v906: R<2>;
	let mut v907: u64;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v911: R<2>;
	let mut v912: u64;
	let mut v913: u64;
	let mut v917: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v925: R<2>;
	let mut v926: R<1>;
	let mut v927: R<2>;
	let mut v930: R<1>;
	let mut v931: R<2>;
	let mut v934: R<1>;
	let mut v935: R<2>;
	let mut v938: R<1>;
	let mut v939: R<2>;
	let mut v942: R<1>;
	let mut v943: R<2>;
	let mut v946: R<1>;
	let mut v947: R<2>;
	let mut v950: R<1>;
	let mut v951: R<2>;
	let mut v954: R<1>;
	let mut v955: R<2>;
	let mut v958: R<1>;
	let mut v959: R<2>;
	let mut v962: R<1>;
	let mut v963: R<2>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v970: R<1>;
	let mut v971: R<2>;
	let mut v974: R<1>;
	let mut v975: R<2>;
	let mut v978: R<1>;
	let mut v979: R<2>;
	let mut v982: R<1>;
	let mut v983: R<2>;
	let mut v986: R<1>;
	let mut v987: R<2>;
	let mut v990: R<1>;
	let mut v991: R<2>;
	let mut v994: R<1>;
	let mut v995: R<2>;
	let mut v998: R<1>;
	let mut v999: R<2>;
	let mut v1002: R<1>;
	let mut v1003: R<2>;
	let mut v1006: R<1>;
	let mut v1007: R<2>;
	let mut v1010: R<1>;
	let mut v1011: R<2>;
	let mut v1014: R<1>;
	let mut v1015: R<2>;
	let mut v1018: R<1>;
	let mut v1019: R<2>;
	let mut v1022: R<1>;
	let mut v1023: R<2>;
	let mut v1026: R<1>;
	let mut v1027: R<2>;
	let mut v1030: R<1>;
	let mut v1031: R<2>;
	let mut v1034: R<1>;
	let mut v1035: R<2>;
	let mut v1038: R<1>;
	let mut v1039: R<2>;
	let mut v1042: R<1>;
	let mut v1043: R<2>;
	let mut v1046: R<1>;
	let mut v1047: R<2>;
	let mut v1050: R<1>;
	let mut v1051: R<2>;
	let mut v1054: R<1>;
	let mut v1055: R<2>;
	let mut v1056: u64;
	let mut v1057: R<1>;
	let mut v1058: R<2>;
	let mut v1060: R<2>;
	let mut v1061: u64;
	let mut v1062: u64;
	let mut v1066: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v1074: R<2>;
	let mut v1075: R<1>;
	let mut v1076: R<2>;
	let mut v1079: R<1>;
	let mut v1080: R<2>;
	let mut v1083: R<1>;
	let mut v1084: R<2>;
	let mut v1087: R<1>;
	let mut v1088: R<2>;
	let mut v1091: R<1>;
	let mut v1092: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<2>;
	let mut v1099: R<1>;
	let mut v1100: R<2>;
	let mut v1103: R<1>;
	let mut v1104: R<2>;
	let mut v1107: R<1>;
	let mut v1108: R<2>;
	let mut v1111: R<1>;
	let mut v1112: R<2>;
	let mut v1115: R<1>;
	let mut v1116: R<2>;
	let mut v1119: R<1>;
	let mut v1120: R<2>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1127: R<1>;
	let mut v1128: R<2>;
	let mut v1131: R<1>;
	let mut v1132: R<2>;
	let mut v1135: R<1>;
	let mut v1136: R<2>;
	let mut v1139: R<1>;
	let mut v1140: R<2>;
	let mut v1143: R<1>;
	let mut v1144: R<2>;
	let mut v1147: R<1>;
	let mut v1148: R<2>;
	let mut v1151: R<1>;
	let mut v1152: R<2>;
	let mut v1155: R<1>;
	let mut v1156: R<2>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1163: R<1>;
	let mut v1164: R<2>;
	let mut v1167: R<1>;
	let mut v1168: R<2>;
	let mut v1171: R<1>;
	let mut v1172: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<2>;
	let mut v1179: R<1>;
	let mut v1180: R<2>;
	let mut v1183: R<1>;
	let mut v1184: R<2>;
	let mut v1187: R<1>;
	let mut v1188: R<2>;
	let mut v1191: R<1>;
	let mut v1192: R<2>;
	let mut v1195: R<1>;
	let mut v1196: R<2>;
	let mut v1199: R<1>;
	let mut v1200: R<2>;
	let mut v1203: R<1>;
	let mut v1204: R<2>;
	let mut v1205: u64;
	let mut v1206: R<1>;
	let mut v1207: R<2>;
	let mut v1209: R<2>;
	let mut v1210: u64;
	let mut v1211: u64;
	let mut v1215: R<1>;
	let mut v1219: R<1>;
	let mut v1220: R<1>;
	let mut v1221: bool;
	let mut v1223: R<2>;
	let mut v1224: R<1>;
	let mut v1225: R<2>;
	let mut v1228: R<1>;
	let mut v1229: R<2>;
	let mut v1232: R<1>;
	let mut v1233: R<2>;
	let mut v1236: R<1>;
	let mut v1237: R<2>;
	let mut v1240: R<1>;
	let mut v1241: R<2>;
	let mut v1244: R<1>;
	let mut v1245: R<2>;
	let mut v1248: R<1>;
	let mut v1249: R<2>;
	let mut v1252: R<1>;
	let mut v1253: R<2>;
	let mut v1256: R<1>;
	let mut v1257: R<2>;
	let mut v1260: R<1>;
	let mut v1261: R<2>;
	let mut v1264: R<1>;
	let mut v1265: R<2>;
	let mut v1268: R<1>;
	let mut v1269: R<2>;
	let mut v1272: R<1>;
	let mut v1273: R<2>;
	let mut v1276: R<1>;
	let mut v1277: R<2>;
	let mut v1280: R<1>;
	let mut v1281: R<2>;
	let mut v1284: R<1>;
	let mut v1285: R<2>;
	let mut v1288: R<1>;
	let mut v1289: R<2>;
	let mut v1292: R<1>;
	let mut v1293: R<2>;
	let mut v1296: R<1>;
	let mut v1297: R<2>;
	let mut v1300: R<1>;
	let mut v1301: R<2>;
	let mut v1304: R<1>;
	let mut v1305: R<2>;
	let mut v1308: R<1>;
	let mut v1309: R<2>;
	let mut v1312: R<1>;
	let mut v1313: R<2>;
	let mut v1316: R<1>;
	let mut v1317: R<2>;
	let mut v1320: R<1>;
	let mut v1321: R<2>;
	let mut v1324: R<1>;
	let mut v1325: R<2>;
	let mut v1328: R<1>;
	let mut v1329: R<2>;
	let mut v1332: R<1>;
	let mut v1333: R<2>;
	let mut v1336: R<1>;
	let mut v1337: R<2>;
	let mut v1340: R<1>;
	let mut v1341: R<2>;
	let mut v1344: R<1>;
	let mut v1345: R<2>;
	let mut v1348: R<1>;
	let mut v1349: R<2>;
	let mut v1352: R<1>;
	let mut v1353: R<2>;
	let mut v1354: u64;
	let mut v1355: R<1>;
	let mut v1356: R<2>;
	let mut v1358: R<2>;
	let mut v1359: u64;
	let mut v1360: u64;
	v40 = k;
	v90 = (l64(a3)[first(&v40)] as u64);
	v92 = eq64(a3, splat64(v90 as u64));
	v93 = bic_r(v40, v92);
	v94 = any(&v93);
	if v94 {
		v96 = (cx.fp as u64 + 7936);
		v97 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v99 = (cx.fp as u64 + 37376);
		{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v40)] as *const u8, (v97 as u64) as *mut u8, 176); }
		{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v40)] as *const u8, (v96 as u64) as *mut u8, 176); }
		v102 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v40, v104);
		v106 = bic_r(v40, v105);
		v107 = any(&v106);
		if v107 {
			'b7: {
				v111 = (words1(v102)[first(&v106)] as u32);
				v112 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, a5, a3, v111);
				v114 = lda_u32(add64(a3, splat64(12u64 as u64)), v106);
				v119 = bsl_w(v106, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v102, v114), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v121 = lda_u32(add64(a3, splat64(16u64 as u64)), v106);
				v125 = bsl_w(v106, add64(splat64(a2 as u64), cat_w(mul_r(v102, v121), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v131 = mul64(cat_w(mul_r(v102, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v133 = bsl_w(v106, add64(splat64(a4 as u64), v131), splat64(a4 as u64));
				v135 = bsl_w(v106, add64(splat64(a5 as u64), v131), splat64(a5 as u64));
				v138 = add_r(mul_r(sub_r(splat(a27 as u32), v112), splat(16u32 as u32)), a28);
				v139 = lda_u32(a3, v106);
				v144 = lda_u32(add64(v133, mul64(cat_w(add_r(splat(0u32 as u32), v139), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v106);
				v145 = cge_r(v138, v144);
				v146 = v145;
				v147 = bic_r(v106, v146);
				v148 = any(&v147);
				if v148 {
					v152 = lda_u32(add64(v135, splat64(360u64 as u64)), v147);
					v153 = cne_r(v152, splat(0u32 as u32));
					v154 = v153;
					v155 = bic_r(v147, v154);
					v157 = lda_u32(add64(v135, splat64(364u64 as u64)), v155);
					v160 = bsl_r(v147, orr_r(v153, cne_r(v157, splat(0u32 as u32))), v145);
					v163 = v160;
					break 'b7;
				} else {
					v163 = v145;
					break 'b7;
				}
			}
			v164 = v163;
			v165 = and_r(v106, v164);
			v166 = orr_r(v105, v165);
			v167 = bic_r(v106, v166);
			v168 = any(&v167);
			if v168 {
				'b12: {
					v170 = add64(v125, splat64(16u64 as u64));
					v171 = lda_u32(v170, v167);
					v175 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v176 = and_r(v167, v175);
					v177 = any(&v176);
					if v177 {
						v180 = add64(v119, splat64(16u64 as u64));
						v181 = lda_u32(v180, v176);
						v182 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v181);
						sta_u32(add64(v182, splat64(344u64 as u64)), v176, splat(3u32 as u32));
						v185 = lda_u32(v180, v176);
						v186 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v185);
						sta_u32(add64(v186, splat64(348u64 as u64)), v176, splat(0u32 as u32));
						v189 = lda_u32(v180, v176);
						v190 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v189);
						sta_u32(add64(v190, splat64(352u64 as u64)), v176, splat(0u32 as u32));
						v193 = lda_u32(v180, v176);
						v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v193);
						sta_u32(add64(v194, splat64(356u64 as u64)), v176, splat(0u32 as u32));
						v197 = lda_u32(v180, v176);
						v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v197);
						sta_u32(add64(v198, splat64(360u64 as u64)), v176, splat(0u32 as u32));
						v201 = lda_u32(v180, v176);
						v202 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v201);
						sta_u32(add64(v202, splat64(364u64 as u64)), v176, splat(0u32 as u32));
						v205 = lda_u32(v180, v176);
						v206 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v205);
						sta_u32(add64(v206, splat64(368u64 as u64)), v176, splat(0u32 as u32));
						v209 = lda_u32(v180, v176);
						v210 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v209);
						sta_u32(add64(v210, splat64(372u64 as u64)), v176, splat(0u32 as u32));
						v213 = lda_u32(v180, v176);
						v214 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v213);
						sta_u32(add64(v214, splat64(376u64 as u64)), v176, splat(0u32 as u32));
						v217 = lda_u32(v180, v176);
						v218 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v217);
						sta_u32(add64(v218, splat64(380u64 as u64)), v176, splat(0u32 as u32));
						v221 = lda_u32(v180, v176);
						v222 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v221);
						sta_u32(add64(v222, splat64(384u64 as u64)), v176, splat(0u32 as u32));
						v225 = lda_u32(v180, v176);
						v226 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v225);
						sta_u32(add64(v226, splat64(388u64 as u64)), v176, splat(0u32 as u32));
						v229 = lda_u32(v180, v176);
						v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v229);
						sta_u32(add64(v230, splat64(392u64 as u64)), v176, splat(131328u32 as u32));
						v233 = lda_u32(v180, v176);
						v234 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v233);
						sta_u32(add64(v234, splat64(396u64 as u64)), v176, splat(0u32 as u32));
						v237 = lda_u32(v180, v176);
						v238 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v237);
						sta_u32(add64(v238, splat64(400u64 as u64)), v176, splat(0u32 as u32));
						v241 = lda_u32(v180, v176);
						v242 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v241);
						sta_u32(add64(v242, splat64(404u64 as u64)), v176, splat(0u32 as u32));
						v245 = lda_u32(v180, v176);
						v246 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v245);
						sta_u32(add64(v246, splat64(408u64 as u64)), v176, splat(0u32 as u32));
						v249 = lda_u32(v180, v176);
						v250 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v249);
						sta_u32(add64(v250, splat64(412u64 as u64)), v176, splat(0u32 as u32));
						v253 = lda_u32(v180, v176);
						v254 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v253);
						sta_u32(add64(v254, splat64(416u64 as u64)), v176, splat(0u32 as u32));
						v257 = lda_u32(v180, v176);
						v258 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v257);
						sta_u32(add64(v258, splat64(420u64 as u64)), v176, splat(0u32 as u32));
						v261 = lda_u32(v180, v176);
						v262 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v261);
						sta_u32(add64(v262, splat64(424u64 as u64)), v176, splat(0u32 as u32));
						v265 = lda_u32(v180, v176);
						v266 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v265);
						sta_u32(add64(v266, splat64(428u64 as u64)), v176, splat(0u32 as u32));
						v269 = lda_u32(v180, v176);
						v270 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v269);
						sta_u32(add64(v270, splat64(432u64 as u64)), v176, splat(0u32 as u32));
						v273 = lda_u32(v180, v176);
						v274 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v273);
						sta_u32(add64(v274, splat64(436u64 as u64)), v176, splat(0u32 as u32));
						v277 = lda_u32(v180, v176);
						v278 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v277);
						sta_u32(add64(v278, splat64(440u64 as u64)), v176, splat(0u32 as u32));
						v281 = lda_u32(v180, v176);
						v282 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v281);
						sta_u32(add64(v282, splat64(444u64 as u64)), v176, splat(0u32 as u32));
						v285 = lda_u32(v180, v176);
						v286 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v285);
						sta_u32(add64(v286, splat64(448u64 as u64)), v176, splat(0u32 as u32));
						v289 = lda_u32(v180, v176);
						v290 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v289);
						sta_u32(add64(v290, splat64(452u64 as u64)), v176, splat(0u32 as u32));
						v293 = lda_u32(v180, v176);
						v294 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v293);
						sta_u32(add64(v294, splat64(456u64 as u64)), v176, splat(0u32 as u32));
						v297 = lda_u32(v180, v176);
						v298 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v297);
						sta_u32(add64(v298, splat64(460u64 as u64)), v176, splat(0u32 as u32));
						v301 = lda_u32(v180, v176);
						v302 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v301);
						sta_u32(add64(v302, splat64(464u64 as u64)), v176, splat(0u32 as u32));
						v305 = lda_u32(v180, v176);
						v306 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v305);
						sta_u32(add64(v306, splat64(468u64 as u64)), v176, splat(0u32 as u32));
						v309 = lda_u32(v180, v176);
						v310 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v96, v309);
						v311 = (((v96 as u64)) as *const u64).read_unaligned();
						v312 = lda_u32(v180, v176);
						v313 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v311, v312);
						v315 = lda_u64(add64(v313, splat64(24u64 as u64)), v176);
						v316 = (l64(v310)[first(&v176)] as u64);
						v317 = (l64(v315)[first(&v176)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v176, v316, v317);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v321 = lda_u32(v170, v167);
					v325 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v321.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v326 = and_r(v167, v325);
					v327 = any(&v326);
					if v327 {
						v329 = add64(v119, splat64(20u64 as u64));
						v330 = lda_u32(v329, v326);
						v331 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v330);
						sta_u32(add64(v331, splat64(344u64 as u64)), v326, splat(6u32 as u32));
						v334 = lda_u32(v329, v326);
						v335 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v334);
						sta_u32(add64(v335, splat64(348u64 as u64)), v326, splat(0u32 as u32));
						v338 = lda_u32(v329, v326);
						v339 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v338);
						sta_u32(add64(v339, splat64(352u64 as u64)), v326, splat(0u32 as u32));
						v342 = lda_u32(v329, v326);
						v343 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v342);
						sta_u32(add64(v343, splat64(356u64 as u64)), v326, splat(0u32 as u32));
						v346 = lda_u32(v329, v326);
						v347 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v346);
						sta_u32(add64(v347, splat64(360u64 as u64)), v326, splat(0u32 as u32));
						v350 = lda_u32(v329, v326);
						v351 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v350);
						sta_u32(add64(v351, splat64(364u64 as u64)), v326, splat(0u32 as u32));
						v354 = lda_u32(v329, v326);
						v355 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v354);
						sta_u32(add64(v355, splat64(368u64 as u64)), v326, splat(0u32 as u32));
						v358 = lda_u32(v329, v326);
						v359 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v358);
						sta_u32(add64(v359, splat64(372u64 as u64)), v326, splat(0u32 as u32));
						v362 = lda_u32(v329, v326);
						v363 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v362);
						sta_u32(add64(v363, splat64(376u64 as u64)), v326, splat(0u32 as u32));
						v366 = lda_u32(v329, v326);
						v367 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v366);
						sta_u32(add64(v367, splat64(380u64 as u64)), v326, splat(0u32 as u32));
						v370 = lda_u32(v329, v326);
						v371 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v370);
						sta_u32(add64(v371, splat64(384u64 as u64)), v326, splat(0u32 as u32));
						v374 = lda_u32(v329, v326);
						v375 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v374);
						sta_u32(add64(v375, splat64(388u64 as u64)), v326, splat(0u32 as u32));
						v378 = lda_u32(v329, v326);
						v379 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v378);
						sta_u32(add64(v379, splat64(392u64 as u64)), v326, splat(50462976u32 as u32));
						v382 = lda_u32(v329, v326);
						v383 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v382);
						sta_u32(add64(v383, splat64(396u64 as u64)), v326, splat(1284u32 as u32));
						v386 = lda_u32(v329, v326);
						v387 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v386);
						sta_u32(add64(v387, splat64(400u64 as u64)), v326, splat(0u32 as u32));
						v390 = lda_u32(v329, v326);
						v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v390);
						sta_u32(add64(v391, splat64(404u64 as u64)), v326, splat(0u32 as u32));
						v394 = lda_u32(v329, v326);
						v395 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v394);
						sta_u32(add64(v395, splat64(408u64 as u64)), v326, splat(0u32 as u32));
						v398 = lda_u32(v329, v326);
						v399 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v398);
						sta_u32(add64(v399, splat64(412u64 as u64)), v326, splat(0u32 as u32));
						v402 = lda_u32(v329, v326);
						v403 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v402);
						sta_u32(add64(v403, splat64(416u64 as u64)), v326, splat(0u32 as u32));
						v406 = lda_u32(v329, v326);
						v407 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v406);
						sta_u32(add64(v407, splat64(420u64 as u64)), v326, splat(0u32 as u32));
						v410 = lda_u32(v329, v326);
						v411 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v410);
						sta_u32(add64(v411, splat64(424u64 as u64)), v326, splat(0u32 as u32));
						v414 = lda_u32(v329, v326);
						v415 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v414);
						sta_u32(add64(v415, splat64(428u64 as u64)), v326, splat(0u32 as u32));
						v418 = lda_u32(v329, v326);
						v419 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v418);
						sta_u32(add64(v419, splat64(432u64 as u64)), v326, splat(0u32 as u32));
						v422 = lda_u32(v329, v326);
						v423 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v422);
						sta_u32(add64(v423, splat64(436u64 as u64)), v326, splat(0u32 as u32));
						v426 = lda_u32(v329, v326);
						v427 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v426);
						sta_u32(add64(v427, splat64(440u64 as u64)), v326, splat(0u32 as u32));
						v430 = lda_u32(v329, v326);
						v431 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v430);
						sta_u32(add64(v431, splat64(444u64 as u64)), v326, splat(0u32 as u32));
						v434 = lda_u32(v329, v326);
						v435 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v434);
						sta_u32(add64(v435, splat64(448u64 as u64)), v326, splat(0u32 as u32));
						v438 = lda_u32(v329, v326);
						v439 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v438);
						sta_u32(add64(v439, splat64(452u64 as u64)), v326, splat(0u32 as u32));
						v442 = lda_u32(v329, v326);
						v443 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v442);
						sta_u32(add64(v443, splat64(456u64 as u64)), v326, splat(0u32 as u32));
						v446 = lda_u32(v329, v326);
						v447 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v446);
						sta_u32(add64(v447, splat64(460u64 as u64)), v326, splat(0u32 as u32));
						v450 = lda_u32(v329, v326);
						v451 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v450);
						sta_u32(add64(v451, splat64(464u64 as u64)), v326, splat(0u32 as u32));
						v454 = lda_u32(v329, v326);
						v455 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v454);
						sta_u32(add64(v455, splat64(468u64 as u64)), v326, splat(0u32 as u32));
						v458 = lda_u32(v329, v326);
						v459 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v96, v458);
						v460 = (((v96 as u64)) as *const u64).read_unaligned();
						v461 = lda_u32(v329, v326);
						v462 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v460, v461);
						v464 = lda_u64(add64(v462, splat64(24u64 as u64)), v326);
						v465 = (l64(v459)[first(&v326)] as u64);
						v466 = (l64(v464)[first(&v326)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, v465, v466);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v470 = lda_u32(v170, v167);
					v474 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v470.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v475 = and_r(v167, v474);
					v476 = any(&v475);
					if v476 {
						v478 = add64(v119, splat64(24u64 as u64));
						v479 = lda_u32(v478, v475);
						v480 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v479);
						sta_u32(add64(v480, splat64(344u64 as u64)), v475, splat(6u32 as u32));
						v483 = lda_u32(v478, v475);
						v484 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v483);
						sta_u32(add64(v484, splat64(348u64 as u64)), v475, splat(0u32 as u32));
						v487 = lda_u32(v478, v475);
						v488 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v487);
						sta_u32(add64(v488, splat64(352u64 as u64)), v475, splat(0u32 as u32));
						v491 = lda_u32(v478, v475);
						v492 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v491);
						sta_u32(add64(v492, splat64(356u64 as u64)), v475, splat(0u32 as u32));
						v495 = lda_u32(v478, v475);
						v496 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v495);
						sta_u32(add64(v496, splat64(360u64 as u64)), v475, splat(0u32 as u32));
						v499 = lda_u32(v478, v475);
						v500 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v499);
						sta_u32(add64(v500, splat64(364u64 as u64)), v475, splat(0u32 as u32));
						v503 = lda_u32(v478, v475);
						v504 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v503);
						sta_u32(add64(v504, splat64(368u64 as u64)), v475, splat(0u32 as u32));
						v507 = lda_u32(v478, v475);
						v508 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v507);
						sta_u32(add64(v508, splat64(372u64 as u64)), v475, splat(0u32 as u32));
						v511 = lda_u32(v478, v475);
						v512 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v511);
						sta_u32(add64(v512, splat64(376u64 as u64)), v475, splat(0u32 as u32));
						v515 = lda_u32(v478, v475);
						v516 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v515);
						sta_u32(add64(v516, splat64(380u64 as u64)), v475, splat(0u32 as u32));
						v519 = lda_u32(v478, v475);
						v520 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v519);
						sta_u32(add64(v520, splat64(384u64 as u64)), v475, splat(0u32 as u32));
						v523 = lda_u32(v478, v475);
						v524 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v523);
						sta_u32(add64(v524, splat64(388u64 as u64)), v475, splat(0u32 as u32));
						v527 = lda_u32(v478, v475);
						v528 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v527);
						sta_u32(add64(v528, splat64(392u64 as u64)), v475, splat(50462976u32 as u32));
						v531 = lda_u32(v478, v475);
						v532 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v531);
						sta_u32(add64(v532, splat64(396u64 as u64)), v475, splat(1284u32 as u32));
						v535 = lda_u32(v478, v475);
						v536 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v535);
						sta_u32(add64(v536, splat64(400u64 as u64)), v475, splat(0u32 as u32));
						v539 = lda_u32(v478, v475);
						v540 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v539);
						sta_u32(add64(v540, splat64(404u64 as u64)), v475, splat(0u32 as u32));
						v543 = lda_u32(v478, v475);
						v544 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v543);
						sta_u32(add64(v544, splat64(408u64 as u64)), v475, splat(0u32 as u32));
						v547 = lda_u32(v478, v475);
						v548 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v547);
						sta_u32(add64(v548, splat64(412u64 as u64)), v475, splat(0u32 as u32));
						v551 = lda_u32(v478, v475);
						v552 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v551);
						sta_u32(add64(v552, splat64(416u64 as u64)), v475, splat(0u32 as u32));
						v555 = lda_u32(v478, v475);
						v556 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v555);
						sta_u32(add64(v556, splat64(420u64 as u64)), v475, splat(0u32 as u32));
						v559 = lda_u32(v478, v475);
						v560 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v559);
						sta_u32(add64(v560, splat64(424u64 as u64)), v475, splat(0u32 as u32));
						v563 = lda_u32(v478, v475);
						v564 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v563);
						sta_u32(add64(v564, splat64(428u64 as u64)), v475, splat(0u32 as u32));
						v567 = lda_u32(v478, v475);
						v568 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v567);
						sta_u32(add64(v568, splat64(432u64 as u64)), v475, splat(0u32 as u32));
						v571 = lda_u32(v478, v475);
						v572 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v571);
						sta_u32(add64(v572, splat64(436u64 as u64)), v475, splat(0u32 as u32));
						v575 = lda_u32(v478, v475);
						v576 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v575);
						sta_u32(add64(v576, splat64(440u64 as u64)), v475, splat(0u32 as u32));
						v579 = lda_u32(v478, v475);
						v580 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v579);
						sta_u32(add64(v580, splat64(444u64 as u64)), v475, splat(0u32 as u32));
						v583 = lda_u32(v478, v475);
						v584 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v583);
						sta_u32(add64(v584, splat64(448u64 as u64)), v475, splat(0u32 as u32));
						v587 = lda_u32(v478, v475);
						v588 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v587);
						sta_u32(add64(v588, splat64(452u64 as u64)), v475, splat(0u32 as u32));
						v591 = lda_u32(v478, v475);
						v592 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v591);
						sta_u32(add64(v592, splat64(456u64 as u64)), v475, splat(0u32 as u32));
						v595 = lda_u32(v478, v475);
						v596 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v595);
						sta_u32(add64(v596, splat64(460u64 as u64)), v475, splat(0u32 as u32));
						v599 = lda_u32(v478, v475);
						v600 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v599);
						sta_u32(add64(v600, splat64(464u64 as u64)), v475, splat(0u32 as u32));
						v603 = lda_u32(v478, v475);
						v604 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v603);
						sta_u32(add64(v604, splat64(468u64 as u64)), v475, splat(0u32 as u32));
						v607 = lda_u32(v478, v475);
						v608 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v96, v607);
						v609 = (((v96 as u64)) as *const u64).read_unaligned();
						v610 = lda_u32(v478, v475);
						v611 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v609, v610);
						v613 = lda_u64(add64(v611, splat64(24u64 as u64)), v475);
						v614 = (l64(v608)[first(&v475)] as u64);
						v615 = (l64(v613)[first(&v475)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v475, v614, v615);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				'b21: {
					v619 = lda_u32(v170, v167);
					v623 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v619.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v624 = and_r(v167, v623);
					v625 = any(&v624);
					if v625 {
						v627 = add64(v119, splat64(28u64 as u64));
						v628 = lda_u32(v627, v624);
						v629 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v628);
						sta_u32(add64(v629, splat64(344u64 as u64)), v624, splat(3u32 as u32));
						v632 = lda_u32(v627, v624);
						v633 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v632);
						sta_u32(add64(v633, splat64(348u64 as u64)), v624, splat(0u32 as u32));
						v636 = lda_u32(v627, v624);
						v637 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v636);
						sta_u32(add64(v637, splat64(352u64 as u64)), v624, splat(0u32 as u32));
						v640 = lda_u32(v627, v624);
						v641 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v640);
						sta_u32(add64(v641, splat64(356u64 as u64)), v624, splat(0u32 as u32));
						v644 = lda_u32(v627, v624);
						v645 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v644);
						sta_u32(add64(v645, splat64(360u64 as u64)), v624, splat(0u32 as u32));
						v648 = lda_u32(v627, v624);
						v649 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v648);
						sta_u32(add64(v649, splat64(364u64 as u64)), v624, splat(0u32 as u32));
						v652 = lda_u32(v627, v624);
						v653 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v652);
						sta_u32(add64(v653, splat64(368u64 as u64)), v624, splat(0u32 as u32));
						v656 = lda_u32(v627, v624);
						v657 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v656);
						sta_u32(add64(v657, splat64(372u64 as u64)), v624, splat(0u32 as u32));
						v660 = lda_u32(v627, v624);
						v661 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v660);
						sta_u32(add64(v661, splat64(376u64 as u64)), v624, splat(0u32 as u32));
						v664 = lda_u32(v627, v624);
						v665 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v664);
						sta_u32(add64(v665, splat64(380u64 as u64)), v624, splat(0u32 as u32));
						v668 = lda_u32(v627, v624);
						v669 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v668);
						sta_u32(add64(v669, splat64(384u64 as u64)), v624, splat(0u32 as u32));
						v672 = lda_u32(v627, v624);
						v673 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v672);
						sta_u32(add64(v673, splat64(388u64 as u64)), v624, splat(0u32 as u32));
						v676 = lda_u32(v627, v624);
						v677 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v676);
						sta_u32(add64(v677, splat64(392u64 as u64)), v624, splat(131328u32 as u32));
						v680 = lda_u32(v627, v624);
						v681 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v680);
						sta_u32(add64(v681, splat64(396u64 as u64)), v624, splat(0u32 as u32));
						v684 = lda_u32(v627, v624);
						v685 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v684);
						sta_u32(add64(v685, splat64(400u64 as u64)), v624, splat(0u32 as u32));
						v688 = lda_u32(v627, v624);
						v689 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v688);
						sta_u32(add64(v689, splat64(404u64 as u64)), v624, splat(0u32 as u32));
						v692 = lda_u32(v627, v624);
						v693 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v692);
						sta_u32(add64(v693, splat64(408u64 as u64)), v624, splat(0u32 as u32));
						v696 = lda_u32(v627, v624);
						v697 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v696);
						sta_u32(add64(v697, splat64(412u64 as u64)), v624, splat(0u32 as u32));
						v700 = lda_u32(v627, v624);
						v701 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v700);
						sta_u32(add64(v701, splat64(416u64 as u64)), v624, splat(0u32 as u32));
						v704 = lda_u32(v627, v624);
						v705 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v704);
						sta_u32(add64(v705, splat64(420u64 as u64)), v624, splat(0u32 as u32));
						v708 = lda_u32(v627, v624);
						v709 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v708);
						sta_u32(add64(v709, splat64(424u64 as u64)), v624, splat(0u32 as u32));
						v712 = lda_u32(v627, v624);
						v713 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v712);
						sta_u32(add64(v713, splat64(428u64 as u64)), v624, splat(0u32 as u32));
						v716 = lda_u32(v627, v624);
						v717 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v716);
						sta_u32(add64(v717, splat64(432u64 as u64)), v624, splat(0u32 as u32));
						v720 = lda_u32(v627, v624);
						v721 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v720);
						sta_u32(add64(v721, splat64(436u64 as u64)), v624, splat(0u32 as u32));
						v724 = lda_u32(v627, v624);
						v725 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v724);
						sta_u32(add64(v725, splat64(440u64 as u64)), v624, splat(0u32 as u32));
						v728 = lda_u32(v627, v624);
						v729 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v728);
						sta_u32(add64(v729, splat64(444u64 as u64)), v624, splat(0u32 as u32));
						v732 = lda_u32(v627, v624);
						v733 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v732);
						sta_u32(add64(v733, splat64(448u64 as u64)), v624, splat(0u32 as u32));
						v736 = lda_u32(v627, v624);
						v737 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v736);
						sta_u32(add64(v737, splat64(452u64 as u64)), v624, splat(0u32 as u32));
						v740 = lda_u32(v627, v624);
						v741 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v740);
						sta_u32(add64(v741, splat64(456u64 as u64)), v624, splat(0u32 as u32));
						v744 = lda_u32(v627, v624);
						v745 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v744);
						sta_u32(add64(v745, splat64(460u64 as u64)), v624, splat(0u32 as u32));
						v748 = lda_u32(v627, v624);
						v749 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v748);
						sta_u32(add64(v749, splat64(464u64 as u64)), v624, splat(0u32 as u32));
						v752 = lda_u32(v627, v624);
						v753 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v752);
						sta_u32(add64(v753, splat64(468u64 as u64)), v624, splat(0u32 as u32));
						v756 = lda_u32(v627, v624);
						v757 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v96, v756);
						v758 = (((v96 as u64)) as *const u64).read_unaligned();
						v759 = lda_u32(v627, v624);
						v760 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v758, v759);
						v762 = lda_u64(add64(v760, splat64(24u64 as u64)), v624);
						v763 = (l64(v757)[first(&v624)] as u64);
						v764 = (l64(v762)[first(&v624)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v624, v763, v764);
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v768 = lda_u32(v170, v167);
					v772 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v768.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v773 = and_r(v167, v772);
					v774 = any(&v773);
					if v774 {
						v776 = add64(v119, splat64(32u64 as u64));
						v777 = lda_u32(v776, v773);
						v778 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v777);
						sta_u32(add64(v778, splat64(344u64 as u64)), v773, splat(3u32 as u32));
						v781 = lda_u32(v776, v773);
						v782 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v781);
						sta_u32(add64(v782, splat64(348u64 as u64)), v773, splat(0u32 as u32));
						v785 = lda_u32(v776, v773);
						v786 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v785);
						sta_u32(add64(v786, splat64(352u64 as u64)), v773, splat(0u32 as u32));
						v789 = lda_u32(v776, v773);
						v790 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v789);
						sta_u32(add64(v790, splat64(356u64 as u64)), v773, splat(0u32 as u32));
						v793 = lda_u32(v776, v773);
						v794 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v793);
						sta_u32(add64(v794, splat64(360u64 as u64)), v773, splat(0u32 as u32));
						v797 = lda_u32(v776, v773);
						v798 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v797);
						sta_u32(add64(v798, splat64(364u64 as u64)), v773, splat(0u32 as u32));
						v801 = lda_u32(v776, v773);
						v802 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v801);
						sta_u32(add64(v802, splat64(368u64 as u64)), v773, splat(0u32 as u32));
						v805 = lda_u32(v776, v773);
						v806 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v805);
						sta_u32(add64(v806, splat64(372u64 as u64)), v773, splat(0u32 as u32));
						v809 = lda_u32(v776, v773);
						v810 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v809);
						sta_u32(add64(v810, splat64(376u64 as u64)), v773, splat(0u32 as u32));
						v813 = lda_u32(v776, v773);
						v814 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v813);
						sta_u32(add64(v814, splat64(380u64 as u64)), v773, splat(0u32 as u32));
						v817 = lda_u32(v776, v773);
						v818 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v817);
						sta_u32(add64(v818, splat64(384u64 as u64)), v773, splat(0u32 as u32));
						v821 = lda_u32(v776, v773);
						v822 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v821);
						sta_u32(add64(v822, splat64(388u64 as u64)), v773, splat(0u32 as u32));
						v825 = lda_u32(v776, v773);
						v826 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v825);
						sta_u32(add64(v826, splat64(392u64 as u64)), v773, splat(131328u32 as u32));
						v829 = lda_u32(v776, v773);
						v830 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v829);
						sta_u32(add64(v830, splat64(396u64 as u64)), v773, splat(0u32 as u32));
						v833 = lda_u32(v776, v773);
						v834 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v833);
						sta_u32(add64(v834, splat64(400u64 as u64)), v773, splat(0u32 as u32));
						v837 = lda_u32(v776, v773);
						v838 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v837);
						sta_u32(add64(v838, splat64(404u64 as u64)), v773, splat(0u32 as u32));
						v841 = lda_u32(v776, v773);
						v842 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v841);
						sta_u32(add64(v842, splat64(408u64 as u64)), v773, splat(0u32 as u32));
						v845 = lda_u32(v776, v773);
						v846 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v845);
						sta_u32(add64(v846, splat64(412u64 as u64)), v773, splat(0u32 as u32));
						v849 = lda_u32(v776, v773);
						v850 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v849);
						sta_u32(add64(v850, splat64(416u64 as u64)), v773, splat(0u32 as u32));
						v853 = lda_u32(v776, v773);
						v854 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v853);
						sta_u32(add64(v854, splat64(420u64 as u64)), v773, splat(0u32 as u32));
						v857 = lda_u32(v776, v773);
						v858 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v857);
						sta_u32(add64(v858, splat64(424u64 as u64)), v773, splat(0u32 as u32));
						v861 = lda_u32(v776, v773);
						v862 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v861);
						sta_u32(add64(v862, splat64(428u64 as u64)), v773, splat(0u32 as u32));
						v865 = lda_u32(v776, v773);
						v866 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v865);
						sta_u32(add64(v866, splat64(432u64 as u64)), v773, splat(0u32 as u32));
						v869 = lda_u32(v776, v773);
						v870 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v869);
						sta_u32(add64(v870, splat64(436u64 as u64)), v773, splat(0u32 as u32));
						v873 = lda_u32(v776, v773);
						v874 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v873);
						sta_u32(add64(v874, splat64(440u64 as u64)), v773, splat(0u32 as u32));
						v877 = lda_u32(v776, v773);
						v878 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v877);
						sta_u32(add64(v878, splat64(444u64 as u64)), v773, splat(0u32 as u32));
						v881 = lda_u32(v776, v773);
						v882 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v881);
						sta_u32(add64(v882, splat64(448u64 as u64)), v773, splat(0u32 as u32));
						v885 = lda_u32(v776, v773);
						v886 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v885);
						sta_u32(add64(v886, splat64(452u64 as u64)), v773, splat(0u32 as u32));
						v889 = lda_u32(v776, v773);
						v890 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v889);
						sta_u32(add64(v890, splat64(456u64 as u64)), v773, splat(0u32 as u32));
						v893 = lda_u32(v776, v773);
						v894 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v893);
						sta_u32(add64(v894, splat64(460u64 as u64)), v773, splat(0u32 as u32));
						v897 = lda_u32(v776, v773);
						v898 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v897);
						sta_u32(add64(v898, splat64(464u64 as u64)), v773, splat(0u32 as u32));
						v901 = lda_u32(v776, v773);
						v902 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v901);
						sta_u32(add64(v902, splat64(468u64 as u64)), v773, splat(0u32 as u32));
						v905 = lda_u32(v776, v773);
						v906 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v96, v905);
						v907 = (((v96 as u64)) as *const u64).read_unaligned();
						v908 = lda_u32(v776, v773);
						v909 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v907, v908);
						v911 = lda_u64(add64(v909, splat64(24u64 as u64)), v773);
						v912 = (l64(v906)[first(&v773)] as u64);
						v913 = (l64(v911)[first(&v773)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v773, v912, v913);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v917 = lda_u32(v170, v167);
					v921 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v917.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v922 = and_r(v167, v921);
					v923 = any(&v922);
					if v923 {
						v925 = add64(v119, splat64(36u64 as u64));
						v926 = lda_u32(v925, v922);
						v927 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v926);
						sta_u32(add64(v927, splat64(344u64 as u64)), v922, splat(3u32 as u32));
						v930 = lda_u32(v925, v922);
						v931 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v930);
						sta_u32(add64(v931, splat64(348u64 as u64)), v922, splat(0u32 as u32));
						v934 = lda_u32(v925, v922);
						v935 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v934);
						sta_u32(add64(v935, splat64(352u64 as u64)), v922, splat(0u32 as u32));
						v938 = lda_u32(v925, v922);
						v939 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v938);
						sta_u32(add64(v939, splat64(356u64 as u64)), v922, splat(0u32 as u32));
						v942 = lda_u32(v925, v922);
						v943 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v942);
						sta_u32(add64(v943, splat64(360u64 as u64)), v922, splat(0u32 as u32));
						v946 = lda_u32(v925, v922);
						v947 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v946);
						sta_u32(add64(v947, splat64(364u64 as u64)), v922, splat(0u32 as u32));
						v950 = lda_u32(v925, v922);
						v951 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v950);
						sta_u32(add64(v951, splat64(368u64 as u64)), v922, splat(0u32 as u32));
						v954 = lda_u32(v925, v922);
						v955 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v954);
						sta_u32(add64(v955, splat64(372u64 as u64)), v922, splat(0u32 as u32));
						v958 = lda_u32(v925, v922);
						v959 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v958);
						sta_u32(add64(v959, splat64(376u64 as u64)), v922, splat(65536u32 as u32));
						v962 = lda_u32(v925, v922);
						v963 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v962);
						sta_u32(add64(v963, splat64(380u64 as u64)), v922, splat(0u32 as u32));
						v966 = lda_u32(v925, v922);
						v967 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v966);
						sta_u32(add64(v967, splat64(384u64 as u64)), v922, splat(0u32 as u32));
						v970 = lda_u32(v925, v922);
						v971 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v970);
						sta_u32(add64(v971, splat64(388u64 as u64)), v922, splat(0u32 as u32));
						v974 = lda_u32(v925, v922);
						v975 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v974);
						sta_u32(add64(v975, splat64(392u64 as u64)), v922, splat(131328u32 as u32));
						v978 = lda_u32(v925, v922);
						v979 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v978);
						sta_u32(add64(v979, splat64(396u64 as u64)), v922, splat(0u32 as u32));
						v982 = lda_u32(v925, v922);
						v983 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v982);
						sta_u32(add64(v983, splat64(400u64 as u64)), v922, splat(0u32 as u32));
						v986 = lda_u32(v925, v922);
						v987 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v986);
						sta_u32(add64(v987, splat64(404u64 as u64)), v922, splat(0u32 as u32));
						v990 = lda_u32(v925, v922);
						v991 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v990);
						sta_u32(add64(v991, splat64(408u64 as u64)), v922, splat(0u32 as u32));
						v994 = lda_u32(v925, v922);
						v995 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v994);
						sta_u32(add64(v995, splat64(412u64 as u64)), v922, splat(0u32 as u32));
						v998 = lda_u32(v925, v922);
						v999 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v998);
						sta_u32(add64(v999, splat64(416u64 as u64)), v922, splat(0u32 as u32));
						v1002 = lda_u32(v925, v922);
						v1003 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1002);
						sta_u32(add64(v1003, splat64(420u64 as u64)), v922, splat(0u32 as u32));
						v1006 = lda_u32(v925, v922);
						v1007 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1006);
						sta_u32(add64(v1007, splat64(424u64 as u64)), v922, splat(0u32 as u32));
						v1010 = lda_u32(v925, v922);
						v1011 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1010);
						sta_u32(add64(v1011, splat64(428u64 as u64)), v922, splat(0u32 as u32));
						v1014 = lda_u32(v925, v922);
						v1015 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1014);
						sta_u32(add64(v1015, splat64(432u64 as u64)), v922, splat(0u32 as u32));
						v1018 = lda_u32(v925, v922);
						v1019 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1018);
						sta_u32(add64(v1019, splat64(436u64 as u64)), v922, splat(0u32 as u32));
						v1022 = lda_u32(v925, v922);
						v1023 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1022);
						sta_u32(add64(v1023, splat64(440u64 as u64)), v922, splat(0u32 as u32));
						v1026 = lda_u32(v925, v922);
						v1027 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1026);
						sta_u32(add64(v1027, splat64(444u64 as u64)), v922, splat(0u32 as u32));
						v1030 = lda_u32(v925, v922);
						v1031 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1030);
						sta_u32(add64(v1031, splat64(448u64 as u64)), v922, splat(0u32 as u32));
						v1034 = lda_u32(v925, v922);
						v1035 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1034);
						sta_u32(add64(v1035, splat64(452u64 as u64)), v922, splat(0u32 as u32));
						v1038 = lda_u32(v925, v922);
						v1039 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1038);
						sta_u32(add64(v1039, splat64(456u64 as u64)), v922, splat(0u32 as u32));
						v1042 = lda_u32(v925, v922);
						v1043 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1042);
						sta_u32(add64(v1043, splat64(460u64 as u64)), v922, splat(0u32 as u32));
						v1046 = lda_u32(v925, v922);
						v1047 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1046);
						sta_u32(add64(v1047, splat64(464u64 as u64)), v922, splat(0u32 as u32));
						v1050 = lda_u32(v925, v922);
						v1051 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1050);
						sta_u32(add64(v1051, splat64(468u64 as u64)), v922, splat(0u32 as u32));
						v1054 = lda_u32(v925, v922);
						v1055 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v96, v1054);
						v1056 = (((v96 as u64)) as *const u64).read_unaligned();
						v1057 = lda_u32(v925, v922);
						v1058 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1056, v1057);
						v1060 = lda_u64(add64(v1058, splat64(24u64 as u64)), v922);
						v1061 = (l64(v1055)[first(&v922)] as u64);
						v1062 = (l64(v1060)[first(&v922)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v922, v1061, v1062);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v1066 = lda_u32(v170, v167);
					v1070 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1066.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v1071 = and_r(v167, v1070);
					v1072 = any(&v1071);
					if v1072 {
						v1074 = add64(v119, splat64(40u64 as u64));
						v1075 = lda_u32(v1074, v1071);
						v1076 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1075);
						sta_u32(add64(v1076, splat64(344u64 as u64)), v1071, splat(2u32 as u32));
						v1079 = lda_u32(v1074, v1071);
						v1080 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1079);
						sta_u32(add64(v1080, splat64(348u64 as u64)), v1071, splat(0u32 as u32));
						v1083 = lda_u32(v1074, v1071);
						v1084 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1083);
						sta_u32(add64(v1084, splat64(352u64 as u64)), v1071, splat(0u32 as u32));
						v1087 = lda_u32(v1074, v1071);
						v1088 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1087);
						sta_u32(add64(v1088, splat64(356u64 as u64)), v1071, splat(0u32 as u32));
						v1091 = lda_u32(v1074, v1071);
						v1092 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1091);
						sta_u32(add64(v1092, splat64(360u64 as u64)), v1071, splat(0u32 as u32));
						v1095 = lda_u32(v1074, v1071);
						v1096 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1095);
						sta_u32(add64(v1096, splat64(364u64 as u64)), v1071, splat(0u32 as u32));
						v1099 = lda_u32(v1074, v1071);
						v1100 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1099);
						sta_u32(add64(v1100, splat64(368u64 as u64)), v1071, splat(0u32 as u32));
						v1103 = lda_u32(v1074, v1071);
						v1104 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1103);
						sta_u32(add64(v1104, splat64(372u64 as u64)), v1071, splat(0u32 as u32));
						v1107 = lda_u32(v1074, v1071);
						v1108 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1107);
						sta_u32(add64(v1108, splat64(376u64 as u64)), v1071, splat(0u32 as u32));
						v1111 = lda_u32(v1074, v1071);
						v1112 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1111);
						sta_u32(add64(v1112, splat64(380u64 as u64)), v1071, splat(0u32 as u32));
						v1115 = lda_u32(v1074, v1071);
						v1116 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1115);
						sta_u32(add64(v1116, splat64(384u64 as u64)), v1071, splat(0u32 as u32));
						v1119 = lda_u32(v1074, v1071);
						v1120 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1119);
						sta_u32(add64(v1120, splat64(388u64 as u64)), v1071, splat(0u32 as u32));
						v1123 = lda_u32(v1074, v1071);
						v1124 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1123);
						sta_u32(add64(v1124, splat64(392u64 as u64)), v1071, splat(256u32 as u32));
						v1127 = lda_u32(v1074, v1071);
						v1128 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1127);
						sta_u32(add64(v1128, splat64(396u64 as u64)), v1071, splat(0u32 as u32));
						v1131 = lda_u32(v1074, v1071);
						v1132 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1131);
						sta_u32(add64(v1132, splat64(400u64 as u64)), v1071, splat(0u32 as u32));
						v1135 = lda_u32(v1074, v1071);
						v1136 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1135);
						sta_u32(add64(v1136, splat64(404u64 as u64)), v1071, splat(0u32 as u32));
						v1139 = lda_u32(v1074, v1071);
						v1140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1139);
						sta_u32(add64(v1140, splat64(408u64 as u64)), v1071, splat(0u32 as u32));
						v1143 = lda_u32(v1074, v1071);
						v1144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1143);
						sta_u32(add64(v1144, splat64(412u64 as u64)), v1071, splat(0u32 as u32));
						v1147 = lda_u32(v1074, v1071);
						v1148 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1147);
						sta_u32(add64(v1148, splat64(416u64 as u64)), v1071, splat(0u32 as u32));
						v1151 = lda_u32(v1074, v1071);
						v1152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1151);
						sta_u32(add64(v1152, splat64(420u64 as u64)), v1071, splat(0u32 as u32));
						v1155 = lda_u32(v1074, v1071);
						v1156 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1155);
						sta_u32(add64(v1156, splat64(424u64 as u64)), v1071, splat(0u32 as u32));
						v1159 = lda_u32(v1074, v1071);
						v1160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1159);
						sta_u32(add64(v1160, splat64(428u64 as u64)), v1071, splat(0u32 as u32));
						v1163 = lda_u32(v1074, v1071);
						v1164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1163);
						sta_u32(add64(v1164, splat64(432u64 as u64)), v1071, splat(0u32 as u32));
						v1167 = lda_u32(v1074, v1071);
						v1168 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1167);
						sta_u32(add64(v1168, splat64(436u64 as u64)), v1071, splat(0u32 as u32));
						v1171 = lda_u32(v1074, v1071);
						v1172 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1171);
						sta_u32(add64(v1172, splat64(440u64 as u64)), v1071, splat(0u32 as u32));
						v1175 = lda_u32(v1074, v1071);
						v1176 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1175);
						sta_u32(add64(v1176, splat64(444u64 as u64)), v1071, splat(0u32 as u32));
						v1179 = lda_u32(v1074, v1071);
						v1180 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1179);
						sta_u32(add64(v1180, splat64(448u64 as u64)), v1071, splat(0u32 as u32));
						v1183 = lda_u32(v1074, v1071);
						v1184 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1183);
						sta_u32(add64(v1184, splat64(452u64 as u64)), v1071, splat(0u32 as u32));
						v1187 = lda_u32(v1074, v1071);
						v1188 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1187);
						sta_u32(add64(v1188, splat64(456u64 as u64)), v1071, splat(0u32 as u32));
						v1191 = lda_u32(v1074, v1071);
						v1192 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1191);
						sta_u32(add64(v1192, splat64(460u64 as u64)), v1071, splat(0u32 as u32));
						v1195 = lda_u32(v1074, v1071);
						v1196 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1195);
						sta_u32(add64(v1196, splat64(464u64 as u64)), v1071, splat(0u32 as u32));
						v1199 = lda_u32(v1074, v1071);
						v1200 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1199);
						sta_u32(add64(v1200, splat64(468u64 as u64)), v1071, splat(0u32 as u32));
						v1203 = lda_u32(v1074, v1071);
						v1204 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v96, v1203);
						v1205 = (((v96 as u64)) as *const u64).read_unaligned();
						v1206 = lda_u32(v1074, v1071);
						v1207 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1205, v1206);
						v1209 = lda_u64(add64(v1207, splat64(24u64 as u64)), v1071);
						v1210 = (l64(v1204)[first(&v1071)] as u64);
						v1211 = (l64(v1209)[first(&v1071)] as u64);
						i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1071, v1210, v1211);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v1215 = lda_u32(v170, v167);
				v1219 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v1215.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v1220 = and_r(v167, v1219);
				v1221 = any(&v1220);
				if v1221 {
					v1223 = add64(v119, splat64(44u64 as u64));
					v1224 = lda_u32(v1223, v1220);
					v1225 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1224);
					sta_u32(add64(v1225, splat64(344u64 as u64)), v1220, splat(2u32 as u32));
					v1228 = lda_u32(v1223, v1220);
					v1229 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1228);
					sta_u32(add64(v1229, splat64(348u64 as u64)), v1220, splat(0u32 as u32));
					v1232 = lda_u32(v1223, v1220);
					v1233 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1232);
					sta_u32(add64(v1233, splat64(352u64 as u64)), v1220, splat(0u32 as u32));
					v1236 = lda_u32(v1223, v1220);
					v1237 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1236);
					sta_u32(add64(v1237, splat64(356u64 as u64)), v1220, splat(0u32 as u32));
					v1240 = lda_u32(v1223, v1220);
					v1241 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1240);
					sta_u32(add64(v1241, splat64(360u64 as u64)), v1220, splat(0u32 as u32));
					v1244 = lda_u32(v1223, v1220);
					v1245 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1244);
					sta_u32(add64(v1245, splat64(364u64 as u64)), v1220, splat(0u32 as u32));
					v1248 = lda_u32(v1223, v1220);
					v1249 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1248);
					sta_u32(add64(v1249, splat64(368u64 as u64)), v1220, splat(0u32 as u32));
					v1252 = lda_u32(v1223, v1220);
					v1253 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1252);
					sta_u32(add64(v1253, splat64(372u64 as u64)), v1220, splat(0u32 as u32));
					v1256 = lda_u32(v1223, v1220);
					v1257 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1256);
					sta_u32(add64(v1257, splat64(376u64 as u64)), v1220, splat(0u32 as u32));
					v1260 = lda_u32(v1223, v1220);
					v1261 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1260);
					sta_u32(add64(v1261, splat64(380u64 as u64)), v1220, splat(0u32 as u32));
					v1264 = lda_u32(v1223, v1220);
					v1265 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1264);
					sta_u32(add64(v1265, splat64(384u64 as u64)), v1220, splat(0u32 as u32));
					v1268 = lda_u32(v1223, v1220);
					v1269 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1268);
					sta_u32(add64(v1269, splat64(388u64 as u64)), v1220, splat(0u32 as u32));
					v1272 = lda_u32(v1223, v1220);
					v1273 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1272);
					sta_u32(add64(v1273, splat64(392u64 as u64)), v1220, splat(256u32 as u32));
					v1276 = lda_u32(v1223, v1220);
					v1277 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1276);
					sta_u32(add64(v1277, splat64(396u64 as u64)), v1220, splat(0u32 as u32));
					v1280 = lda_u32(v1223, v1220);
					v1281 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1280);
					sta_u32(add64(v1281, splat64(400u64 as u64)), v1220, splat(0u32 as u32));
					v1284 = lda_u32(v1223, v1220);
					v1285 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1284);
					sta_u32(add64(v1285, splat64(404u64 as u64)), v1220, splat(0u32 as u32));
					v1288 = lda_u32(v1223, v1220);
					v1289 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1288);
					sta_u32(add64(v1289, splat64(408u64 as u64)), v1220, splat(0u32 as u32));
					v1292 = lda_u32(v1223, v1220);
					v1293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1292);
					sta_u32(add64(v1293, splat64(412u64 as u64)), v1220, splat(0u32 as u32));
					v1296 = lda_u32(v1223, v1220);
					v1297 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1296);
					sta_u32(add64(v1297, splat64(416u64 as u64)), v1220, splat(0u32 as u32));
					v1300 = lda_u32(v1223, v1220);
					v1301 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1300);
					sta_u32(add64(v1301, splat64(420u64 as u64)), v1220, splat(0u32 as u32));
					v1304 = lda_u32(v1223, v1220);
					v1305 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1304);
					sta_u32(add64(v1305, splat64(424u64 as u64)), v1220, splat(0u32 as u32));
					v1308 = lda_u32(v1223, v1220);
					v1309 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1308);
					sta_u32(add64(v1309, splat64(428u64 as u64)), v1220, splat(0u32 as u32));
					v1312 = lda_u32(v1223, v1220);
					v1313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1312);
					sta_u32(add64(v1313, splat64(432u64 as u64)), v1220, splat(0u32 as u32));
					v1316 = lda_u32(v1223, v1220);
					v1317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1316);
					sta_u32(add64(v1317, splat64(436u64 as u64)), v1220, splat(0u32 as u32));
					v1320 = lda_u32(v1223, v1220);
					v1321 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1320);
					sta_u32(add64(v1321, splat64(440u64 as u64)), v1220, splat(0u32 as u32));
					v1324 = lda_u32(v1223, v1220);
					v1325 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1324);
					sta_u32(add64(v1325, splat64(444u64 as u64)), v1220, splat(0u32 as u32));
					v1328 = lda_u32(v1223, v1220);
					v1329 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1328);
					sta_u32(add64(v1329, splat64(448u64 as u64)), v1220, splat(0u32 as u32));
					v1332 = lda_u32(v1223, v1220);
					v1333 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1332);
					sta_u32(add64(v1333, splat64(452u64 as u64)), v1220, splat(0u32 as u32));
					v1336 = lda_u32(v1223, v1220);
					v1337 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1336);
					sta_u32(add64(v1337, splat64(456u64 as u64)), v1220, splat(0u32 as u32));
					v1340 = lda_u32(v1223, v1220);
					v1341 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1340);
					sta_u32(add64(v1341, splat64(460u64 as u64)), v1220, splat(0u32 as u32));
					v1344 = lda_u32(v1223, v1220);
					v1345 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1344);
					sta_u32(add64(v1345, splat64(464u64 as u64)), v1220, splat(0u32 as u32));
					v1348 = lda_u32(v1223, v1220);
					v1349 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1348);
					sta_u32(add64(v1349, splat64(468u64 as u64)), v1220, splat(0u32 as u32));
					v1352 = lda_u32(v1223, v1220);
					v1353 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v96, v1352);
					v1354 = (((v96 as u64)) as *const u64).read_unaligned();
					v1355 = lda_u32(v1223, v1220);
					v1356 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1354, v1355);
					v1358 = lda_u64(add64(v1356, splat64(24u64 as u64)), v1220);
					v1359 = (l64(v1353)[first(&v1220)] as u64);
					v1360 = (l64(v1358)[first(&v1220)] as u64);
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1220, v1359, v1360);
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
	} else {
		id51990d4f8616067(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v40, a0, a1, a2, v90, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic187fd7da9ad7479(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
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
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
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
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 9728, 48);
				cpy(at((cx.fp as u64 + 9728), iota(0), 48), [(v43 as u64); 16], &v40, 48);
				v46 = fla(cx.fp as u64 + 9760, 48);
				v47 = ld_u32(((cx.fp as u64 + 9760)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 9764, 48);
				v52 = ld_u32(((cx.fp as u64 + 9764)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = i1db3d8d457601319(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic188ccef55593d04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic18e96fb0b877668(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
			v22 = add_r(v21, splat(112u32 as u32));
			v25 = cat_w(and_r(v22, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v28 = lda_u32(add64(a0, cat_w(v22, R([vdupq_n_u32(0); 1]))), v2);
			v32 = lo::<1, 2>(add64(v25, mul64(sx64(v28), splat64((8i64 as i64) as u64))));
			v34 = add_r(v32, mul_r(a2, splat(120u32 as u32)));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i021c0209f99900d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1953587f5c80e5c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v16: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	v0 = k;
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(v11, v12, v13) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v19 = clt_r(v12, a3);
				v20 = and_r(v11, v19);
				v21 = any(&v20);
				if v21 {
					v27 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v20, v12), 4);
					v28 = ia3dd1fc2a9619cf7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, a0, a1, v27);
					v30 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v20, v9, 0u32, v13, v28);
					v31 = bsl_w(v20, v30, v13);
					if v21 {
						v35 = bsl_r(v20, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v20, v35, v31);
						continue 'l1;
					} else {
						v16 = v31;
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
		return v16;
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1966bf68aac5a23(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i18bf3199e3bc03f9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i08c537deb3d1bd5d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

