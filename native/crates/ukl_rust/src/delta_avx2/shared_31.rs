//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80375b514157c7a4(cx: Cx) {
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
	ie4635e99d8eda4ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8042c01ac90228ad(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v11 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v11 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i807991cc7734095b(cx: Cx) {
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
	i9235d586cc2ee768(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c2dc0c873c25a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = ibdc0c3fea26ad2ef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810047f1ee295a69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v40, v4);
								(v76, v77, v78) = (v69, 4294967295u32, v41);
								break 'b20;
							} else {
								v71 = v41.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v40, v4);
									(v76, v77, v78) = (v82, 4294967295u32, v73);
									break 'b20;
								} else {
									(v76, v77, v78) = (v40, v39, v73);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v77, v76, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v78, v77);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v78, v77);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v78, v77);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81646fc72c4d099a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<1>;
	let mut v220: u32;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v298: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v439: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: u64;
	let mut v452: u32;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v311: R<2>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v361: R<1>;
	let mut v362: u32;
	let mut v355: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v363: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v400: R<1>;
	let mut v401: u32;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v365: R<1>;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v374: R<2>;
	let mut v375: i32;
	let mut v379: R<1>;
	let mut v402: bool;
	let mut v398: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v549: R<1>;
	let mut v555: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v581: u32;
	let mut v393: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v582: bool;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v570: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v428: u32;
	let mut v594: R<2>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v622: R<1>;
	let mut v624: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v636: u32;
	let mut v637: u64;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = icd6ecb6b4d7be6d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = i49762a983e4dd470(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = ifd57abcf92016461(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = ibb301b8679dbdc85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = and_r(v231, v237);
							v239 = orr_r(v186, v238);
							v240 = bic_r(v231, v239);
							v241 = any(&v240);
							if v241 {
								'b25: {
									v248 = mul_r(splat(4u32 as u32), v235);
									v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
									v254 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v251), 1);
									v255 = cat_w(v254, R([vdupq_n_u32(0); 1]));
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v258), 1);
									v264 = add64(v255, sx64(v261));
									v265 = cne_r(v200, splat(268435455u32 as u32));
									v268 = and_r(v265, cne_r(v200, splat(268435454u32 as u32)));
									v269 = and_r(v240, v268);
									v270 = any(&v269);
									if v270 {
										v273 = add_r(splat(5u32 as u32), v175);
										v277 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v269, v273), 4);
										v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, 0u32);
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(splat(v297 as u32), v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v297);
														id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, splat(v297 as u32), v311);
														v313 = bic_r(v307, v239);
														v314 = any(&v313);
														if v314 {
															v317 = v297.wrapping_add(1u32);
															(v296, v297) = (v313, v317);
															continue 'l24;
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
											'b48: {
												v300 = bic_r(v269, v239);
												v301 = v227;
												v302 = and_r(v300, v301);
												v303 = any(&v302);
												if v303 {
													v320 = i6ed1af29f9f60e9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v320);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v325 = eq64(v255, splat64((0i64 as i64) as u64));
											v326 = bic_r(v300, v325);
											v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v330 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v336 = v328;
											sta_u32(v335, v300, v336);
											ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v336);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
								v286 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v283), 1);
								v287 = eq64(v255, v264);
								v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
								v291 = and_r(v240, v290);
								v292 = orr_r(v239, v291);
								v293 = bic_r(v240, v292);
								v294 = any(&v293);
								if v294 {
									'b45: {
										v340 = ided961c3499c679c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v341 = add_r(splat(5u32 as u32), v340);
										v345 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v341), 4);
										v346 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v345);
										v348 = lt64s(splat64((0i64 as i64) as u64), v255);
										v349 = and_r(v293, v348);
										v350 = any(&v349);
										if v350 {
											(v361, v362) = (v349, 0u32);
											'l44: loop {
												'b58: {
													v363 = any(&v361);
													if v363 {
														v382 = clt_r(splat(v362 as u32), v204);
														v383 = and_r(v361, v382);
														v384 = any(&v383);
														if v384 {
															v387 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v76, v137, v140, v143, v146, v205, v149, v104, v199, v362);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v346, v286, splat(v362 as u32), v387);
															v389 = bic_r(v383, v292);
															v390 = any(&v389);
															if v390 {
																v393 = v362.wrapping_add(1u32);
																(v361, v362) = (v389, v393);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v365 = bic_r(v349, v292);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v365, v346, v286, v204, v255);
												v367 = ((-1i64 as i32) as u32);
												v369 = lda_u64(add64(v346, splat64(600u64 as u64)), v365);
												v374 = add64(v346, add64(v369, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 1]))));
												v375 = (v367 as i32);
												sta_u32(v374, v365, splat(v375 as u32));
												ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v365, v346, v286, splat(v375 as u32));
												v379 = bsl_r(v365, add_r(v286, splat(1u32 as u32)), v286);
												v355 = v379;
												break 'b45;
											}
										} else {
											v355 = v286;
											break 'b45;
										}
									}
									'b60: {
										v357 = lt64s(splat64((0i64 as i64) as u64), v264);
										v358 = and_r(v293, v357);
										v359 = any(&v358);
										if v359 {
											(v400, v401) = (v358, 0u32);
											'l59: loop {
												'b73: {
													v402 = any(&v400);
													if v402 {
														v417 = clt_r(splat(v401 as u32), v204);
														v418 = and_r(v400, v417);
														v419 = any(&v418);
														if v419 {
															v422 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v76, v137, v140, v143, v146, v205, v149, v104, v199, v401);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v346, v355, splat(v401 as u32), v422);
															v424 = bic_r(v418, v292);
															v425 = any(&v424);
															if v425 {
																v428 = v401.wrapping_add(1u32);
																(v400, v401) = (v424, v428);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v404 = bic_r(v358, v292);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v404, v346, v355, v204, v264);
												v407 = lda_u64(add64(v346, splat64(600u64 as u64)), v404);
												sta_u32(add64(v346, add64(v407, cat_w(mul_r(splat(4u32 as u32), v355), R([vdupq_n_u32(0); 1])))), v404, splat((1i64 as i32) as u32));
												ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v404, v346, v355, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v398 = orr_r(v292, v293);
									v244 = v398;
									break 'b19;
								} else {
									v244 = v292;
									break 'b19;
								}
							} else {
								v244 = v239;
								break 'b19;
							}
						} else {
							v244 = v186;
							break 'b19;
						}
					}
					v245 = bic_r(v187, v244);
					v246 = any(&v245);
					if v246 {
						v432 = ceq_r(v200, splat(268435455u32 as u32));
						v433 = and_r(v245, v432);
						v434 = orr_r(v244, v433);
						v435 = bic_r(v245, v434);
						v436 = any(&v435);
						if v436 {
							'b39: {
								v439 = (((v153 as u64)) as *const u32).read_unaligned();
								v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v439 as u32), v104), splat(2u32 as u32))));
								v446 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v435, v443), 1);
								v448 = v446;
								v449 = v227;
								v450 = and_r(v435, v449);
								v451 = (cx.fp as u64).wrapping_add(23584);
								v452 = (((base_on(&v450, (v451 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = and_r(v227, splat(if ((v452 != 0u32)) { u32::MAX } else { 0 }));
								v455 = v454;
								v456 = and_r(v435, v455);
								v457 = any(&v456);
								if v457 {
									v460 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v461 = i308dfea2d8e5a69d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, v76, v137, v140, v143, v146, v205, v149, v104, v199, v460);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v464 = v448;
								v466 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v467 = and_r(v435, v466);
								v468 = any(&v467);
								if v468 {
									'b61: {
										v470 = (((v206 as u64)) as *const u32).read_unaligned();
										v471 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v470);
										v472 = i9c70e813db32d1a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v473 = mul_r(splat(8u32 as u32), v200);
										v476 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(0u32 as u32))));
										{ let i = words1(v476); stj_u32(v467, v174, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(1u32 as u32))));
										{ let i = words1(v482); stj_u32(v467, v472, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(2u32 as u32))));
										{ let i = words1(v488); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(3u32 as u32))));
										{ let i = words1(v494); stj_u32(v467, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(4u32 as u32))));
										v502 = add64(splat64(v471 as u64), cat_w(v500, R([vdupq_n_u32(0); 1])));
										v503 = and_r(v467, v455);
										v504 = bic_r(v467, v455);
										v505 = any(&v503);
										if v505 {
											v512 = mul_r(splat(8u32 as u32), v174);
											v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
											v518 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v515), 1);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v521), 1);
											v525 = sub_r(v524, splat(1u32 as u32));
											v526 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v503, 176);
											v528 = i5f589392b9508c00(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v518, v472);
											v529 = fla((cx.fp as u64).wrapping_add(39168), 80);
											id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v528);
											v531 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v503, 80);
											v533 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v529, v472, v525);
											v534 = lo::<1, 2>(v533);
											v537 = v534;
											break 'b61;
										} else {
											v537 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v500); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), v537), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(5u32 as u32))));
										v544 = add64(splat64(v471 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v542); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(6u32 as u32))));
										{ let i = words1(v549); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(7u32 as u32))));
										{ let i = words1(v555); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v505 {
											v560 = (((v209 as u64)) as *const u32).read_unaligned();
											v561 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v560);
											v562 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v564 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ib207fd4680a38827(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v146, v205, v561, v175, v562, v204, false, orr_r(v564, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v570 = orr_r(v434, v467);
									v508 = v570;
									break 'b55;
								} else {
									v508 = v434;
									break 'b55;
								}
							}
							v509 = bic_r(v435, v508);
							v510 = any(&v509);
							if v510 {
								v572 = add_r(splat(5u32 as u32), v175);
								v576 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v509, v572), 4);
								v577 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v576);
								(v580, v581) = (v509, 0u32);
								'l70: loop {
									'b81: {
										v582 = any(&v580);
										if v582 {
											v589 = clt_r(splat(v581 as u32), v204);
											v590 = and_r(v580, v589);
											v591 = any(&v590);
											if v591 {
												v594 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v104, v199, v581);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v577, v200, splat(v581 as u32), v594);
												v596 = bic_r(v590, v508);
												v597 = any(&v596);
												if v597 {
													v600 = v581.wrapping_add(1u32);
													(v580, v581) = (v596, v600);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v584 = and_r(v509, v449);
										v585 = bic_r(v509, v449);
										v586 = any(&v584);
										if v586 {
											v603 = i0ae5c43ea8fa3299(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v137, v146, v149, v104, v171, v173);
											v604 = ifeab028752f2fa4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v603, v171, v173);
											v607 = v604;
											break 'b86;
										} else {
											v607 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v608 = bsl_r(v585, splat(4294967295u32 as u32), v607);
										if v586 {
											v613 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v608), splat(2u32 as u32))));
											v616 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v584, v613), 1);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v577, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v616), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v622 = v464;
										v624 = lda_u64(add64(v577, splat64(600u64 as u64)), v509);
										v629 = add64(v577, add64(v624, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v630 = v622;
										sta_u32(v629, v509, v630);
										ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v509, v577, v200, v630);
										v633 = and_r(v509, v455);
										v634 = any(&v633);
										if v634 {
											v636 = (((v209 as u64)) as *const u32).read_unaligned();
											v637 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v636);
											v638 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v639 = i9c70e813db32d1a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v640 = cne_r(v639, splat(4294967295u32 as u32));
											v641 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i036cecc33f34fdac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v146, v205, v637, v175, v638, v204, v640, orr_r(v641, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v649 = and_r(v454, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v650 = and_r(v509, v649);
									v651 = any(&v650);
									if v651 {
										v653 = (((v209 as u64)) as *const u32).read_unaligned();
										v654 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v653);
										v655 = (((v206 as u64)) as *const u32).read_unaligned();
										v656 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v655);
										v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i05fc3578169048ec(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v654 as u64), splat(v658 as u32), v175, v577, v200);
										return ;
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

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8165369fb01ffb56(cx: Cx) {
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
	i2e43a1beb4cd8399(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81dfa5c31c2069ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v31: i32;
	let mut v32: i64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v74: bool;
	let mut v81: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v133: i32;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v178: bool;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v196: u32;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v182: u32;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v170: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v238: u64;
	let mut v214: R<1>;
	let mut v218: R<1>;
	let mut v216: R<1>;
	let mut v249: u32;
	let mut v252: u32;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v246: u32;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v235: R<1>;
	let mut v254: u64;
	let mut v272: bool;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v256: u32;
	let mut v259: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v421: R<1>;
	let mut v422: u32;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v431: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v433: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v448: u32;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v455: u32;
	let mut v456: bool;
	let mut v457: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v435: u32;
	let mut v436: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v478: u32;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v341: R<2>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v359: R<2>;
	let mut v342: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: u64;
	let mut v365: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: u32;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<1>;
	let mut v408: R<2>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v533: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v380: u32;
	let mut v418: u32;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: u64;
	let mut v556: R<1>;
	let mut v383: u32;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: bool;
	let mut v571: u32;
	let mut v573: u32;
	let mut v574: R<2>;
	let mut v578: R<2>;
	let mut v592: R<2>;
	let mut v596: R<2>;
	let mut v594: R<2>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: u64;
	let mut v603: R<1>;
	let mut v605: u32;
	'b5: {
		v3 = k;
		v19 = 0u32;
		v31 = 0i32;
		v32 = 0i64;
		v35 = 0u64;
		v36 = (cx.fp as u64).wrapping_add(7936);
		v37 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v39 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v39 as u32)));
		v42 = (cx.fp as u64).wrapping_add(19204);
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v44 as u32)));
		v47 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v49 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v47 as u64) as *const u8, (v49 as u64) as *mut u8, 8);
		core::ptr::copy((v49 as u64) as *const u8, (v36 as u64) as *mut u8, 8);
		v52 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v37 as u64) as *mut u8, 0, 8);
		v55 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v37 as u64)) as *mut u32).write_unaligned(((v55 as u32)));
		v59 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v42 as u64)) as *mut u32).write_unaligned(((v59 as u32)));
		core::ptr::copy((v37 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		v63 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 8);
		core::ptr::copy((v63 as u64) as *const u8, (v52 as u64) as *mut u8, 8);
		v66 = (cx.fp as u64).wrapping_add(7940);
		v67 = (((v66 as u64)) as *const u32).read_unaligned();
		v68 = (v67 != 4294967295u32);
		if v68 {
			v70 = (!a2);
			if v70 {
				v73 = v70;
				break 'b5;
			} else {
				v77 = (cx.fp as u64).wrapping_add(8452);
				v78 = (((v77 as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 4294967295u32);
				v73 = v79;
				break 'b5;
			}
		} else {
			v73 = v68;
			break 'b5;
		}
	}
	'b8: {
		v74 = (a5 != 0u64);
		if v74 {
			v81 = (cx.fp as u64).wrapping_add(8452);
			v82 = (((v81 as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 4294967295u32);
			v86 = v83;
			break 'b8;
		} else {
			v86 = v74;
			break 'b8;
		}
	}
	'b11: {
		v87 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v88 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i454f332db417294f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v36);
		v90 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v94 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i454f332db417294f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v52);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		if v73 {
			v99 = fla((cx.fp as u64).wrapping_add(9488), 24);
			v100 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
			v103 = v100;
			break 'b11;
		} else {
			v103 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v86 {
				v107 = splat(if v86 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v73 {
					v117 = fla((cx.fp as u64).wrapping_add(9492), 24);
					v118 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v119 = ceq_r(v118, R([vdupq_n_u32(0); 1]));
					v107 = v119;
					break 'b16;
				} else {
					v107 = splat(if v73 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v107 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v108 = v107;
		v109 = and_r(v3, v108);
		v110 = bic_r(v3, v108);
		v111 = fla((cx.fp as u64).wrapping_add(11024), 24);
		v112 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
		v113 = bsl_r(v110, splat(0u32 as u32), v112);
		if v73 {
			v124 = a2;
			break 'b21;
		} else {
			v124 = v73;
			break 'b21;
		}
	}
	'b24: {
		if v124 {
			v126 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v127 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v128 = ceq_r(v127, R([vdupq_n_u32(0); 1]));
			v131 = v128;
			break 'b24;
		} else {
			v131 = splat(if v124 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v133 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v134 = (v133 as u32);
	(v136, v137, v138, v139) = (v3, a6, splat(v19 as u32), splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v140 = any(&v136);
			if v140 {
				v143 = clt_r(v137, v103);
				v144 = and_r(v136, v143);
				v145 = any(&v144);
				if v145 {
					'b35: {
						v148 = i49e97528332ecf6f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v144, splat64(a0 as u64), v87, v137);
						v149 = cne_r(v148, splat(4294967295u32 as u32));
						v150 = v149;
						v151 = and_r(v144, v150);
						v152 = any(&v151);
						if v152 {
							v155 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v156 = ia28d430d089891c6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v151, a0, a1, a2, v148, v155);
							v158 = bsl_r(v151, cne_r(v156, splat((0i64 as i32) as u32)), v149);
							v161 = v158;
							break 'b35;
						} else {
							v161 = v149;
							break 'b35;
						}
					}
					v162 = v161;
					v163 = and_r(v144, v162);
					v164 = bic_r(v144, v162);
					v166 = bsl_r(v164, splat(0u32 as u32), bsl_r(v163, splat(1u32 as u32), v138));
					v168 = bsl_r(v144, add_r(v139, v166), v139);
					if v145 {
						v170 = add_r(v137, splat(a7 as u32));
						(v136, v137, v138, v139) = (v144, v170, v166, v168);
						continue 'l25;
					} else {
						(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v168);
						break 'b30;
					}
				} else {
					(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
					break 'b30;
				}
			} else {
				(v173, v174, v175, v176, v177) = (v3, a6, splat(v19 as u32), splat(0u32 as u32), v139);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v178 = any(&v173);
				if v178 {
					v190 = clt_r(v174, v113);
					v191 = and_r(v173, v190);
					v192 = any(&v191);
					if v192 {
						'b47: {
							v196 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v197 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v198 = ib0176c211f1cd3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v191, splat64(a0 as u64), v93, splat64(v52 as u64), v196, v174, v197);
							v202 = ceq_r(v198, splat((0i64 as i32) as u32));
							v203 = and_r(v191, v202);
							v204 = bic_r(v191, v203);
							v205 = any(&v204);
							if v205 {
								'b51: {
									if v86 {
										v214 = bsl_r(v204, splat(1u32 as u32), v175);
										v218 = v214;
										break 'b51;
									} else {
										v216 = bsl_r(v204, splat(0u32 as u32), v175);
										v218 = v216;
										break 'b51;
									}
								}
								v220 = bsl_r(v204, add_r(v176, v218), v176);
								v221 = v131;
								v222 = and_r(v204, v221);
								v223 = any(&v222);
								if v223 {
									v226 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v228 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v229 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v230 = i3ee73ce6d2fa491d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v222, a0, v36, v226, v228, v229, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v134);
									v232 = bsl_r(v222, add_r(v177, v230), v177);
									(v210, v211, v212) = (v218, v220, v232);
									break 'b47;
								} else {
									(v210, v211, v212) = (v218, v220, v177);
									break 'b47;
								}
							} else {
								(v210, v211, v212) = (v175, v176, v177);
								break 'b47;
							}
						}
						if v192 {
							v235 = add_r(v174, splat(a7 as u32));
							(v173, v174, v175, v176, v177) = (v191, v235, v210, v211, v212);
							continue 'l30;
						} else {
							(v180, v181) = (v212, v211);
							break 'b38;
						}
					} else {
						(v180, v181) = (v177, v176);
						break 'b38;
					}
				} else {
					(v180, v181) = (v177, v176);
					break 'b38;
				}
			}
			'b50: {
				v182 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v180, a6, a7, a8);
				v183 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v181, a6, a7, a8);
				v185 = ceq_r(a6, splat(0u32 as u32));
				v186 = and_r(v3, v185);
				v187 = any(&v186);
				if v187 {
					'b54: {
						v238 = a9.wrapping_add(0u64);
						if v73 {
							v249 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v186, a3, v182);
							v252 = v249;
							break 'b54;
						} else {
							v252 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v238 as u64)) as *mut u32).write_unaligned(v252);
						v254 = a9.wrapping_add(4u64);
						if v86 {
							v256 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v186, a5, v183);
							v259 = v256;
							break 'b62;
						} else {
							v259 = 4294967295u32;
							break 'b62;
						}
					}
					(((v254 as u64)) as *mut u32).write_unaligned(v259);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v243 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v244 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v246 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v246 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v3, 0u32, splat(v19 as u32), splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v32 as u64), splat(0u32 as u32), splat64(v32 as u64));
			'l55: loop {
				'b65: {
					v272 = any(&v262);
					if v272 {
						v275 = clt_r(splat(v263 as u32), v103);
						v276 = and_r(v262, v275);
						v277 = any(&v276);
						if v277 {
							'b70: {
								v280 = add_r(splat(v263 as u32), a6);
								v281 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v276, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v284 = clt_r(v280, v103);
								v285 = and_r(v276, v284);
								v286 = bic_r(v276, v284);
								v287 = any(&v285);
								if v287 {
									v290 = i49e97528332ecf6f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v285, splat64(a0 as u64), v87, v280);
									v291 = bsl_r(v285, v290, v264);
									v294 = v291;
									break 'b70;
								} else {
									v294 = v264;
									break 'b70;
								}
							}
							'b78: {
								v295 = bsl_r(v286, splat(4294967295u32 as u32), v294);
								v297 = cne_r(v295, splat(4294967295u32 as u32));
								v298 = and_r(v276, v297);
								v299 = bic_r(v276, v297);
								v300 = any(&v298);
								if v300 {
									v302 = ia28d430d089891c6(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v298, a0, a1, a2, v295, v281);
									v303 = bsl_r(v298, v302, v265);
									v306 = v303;
									break 'b78;
								} else {
									v306 = v265;
									break 'b78;
								}
							}
							'b86: {
								v307 = bsl_r(v299, splat((0i64 as i32) as u32), v306);
								v308 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v309 = cne_r(v307, splat((0i64 as i32) as u32));
								v310 = v309;
								v311 = and_r(v276, v310);
								v312 = bic_r(v276, v310);
								v314 = bsl_r(v312, splat(0u32 as u32), bsl_r(v311, splat(1u32 as u32), v266));
								v315 = fla((cx.fp as u64).wrapping_add(16896), 8);
								ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v276, v314, a6, a7, a8);
								v317 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v276, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v276, 8);
								v320 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v324 = and_r(v309, ceq_r(v307, splat(v134 as u32)));
								v325 = and_r(v276, v324);
								v326 = bic_r(v276, v324);
								v328 = bsl_r(v326, splat(0u32 as u32), bsl_r(v325, splat(1u32 as u32), v267));
								v329 = fla((cx.fp as u64).wrapping_add(17408), 8);
								ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v276, v328, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v276, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v276, 8);
								v335 = and_r(v309, splat(if ((v243 != 4294967295u32)) { u32::MAX } else { 0 }));
								v336 = and_r(v276, v335);
								v337 = any(&v336);
								if v337 {
									'b90: {
										if v337 {
											v373 = a1.wrapping_add(32u64);
											v374 = (((v373 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v374)) {
												(v344, v345) = (0u32, v269);
												'l95: loop {
													v346 = add_r(splat(v243 as u32), v268);
													v347 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v348 = add_r(v346, v347);
													v349 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
													v350 = iabe9aee5fa842d7a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, a0, v349, v295);
													v351 = fla((cx.fp as u64).wrapping_add(25344), 80);
													i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, a0, v350);
													v353 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v336, 80);
													v355 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v336, v351, v295, splat(v344 as u32));
													v356 = bsl_w(v336, v355, v345);
													i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v336, a3, v348, v344, v356);
													if v337 {
														v380 = v344.wrapping_add(1u32);
														if v337 {
															v383 = (((v373 as u64)) as *const u32).read_unaligned();
															if ((v380 < v383)) {
																(v344, v345) = (v380, v356);
																continue 'l95;
															} else {
																v359 = v356;
																break 'b90;
															}
														} else {
															v359 = v356;
															break 'b90;
														}
													} else {
														v359 = v356;
														break 'b90;
													}
												}
											} else {
												v359 = v269;
												break 'b90;
											}
										} else {
											v359 = v269;
											break 'b90;
										}
									}
									v360 = add_r(splat(v243 as u32), v268);
									v361 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v362 = add_r(v360, v361);
									v364 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v365 = mul_r(splat(4u32 as u32), v362);
									{ let i = words1(v365); stj_u32(v336, v307, |j| ((0u64.wrapping_add((v364 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i2e5f3ed2bbce7000(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v336, a3, v362, v307);
									v341 = v359;
									break 'b86;
								} else {
									v341 = v269;
									break 'b86;
								}
							}
							'b96: {
								v342 = any(&v325);
								if v342 {
									v389 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v390 = add_r(v270, v389);
									v391 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v393 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v394 = iabe9aee5fa842d7a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, a0, v391, v295);
									v395 = fla((cx.fp as u64).wrapping_add(25344), 80);
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, a0, v394);
									v397 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v325, 80);
									v399 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v325, v395, v295, splat(v393 as u32));
									v400 = bsl_w(v325, v399, v271);
									v402 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v390));
									{ let i = words1(v402); stj_u64(v325, v400, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v408 = v400;
									break 'b96;
								} else {
									v408 = v271;
									break 'b96;
								}
							}
							v409 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v410 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v412 = bsl_r(v276, add_r(v268, v410), v268);
							v413 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v414 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v416 = bsl_r(v276, add_r(v270, v414), v270);
							if v277 {
								v418 = v263.wrapping_add(a7);
								(v262, v263, v264, v265, v266, v267, v268, v269, v270, v271) = (v276, v418, v295, v307, v314, v328, v412, v341, v416, v408);
								continue 'l55;
							} else {
								(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v412, v416);
								break 'b65;
							}
						} else {
							(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v268, v270);
							break 'b65;
						}
					} else {
						(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v3, 0u32, splat(v31 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(0u32 as u32), splat64(v35 as u64), v268, v270);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v431 = any(&v421);
						if v431 {
							v439 = clt_r(splat(v422 as u32), v113);
							v440 = and_r(v421, v439);
							v441 = any(&v440);
							if v441 {
								'b79: {
									v444 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v440, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v446 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v448 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v450 = ib0176c211f1cd3e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, splat64(a0 as u64), v93, splat64(v52 as u64), v448, add_r(splat(v422 as u32), a6), v444);
									{ let i = words1(iota(0)); stj_u32(v440, v450, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v452 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v453 = ceq_r(v452, splat((1i64 as i32) as u32));
									v455 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v456 = (v455 != 0u32);
									v457 = and_r(v453, splat(1));
									v460 = cne_r(v457, splat(((v456 as i32)) as u32));
									v461 = and_r(v440, v460);
									v462 = bic_r(v440, v460);
									v464 = bsl_r(v462, splat((-1i64 as i32) as u32), bsl_r(v461, splat((1i64 as i32) as u32), v423));
									v465 = v464;
									v466 = v131;
									v467 = and_r(v440, v466);
									v468 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
									v471 = and_r(v131, cne_r(v468, splat((0i64 as i32) as u32)));
									v472 = and_r(v440, v471);
									v473 = bic_r(v440, v471);
									v474 = any(&v472);
									if v474 {
										v478 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v480 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v481 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v483 = ia3942996618cdd31(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v472, a0, v36, v478, v480, v481, v465, 0u64, 0u32, 0u64, 0u32, v134);
										v484 = bsl_r(v472, v483, v424);
										v487 = v484;
										break 'b79;
									} else {
										v487 = v424;
										break 'b79;
									}
								}
								'b87: {
									v488 = bsl_r(v473, splat(0u32 as u32), v487);
									v489 = v488;
									v490 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v86 {
										v492 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v494 = bsl_r(v440, cne_r(v492, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v497 = v494;
										break 'b87;
									} else {
										v497 = splat(if v86 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v498 = v497;
									v499 = and_r(v440, v498);
									v500 = bic_r(v440, v498);
									v502 = bsl_r(v500, splat(0u32 as u32), bsl_r(v499, splat(1u32 as u32), v425));
									v503 = fla((cx.fp as u64).wrapping_add(16896), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v502, a6, a7, a8);
									v505 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v440, 8);
									v508 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v509 = v489;
									v510 = fla((cx.fp as u64).wrapping_add(17408), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v509, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v440, 8);
									v514 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v515 = v465;
									v518 = ceq_r(v515, splat(v134 as u32));
									v519 = and_r(v440, v518);
									v520 = bic_r(v440, v518);
									v522 = bsl_r(v520, splat(0u32 as u32), bsl_r(v519, v509, v426));
									v523 = fla((cx.fp as u64).wrapping_add(17920), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v522, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v440, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v440, 8);
									if v86 {
										v528 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v530 = bsl_r(v440, cne_r(v528, splat((0i64 as i32) as u32)), splat(if v86 { u32::MAX } else { 0 }));
										v533 = v530;
										break 'b97;
									} else {
										v533 = splat(if v86 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v534 = v533;
									v535 = and_r(v440, v534);
									v536 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
									v539 = and_r(v533, cne_r(v536, splat(4294967295u32 as u32)));
									v540 = and_r(v440, v539);
									v541 = any(&v540);
									if v541 {
										v543 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v544 = add_r(v543, v427);
										v545 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v546 = add_r(v544, v545);
										v547 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v540, a5, v546, 0u32, v547);
										v549 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(8 * r))));
										v550 = add_r(v549, v427);
										v551 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v552 = add_r(v550, v551);
										v553 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(8 * r))));
										v555 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v556 = mul_r(splat(4u32 as u32), v552);
										{ let i = words1(v556); stj_u32(v540, v553, |j| ((0u64.wrapping_add((v555 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i2e5f3ed2bbce7000(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v540, a5, v552, v553);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v566 = cne_r(v509, splat(0u32 as u32));
									v567 = and_r(v440, v566);
									v568 = any(&v567);
									if v568 {
										'b114: {
											v571 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v573 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v574 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v243 != 4294967295u32)) {
												v592 = bsl_w(v567, splat64(a3 as u64), v428);
												v596 = v592;
												break 'b114;
											} else {
												v594 = bsl_w(v567, splat64(0u64 as u64), v428);
												v596 = v594;
												break 'b114;
											}
										}
										v597 = add_r(splat(v243 as u32), v429);
										v598 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v599 = add_r(v597, v598);
										v600 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v601 = add_r(v430, v600);
										v602 = (l64(v596)[first(&v567) & 7] as u64);
										v603 = i122d272716adcee2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v567, a0, v36, v571, v573, v574, v515, v602, v599, a4, v601, v134);
										v578 = v596;
										break 'b113;
									} else {
										v578 = v428;
										break 'b113;
									}
								}
								v579 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v580 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v582 = bsl_r(v440, add_r(v427, v580), v427);
								v583 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v584 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v586 = bsl_r(v440, add_r(v429, v584), v429);
								v587 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v588 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v590 = bsl_r(v440, add_r(v430, v588), v430);
								if v441 {
									v605 = v422.wrapping_add(a7);
									(v421, v422, v423, v424, v425, v426, v427, v428, v429, v430) = (v440, v605, v464, v488, v502, v522, v582, v578, v586, v590);
									continue 'l65;
								} else {
									v433 = v590;
									break 'b73;
								}
							} else {
								v433 = v430;
								break 'b73;
							}
						} else {
							v433 = v430;
							break 'b73;
						}
					}
					v435 = (words1(v433)[first(&v3) & 7] as u32);
					v436 = iaff70cff03e0b2ba(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v435, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i82141349528a2365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8238a1fbb0f6a8ce(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i4d81e59d69a1dbb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83047c188c3bf212(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `desc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8315dd7b4d9df540(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `rr_string`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83229b5679d91772(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	'b3: {
		v2 = k;
		v11 = fla((cx.fp as u64).wrapping_add(768), 24);
		v12 = fla((cx.fp as u64).wrapping_add(1536), 24);
		ib90af80d2c202157(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v14 = fla((cx.fp as u64).wrapping_add(5120), 24);
		cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
		cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v2, 24);
		v17 = i85ba4b1737049484(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v19 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(46u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = fla((cx.fp as u64).wrapping_add(780), 24);
		v23 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v24 = fla((cx.fp as u64).wrapping_add(776), 24);
		v25 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v28 = orr_r(v19, clt_r(sub_r(v23, v25), splat(2u32 as u32)));
		v29 = v28;
		v30 = bic_r(v2, v29);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v32 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
		v35 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v30);
		v38 = orr_r(v28, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
		v42 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v41, cat_w(sub_r(v42, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v40);
		v50 = orr_r(v38, cne_r(v46, splat((34i64 as i32) as u32)));
		v51 = and_r(v2, v50);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v52, 24);
			v57 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u64(v52, v57, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla((cx.fp as u64).wrapping_add(2312), 24);
			v60 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, add_r(v60, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v63 = fla((cx.fp as u64).wrapping_add(2316), 24);
			v64 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, sub_r(v64, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v67 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words1(iota(0)); stj_u8(v52, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v52, 24);
			v70 = idcd3bcb89dd21002(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v52, v55);
			v71 = bsl_r(v52, v70, splat(if false { u32::MAX } else { 0 }));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v74;
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83432e4bbb8b6097(cx: Cx) {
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
	i702ad21fd8650d3c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

