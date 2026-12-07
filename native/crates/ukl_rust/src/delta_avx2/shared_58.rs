//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_admitted`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa1d98847d24438(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i32;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v131: bool;
	let mut v150: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	'b3: {
		v4 = k;
		v20 = 0i32;
		v21 = add64(a0, splat64(208u64 as u64));
		v22 = lda_u32(v21, v4);
		v23 = ceq_r(v22, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			v28 = ic6a7a7b23b08d86b(cx, fp.wrapping_add(35840), v25, a0, a1, a2);
			v30 = bsl_r(v25, ceq_r(v28, R([vdupq_n_u32(0); 1])), v23);
			v33 = v30;
			break 'b3;
		} else {
			v33 = v23;
			break 'b3;
		}
	}
	'b8: {
		v34 = v33;
		v35 = and_r(v4, v34);
		v36 = bic_r(v4, v35);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v40 = lda_u32(add64(a0, splat64(180u64 as u64)), v36);
				v41 = ib6d3d331c0db8ca5(cx, fp.wrapping_add(45568), v36, a0, a1, a2);
				v42 = id8d8d095ff8afe34(cx, fp.wrapping_add(45568), v36, a0, v40, v41, splat(5u32 as u32));
				v43 = lda_u64(a1, v36);
				v45 = lda_u32_o(add64(v43, splat64(408u64 as u64)), v36);
				v46 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v47 = lda_u64(a1, v36);
				v49 = lda_u32_o(add64(v47, splat64(412u64 as u64)), v36);
				v50 = cat_w(v49, R([vdupq_n_u32(0); 1]));
				v51 = fla((fp as u64).wrapping_add(10240), 368);
				v52 = lda_u32(v21, v36);
				v54 = lda_u64(add64(a1, splat64(24u64 as u64)), v36);
				v56 = lda_u64(add64(a1, splat64(40u64 as u64)), v36);
				v57 = fla((fp as u64).wrapping_add(22016), 368);
				v58 = (l64(a0)[first(&v36) & 7] as u64);
				v60 = eq64(a0, splat64(v58 as u64));
				v61 = bic_r(v36, v60);
				v62 = any(&v61);
				if v62 {
					v67 = (words1(v52)[first(&v36) & 7] as u32);
					v68 = (fp as u64).wrapping_add(22016);
					v69 = (fp as u64).wrapping_add(66560);
					i2e12a009e2bc0c1a(cx, fp.wrapping_add(35840), v36, a0, v67, 0u32, v54, 1u32, v56, v68.wrapping_sub(v69));
					break 'b9;
				} else {
					v73 = (words1(v52)[first(&v36) & 7] as u32);
					v74 = (fp as u64).wrapping_add(22016);
					v75 = (fp as u64).wrapping_add(66560);
					i5ef533751258b67e(cx, fp.wrapping_add(35840), v36, v58, v73, 0u32, v54, 1u32, v56, v74.wrapping_sub(v75));
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(22016), &v36, 368);
			v80 = ic5e51a3651354bbb(cx, fp.wrapping_add(35840), v36, v51);
			(v82, v83, v84, v85) = (v36, v80, v35, splat(if true { u32::MAX } else { 0 }));
			'l10: loop {
				'b15: {
					v86 = any(&v82);
					if v86 {
						v94 = cne_r(v83, splat(4294967295u32 as u32));
						v95 = and_r(v82, v94);
						v96 = any(&v95);
						if v96 {
							'b20: {
								v99 = lda_u32(v21, v95);
								v100 = id8d8d095ff8afe34(cx, fp.wrapping_add(35840), v95, a0, v99, v83, splat(2u32 as u32));
								v102 = ne64(v100, v42);
								v103 = and_r(v95, v102);
								v104 = bic_r(v95, v103);
								v105 = bic_r(v104, v84);
								v106 = any(&v105);
								if v106 {
									'b21: {
										v109 = lda_u32(v21, v105);
										v110 = id8d8d095ff8afe34(cx, fp.wrapping_add(35840), v105, a0, v109, v83, splat(3u32 as u32));
										v111 = lda_u32(v21, v105);
										v112 = id8d8d095ff8afe34(cx, fp.wrapping_add(35840), v105, a0, v111, v83, splat(4u32 as u32));
										v113 = eq64(v110, v46);
										v114 = eq64(v110, v50);
										v115 = v114;
										v116 = and_r(v105, v115);
										v117 = bic_r(v105, v115);
										v118 = any(&v116);
										if v118 {
											v126 = i77bd264e7536f462(cx, fp.wrapping_add(35840), v116, a0, a1, v112, a3);
											v127 = and_r(v126, splat(1));
											v130 = v127;
											break 'b21;
										} else {
											v130 = splat(v20 as u32);
											break 'b21;
										}
									}
									'b26: {
										v131 = any(&v117);
										if v131 {
											v133 = i2a5f3ccf0ef9505e(cx, fp.wrapping_add(35840), v117, a0, a1, a2, a3, true, v113, v112);
											v135 = bsl_r(v117, and_r(v133, splat(1)), v130);
											v138 = v135;
											break 'b26;
										} else {
											v138 = v130;
											break 'b26;
										}
									}
									v139 = cne_r(v138, R([vdupq_n_u32(0); 1]));
									v140 = i2a5f3ccf0ef9505e(cx, fp.wrapping_add(35840), v105, a0, a1, a2, a3, false, v113, v112);
									v142 = orr_r(v140, and_r(v114, v139));
									v145 = and_r(ceq_r(v139, R([vdupq_n_u32(0); 1])), v142);
									v146 = and_r(v105, v145);
									v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v85);
									v148 = orr_r(v84, v146);
									(v121, v122) = (v148, v147);
									break 'b20;
								} else {
									(v121, v122) = (v84, v85);
									break 'b20;
								}
							}
							v123 = bic_r(v95, v121);
							v124 = any(&v123);
							if v124 {
								v150 = ic5e51a3651354bbb(cx, fp.wrapping_add(35840), v123, v51);
								(v82, v83, v84, v85) = (v123, v150, v121, v122);
								continue 'l10;
							} else {
								(v88, v89) = (v121, v122);
								break 'b15;
							}
						} else {
							(v88, v89) = (v84, v85);
							break 'b15;
						}
					} else {
						(v88, v89) = (v84, v85);
						break 'b15;
					}
				}
				v90 = bic_r(v36, v88);
				v91 = bsl_r(v90, splat(if true { u32::MAX } else { 0 }), v89);
				v65 = v91;
				break 'b8;
			}
		} else {
			v65 = splat(if true { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v65;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibaa83e93e8dbf2b0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v11 as u32), a2);
	v16 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v9 as u64))) as *const u32, v12.0[r], v0.0[r]) }]);
	v17 = i6c2029adf23c09f0(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = ic3769cb257134eb6(cx, fp.wrapping_add(8704), v0, v17, and_r(a3, splat(268435455u32 as u32)), a4);
	return v19;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb072a80b59be181(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v50: bool;
	let mut v43: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v61: bool;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: bool;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v91: bool;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v89: bool;
	'b3: {
		v6 = k;
		v17 = (fp as u64).wrapping_add(7424);
		v18 = (fp as u64).wrapping_add(48128);
		i1a24eaf414c40895(cx, fp.wrapping_add(28160), v6, a0, a1, a2, true, v17.wrapping_sub(v18));
		v22 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i3da52405010071fc(cx, fp.wrapping_add(28160), v6, a0, v24);
		v26 = (fp as u64).wrapping_add(21248);
		v27 = (fp as u64).wrapping_add(31232);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(28160), v6, v25, v22, v26.wrapping_sub(v27));
		v31 = (((v26.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v32 = (((v23 as u64)) as *const u32).read_unaligned();
		v33 = i3da52405010071fc(cx, fp.wrapping_add(28160), v6, a0, v32);
		v34 = (fp as u64).wrapping_add(28160);
		core::ptr::copy((v26 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v50 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v43 = (((v34 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(24u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				if ((v47 >= v45)) {
					v61 = false;
					break 'b6;
				} else {
					v53 = 16u32.wrapping_mul(v47);
					(((v46 as u64)) as *mut u32).write_unaligned(v53);
					v55 = v31.wrapping_add(28u64);
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					(((v55 as u64)) as *mut u32).write_unaligned(((v56 ^ 1u32)));
					v59 = (v53 < v45);
					v61 = v59;
					break 'b6;
				}
			}
			'b9: {
				v62 = (fp as u64).wrapping_add(26112);
				v63 = (fp as u64).wrapping_add(37888);
				i12390aa907de7a8b(cx, fp.wrapping_add(28160), v6, v17, v62.wrapping_sub(v63));
				v66 = (((v62 as u64)) as *const u32).read_unaligned();
				v67 = (fp as u64).wrapping_add(26880);
				i12390aa907de7a8b(cx, fp.wrapping_add(28160), v6, v17, v67.wrapping_sub(v63));
				v71 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v72 = v66.wrapping_add(v71);
				core::ptr::copy((v26 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v74 = (((v34 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v77 = v72.wrapping_mul(v76);
				v78 = v31.wrapping_add(32u64);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				if ((v79 >= v77)) {
					v91 = false;
					break 'b9;
				} else {
					v83 = 16u32.wrapping_mul(v79);
					(((v78 as u64)) as *mut u32).write_unaligned(v83);
					v85 = v31.wrapping_add(36u64);
					v86 = (((v85 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(((v86 ^ 1u32)));
					v89 = (v83 < v77);
					v91 = v89;
					break 'b9;
				}
			}
			if v61 {
				v50 = v61;
				break 'b3;
			} else {
				v50 = v91;
				break 'b3;
			}
		}
	}
	return v50;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb102ebb3d71766b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i5e6d5aa93a60ecd6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb3e412070bfd48c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i43a04acedb4eacf0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_insert_patterns`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb91816e976a488a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v4: R<1>;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v51: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v55: u32;
	let mut v59: bool;
	let mut v56: bool;
	let mut v61: bool;
	let mut v64: bool;
	let mut v326: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v89: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v113: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v83: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v84: bool;
	let mut v154: u32;
	let mut v318: u32;
	let mut v146: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v155: bool;
	let mut v160: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v175: u32;
	let mut v242: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v190: bool;
	let mut v310: u32;
	let mut v193: u32;
	let mut v200: u32;
	let mut v204: u32;
	let mut v205: bool;
	let mut v255: u32;
	let mut v207: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v236: bool;
	let mut v252: u32;
	let mut v304: u32;
	let mut v239: u32;
	let mut v308: u32;
	let mut v264: u32;
	let mut v274: u32;
	let mut v298: bool;
	let mut v276: u32;
	let mut v301: u32;
	'b4: {
		v4 = k;
		v27 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v34, v35) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v37 = 2784u32.wrapping_add(16u32.wrapping_mul(v34));
					v40 = (((a0.wrapping_add(((v37 as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v37.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v48 = (((a0.wrapping_add(((v37.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v48 != 0u32)) {
						v55 = v35;
						break 'b7;
					} else {
						'b12: {
							v59 = (v44 > 0u32);
							if v59 {
								v61 = iad2f6a1cd1e7ca2d(cx, fp.wrapping_add(7168), v4, a0, v31, v34);
								v64 = v61;
								break 'b12;
							} else {
								v64 = v59;
								break 'b12;
							}
						}
						if ((0u32 < v44)) {
							(v67, v68) = (0u32, v35);
							'l19: loop {
								'b35: {
									'b24: {
										v74 = (((a0.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v40.wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
										v78 = (((a0.wrapping_add(((v74.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
										v79 = v74.wrapping_add(48u32);
										if v64 {
											'b25: {
												v89 = (((a0.wrapping_add(((v74.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v89 == 0u32)) {
													v96 = 0u32;
													break 'b25;
												} else {
													if ((v89 == 2u32)) {
														v96 = 3u32;
														break 'b25;
													} else {
														v103 = (((a0.wrapping_add(((v74.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
														if ((v103 == 4294967295u32)) {
															v96 = 1u32;
															break 'b25;
														} else {
															v96 = 2u32;
															break 'b25;
														}
													}
												}
											}
											if ((v96 == 3u32)) {
												v83 = v68;
												break 'b35;
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									i26ebb48e3b1737c3(cx, fp.wrapping_add(7168), v4, a0, v74);
									if ((0u32 < v78)) {
										(v113, v114, v115) = (v79, v68, 0u32);
										'l34: loop {
											'b42: {
												v118 = (((a0.wrapping_add(((v113 as u64))) as u64)) as *const u32).read_unaligned();
												v122 = (((a0.wrapping_add(((v113.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												v125 = a0.wrapping_add(((v113.wrapping_add(8u32) as u64)));
												v126 = (((v125 as u64)) as *const u32).read_unaligned();
												v130 = (((a0.wrapping_add(((v113.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v134 = (((a0.wrapping_add(((v113.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
												if ((v118 == 2u32)) {
													if ((((v130 & 33423360u32)) != 0u32)) {
														v146 = (((a0.wrapping_add(((v113.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
														v147 = (((v125 as u64)) as *const u32).read_unaligned();
														v151 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v147))));
														(v157, v158, v159) = (0u32, v151, v114);
														'l45: loop {
															'b57: {
																v160 = 17u32.wrapping_add(v157);
																if ((((v130.wrapping_shr(v160 as u32) & 1u32)) != 0u32)) {
																	v168 = (((a0.wrapping_add(((v158.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																	v169 = i11e95ec8f1589f33(cx, fp.wrapping_add(7168), v4, a0, v158, v146, 1u32);
																	v171 = (v168 & ((!v169)));
																	if ((v171 != 0u32)) {
																		v183 = (((a0.wrapping_add(((v158.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v187 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		v190 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v183, ((v187 | v171.wrapping_shl(16u32 as u32))));
																		if v190 {
																			v193 = v159.wrapping_add(1u32);
																			v175 = v193;
																			break 'b57;
																		} else {
																			v175 = v159;
																			break 'b57;
																		}
																	} else {
																		v175 = v159;
																		break 'b57;
																	}
																} else {
																	v175 = v159;
																	break 'b57;
																}
															}
															if ((v130.wrapping_shr(v160.wrapping_add(1u32) as u32) == 0u32)) {
																v154 = v175;
																break 'b42;
															} else {
																v200 = (((a0.wrapping_add(((v158.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v204 = v158.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v200))));
																v205 = any(&v4);
																if v205 {
																	v207 = v157.wrapping_add(1u32);
																	if v205 {
																		if ((v207 < 8u32)) {
																			(v157, v158, v159) = (v207, v204, v175);
																			continue 'l45;
																		} else {
																			v154 = v175;
																			break 'b42;
																		}
																	} else {
																		v154 = v175;
																		break 'b42;
																	}
																} else {
																	v154 = v175;
																	break 'b42;
																}
															}
														}
													} else {
														v154 = v114;
														break 'b42;
													}
												} else {
													v154 = v114;
													break 'b42;
												}
											}
											'b54: {
												v155 = any(&v4);
												if v155 {
													'b60: {
														if ((v118 != 5u32)) {
															if ((v118 != 7u32)) {
																if ((v118 != 9u32)) {
																	if ((((v130 & 255u32)) == 255u32)) {
																		if ((v134 != 0u32)) {
																			v236 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v122, ((v126 | v134.wrapping_shl(16u32 as u32))));
																			if v236 {
																				v239 = v154.wrapping_add(1u32);
																				v242 = v239;
																				break 'b60;
																			} else {
																				v242 = v154;
																				break 'b60;
																			}
																		} else {
																			v242 = v154;
																			break 'b60;
																		}
																	} else {
																		v242 = v154;
																		break 'b60;
																	}
																} else {
																	v242 = v154;
																	break 'b60;
																}
															} else {
																v242 = v154;
																break 'b60;
															}
														} else {
															v242 = v154;
															break 'b60;
														}
													}
													'b79: {
														if v155 {
															if ((0u32 < v126)) {
																(v244, v245) = (0u32, 0u32);
																'l86: loop {
																	'b103: {
																		'b98: {
																			v252 = (((a0.wrapping_add(((v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v244)))) as u64))) as u64)) as *const u32).read_unaligned();
																			if ((v252 == 1u32)) {
																				break 'b98;
																			} else {
																				if ((v252 == 4u32)) {
																					break 'b98;
																				} else {
																					if ((v252 == 5u32)) {
																						break 'b98;
																					} else {
																						v274 = v245;
																						break 'b103;
																					}
																				}
																			}
																		}
																		v264 = (v245 | 1u32.wrapping_shl(v244 as u32));
																		v274 = v264;
																		break 'b103;
																	}
																	if v155 {
																		v276 = v244.wrapping_add(1u32);
																		if v155 {
																			if ((v276 < v126)) {
																				(v244, v245) = (v276, v274);
																				continue 'l86;
																			} else {
																				v255 = v274;
																				break 'b79;
																			}
																		} else {
																			v255 = v274;
																			break 'b79;
																		}
																	} else {
																		v255 = v274;
																		break 'b79;
																	}
																}
															} else {
																v255 = 0u32;
																break 'b79;
															}
														} else {
															v255 = 0u32;
															break 'b79;
														}
													}
													'b97: {
														if ((v118 == 1u32)) {
															if ((((v130.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																if ((((v130 & 255u32)) == 255u32)) {
																	if ((v255 != 0u32)) {
																		v298 = i49853207d3e41fe8(cx, fp.wrapping_add(7168), v4, a0, v27, v29, v122, ((v126 | v255.wrapping_shl(16u32 as u32))));
																		if v298 {
																			v301 = v242.wrapping_add(1u32);
																			v304 = v301;
																			break 'b97;
																		} else {
																			v304 = v242;
																			break 'b97;
																		}
																	} else {
																		v304 = v242;
																		break 'b97;
																	}
																} else {
																	v304 = v242;
																	break 'b97;
																}
															} else {
																v304 = v242;
																break 'b97;
															}
														} else {
															v304 = v242;
															break 'b97;
														}
													}
													v308 = v113.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v126))));
													(v218, v219) = (v308, v304);
													break 'b54;
												} else {
													(v218, v219) = (v113, v154);
													break 'b54;
												}
											}
											if v155 {
												v310 = v115.wrapping_add(1u32);
												if v155 {
													if ((v310 < v78)) {
														(v113, v114, v115) = (v218, v219, v310);
														continue 'l34;
													} else {
														v83 = v219;
														break 'b35;
													}
												} else {
													v83 = v219;
													break 'b35;
												}
											} else {
												v83 = v219;
												break 'b35;
											}
										}
									} else {
										v83 = v68;
										break 'b35;
									}
								}
								v84 = any(&v4);
								if v84 {
									v318 = v67.wrapping_add(1u32);
									if v84 {
										if ((v318 < v44)) {
											(v67, v68) = (v318, v83);
											continue 'l19;
										} else {
											v55 = v83;
											break 'b7;
										}
									} else {
										v55 = v83;
										break 'b7;
									}
								} else {
									v55 = v83;
									break 'b7;
								}
							}
						} else {
							v55 = v35;
							break 'b7;
						}
					}
				}
				v56 = any(&v4);
				if v56 {
					v326 = v34.wrapping_add(1u32);
					if v56 {
						if ((v326 < a1)) {
							(v34, v35) = (v326, v55);
							continue 'l3;
						} else {
							v51 = v55;
							break 'b4;
						}
					} else {
						v51 = v55;
						break 'b4;
					}
				} else {
					v51 = v55;
					break 'b4;
				}
			}
		} else {
			v51 = 0u32;
			break 'b4;
		}
	}
	return v51;
}

/// `po_free`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbcd16ca56ad8811(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v36: u64;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: u32;
	v1 = k;
	v8 = i7d203afa2a51c2e8(cx, fp.wrapping_add(10752), v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(9984), 4);
					v36 = (fp as u64).wrapping_add(9984);
					{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v20, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v20, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
					v26 = i04c69aa2b5badc1c(cx, fp.wrapping_add(10752), v20, splat64(a0 as u64), splat64(a1 as u64), a2, v11, v36);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc16babfbcb67873(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v21: bool;
	let mut v22: u32;
	let mut v39: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v43: u8;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u64;
	let mut v54: u8;
	let mut v66: u32;
	let mut v60: u8;
	let mut v50: u32;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: bool;
	let mut v82: u8;
	let mut v84: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v98: u64;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: bool;
	let mut v105: u64;
	let mut v125: i64;
	let mut v129: i64;
	let mut v127: i64;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v131: bool;
	let mut v114: u32;
	'b3: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v22 = i3fb0740618ec27bf(cx, fp.wrapping_add(5120), v5, a0, a1);
		if ((((v22 & 65535u32)) != 44u32)) {
			v39 = false;
			break 'b3;
		} else {
			'b6: {
				v27 = (fp as u64).wrapping_add(1536);
				v28 = (fp as u64).wrapping_add(5632);
				id706cc209a3b9c5c(cx, fp.wrapping_add(4096), v5, a0, a1, v27.wrapping_sub(v28));
				v32 = (((v27.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v34 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v36 = (((v27.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v37 = (v34 < v36);
				if v37 {
					v43 = (((v32.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
					v45 = (((v43 as i32)) == (45i64 as i32));
					v48 = v45;
					break 'b6;
				} else {
					v48 = v37;
					break 'b6;
				}
			}
			'b11: {
				if v37 {
					'b12: {
						v53 = v32.wrapping_add(((v34 as u64)));
						v54 = (((v53 as u64)) as *const u8).read_unaligned();
						if ((((v54 as i32)) == (45i64 as i32))) {
							break 'b12;
						} else {
							v60 = (((v53 as u64)) as *const u8).read_unaligned();
							if ((((v60 as i32)) == (43i64 as i32))) {
								break 'b12;
							} else {
								v66 = v34;
								break 'b11;
							}
						}
					}
					v50 = v34.wrapping_add(1u32);
					v66 = v50;
					break 'b11;
				} else {
					v66 = v34;
					break 'b11;
				}
			}
			if ((v66 == v36)) {
				v39 = false;
				break 'b3;
			} else {
				'b19: {
					if v48 {
						v73 = 9223372036854775808u64;
						break 'b19;
					} else {
						v73 = 9223372036854775807u64;
						break 'b19;
					}
				}
				'b23: {
					if ((v66 < v36)) {
						(v76, v77, v78, v79) = (v66, 0u64, v9, v21);
						'l22: loop {
							'b33: {
								'b28: {
									v82 = (((v32.wrapping_add(((v76 as u64))) as u64)) as *const u8).read_unaligned();
									v84 = ((v82 as u32)).wrapping_sub(48u32);
									if ((v84 > 9u32)) {
										break 'b28;
									} else {
										v98 = (v84 as u64);
										if ((v77 > v73.wrapping_sub(v98).checked_div(10u64).unwrap_or(0))) {
											break 'b28;
										} else {
											v105 = v77.wrapping_mul(10u64).wrapping_add(v98);
											(v107, v108, v109) = (v78, v105, v79);
											break 'b33;
										}
									}
								}
								v95 = orr_r(v78, v5);
								(v107, v108, v109) = (v95, v77, false);
								break 'b33;
							}
							v110 = bic_r(v5, v107);
							v111 = any(&v110);
							if v111 {
								v114 = if any(&v110) { v76.wrapping_add(1u32) } else { v76 };
								if v111 {
									if ((v114 < v36)) {
										(v76, v77, v78, v79) = (v114, v108, v107, v109);
										continue 'l22;
									} else {
										(v87, v88, v89) = (v107, v108, v109);
										break 'b23;
									}
								} else {
									(v87, v88, v89) = (v107, v108, v109);
									break 'b23;
								}
							} else {
								(v87, v88, v89) = (v107, v108, v109);
								break 'b23;
							}
						}
					} else {
						(v87, v88, v89) = (v9, 0u64, v21);
						break 'b23;
					}
				}
				v90 = bic_r(v5, v87);
				v91 = any(&v90);
				if v91 {
					'b34: {
						if v48 {
							v125 = (0u64.wrapping_sub(v88) as i64);
							v129 = v125;
							break 'b34;
						} else {
							v127 = (v88 as i64);
							v129 = v127;
							break 'b34;
						}
					}
					(((a2 as u64)) as *mut i64).write_unaligned(v129);
					v131 = if any(&v90) { true } else { v89 };
					v39 = v131;
					break 'b3;
				} else {
					v39 = v89;
					break 'b3;
				}
			}
		}
	}
	return v39;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc4f241b1fa28d5a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v53: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i1a24eaf414c40895(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i6f16174e505e7481(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v51 = v42.wrapping_mul(v40).wrapping_mul(6u32);
			v53 = v51;
			break 'b3;
		}
	}
	return v53;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc6bf28e957886a6(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: u64;
	let mut v75: u64;
	let mut v88: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v134: u64;
	let mut v135: u32;
	let mut v140: R<1>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v158: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v175: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7680);
	v58 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7680), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v65 = cne_r(a27, splat(0u32 as u32));
	v66 = and_r(v11, v65);
	v67 = bic_r(v11, v66);
	v68 = any(&v67);
	if v68 {
		'b7: {
			if ((v50 == 0u32)) {
				v73 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v57 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
				v75 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v67, v73);
				if ((v75 != 0u64)) {
					(((v75.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v75.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v68 {
				if ((0u32 < v52)) {
					v88 = 0u32;
					'l13: loop {
						'b18: {
							v94 = ((v88.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v95 = a4.wrapping_add(v94);
							v96 = a5.wrapping_add(v94);
							v101 = (((v95.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								'b19: {
									v112 = (((v96.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v113 = (v112 != 0u32);
									if v113 {
										v127 = splat(if v113 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v67, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v129 = bsl_r(v67, ceq_r(v127, R([vdupq_n_u32(0); 1])), splat(if v102 { u32::MAX } else { 0 }));
								v116 = v129;
								break 'b18;
							} else {
								v116 = splat(if v102 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v117 = v116;
							v118 = and_r(v67, v117);
							v119 = any(&v118);
							if v119 {
								v134 = v95.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v135 = (((v134 as u64)) as *const u32).read_unaligned();
								(((v134 as u64)) as *mut u32).write_unaligned(v135.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v140 = bic_r(v67, v117);
							if v119 {
								v145 = a1.wrapping_add((((v88.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v148 = a2.wrapping_add(((v88.wrapping_mul(v56) as u64)));
								v149 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v57 as u64) as *const u8, (v149 as u64) as *mut u8, 176);
								v152 = (((v148.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v152 != 0u64)) {
									v162 = (((v145.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v163 = i3da52405010071fc(cx, fp.wrapping_add(28672), v118, v149, v162);
									v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v156 = v165;
									break 'b27;
								} else {
									if v119 {
										v169 = (((v145.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v170 = i3da52405010071fc(cx, fp.wrapping_add(28672), v118, v149, v169);
										v172 = (((v170.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
										v156 = v172;
										break 'b27;
									} else {
										v156 = v49;
										break 'b27;
									}
								}
							} else {
								v156 = v49;
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v140, splat(0u32 as u32), splat(v156 as u32)))[first(&v67) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v67, v95, v158);
						if v68 {
							v175 = v88.wrapping_add(1u32);
							if v68 {
								if ((v175 < v52)) {
									v88 = v175;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v67);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibce37b760f8f7f6c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v16: R<1>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u32;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v188: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v218: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v235: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v250: u32;
	let mut v254: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: u32;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v312: u64;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v357: R<1>;
	let mut v359: u32;
	let mut v363: R<1>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(45568);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(28672), v16, v69.wrapping_sub(v70));
	v73 = fla((fp as u64).wrapping_add(7936), 176);
	v74 = (l64(v73)[first(&v16) & 7] as u64);
	core::ptr::copy((v74 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v76 = i1589d6829c219f01(cx, fp.wrapping_add(28672), v16, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = i31c96e1c255d59d3(cx, fp.wrapping_add(28672), v16, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v67) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v96 = v95.wrapping_add(360u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v16, v117);
			v119 = bic_r(v16, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (((v84.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v124 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v123);
				v126 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v127 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v126);
				v129 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v130 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v129);
				v132 = (((v84.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v133 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v132);
				v135 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v135);
				v138 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v139 = i3da52405010071fc(cx, fp.wrapping_add(28672), v119, v69, v138);
				v140 = v136.wrapping_add(324u64);
				v141 = (((v140 as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v141 as u32), v110), splat(3u32 as u32))));
				v148 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v119, v145), 1);
				v150 = cne_r(v148, splat(1610612737u32 as u32));
				v151 = and_r(v119, v150);
				v152 = orr_r(v118, v151);
				v153 = bic_r(v119, v152);
				v154 = any(&v153);
				if v154 {
					'b16: {
						v157 = (((v87 as u64)) as *const u32).read_unaligned();
						v159 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = (((v140 as u64)) as *const u32).read_unaligned();
						v164 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v160 as u32), v110), splat(0u32 as u32))));
						v167 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v153, v164), 1);
						v168 = iea754ffa438d9f03(cx, fp.wrapping_add(28672), v153, v124, v167, v157);
						v169 = ia9f95d7cc8b66d90(cx, fp.wrapping_add(28672), v153, splat64(v124 as u64), v133, v136, v110, v157);
						v170 = i73cef663d6045739(cx, fp.wrapping_add(28672), v153, v124, v133, v136, v110, v157, v159);
						v171 = v84.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v172);
						v175 = (((v84.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v175);
						v178 = (((v84.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = i3da52405010071fc(cx, fp.wrapping_add(28672), v153, v69, v178);
						v180 = (fp as u64).wrapping_add(22784);
						v181 = (fp as u64).wrapping_add(32256);
						i457f0031d8d30ec0(cx, fp.wrapping_add(28672), v153, v84, v173, v176, 5u32, v159, 2u32, v179, v180.wrapping_sub(v181));
						v184 = fla((fp as u64).wrapping_add(22784), 56);
						v185 = (l64(v184)[first(&v153) & 7] as u64);
						core::ptr::copy((v185 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v188 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v190 = cne_r(v169, splat(4294967295u32 as u32));
						v191 = and_r(v153, v190);
						v192 = bic_r(v153, v190);
						v193 = any(&v191);
						if v193 {
							'b17: {
								v196 = i980bf995a8ccbdd0(cx, fp.wrapping_add(28672), v191, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
								v197 = add_r(v168, splat(8u32 as u32));
								v200 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v191, v197), 1);
								v201 = idfc7e201efabaa0d(cx, fp.wrapping_add(28672), v191, v69, v133, v139, v196, v200, v169);
								v202 = mul_r(splat(4u32 as u32), v196);
								v205 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v191, v205), 1);
								v211 = add64(v201, sx64(v208));
								v213 = lt64s(v211, splat64((0i64 as i64) as u64));
								v214 = and_r(v191, v213);
								v215 = any(&v214);
								if v215 {
									v220 = (((v171 as u64)) as *const u32).read_unaligned();
									v221 = i3da52405010071fc(cx, fp.wrapping_add(28672), v214, v69, v220);
									{ let mut b = bits(&v214); if b != 0 { let a = [(v221.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v96 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v226 = orr_r(v152, v214);
									v229 = v226;
									break 'b17;
								} else {
									v229 = v152;
									break 'b17;
								}
							}
							v230 = bic_r(v191, v229);
							v231 = any(&v230);
							if v231 {
								v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v202, splat(2u32 as u32))));
								v237 = add64(splat64(v139 as u64), cat_w(v235, R([vdupq_n_u32(0); 1])));
								stg_u32_o((0u64.wrapping_add((v139 as u64))) as *mut u8, v235, 1, v230, (lo::<1, 2>(v201)));
								v240 = eq64(v201, splat64((0i64 as i64) as u64));
								v241 = eq64(v211, splat64((0i64 as i64) as u64));
								v242 = and_r(v240, splat(1));
								v245 = ceq_r(v242, and_r(v241, splat(1)));
								v246 = and_r(v230, v245);
								v247 = any(&v246);
								if v247 {
									v250 = (((v140 as u64)) as *const u32).read_unaligned();
									v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v110), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v254, 1, v246, splat(1879048190u32 as u32));
									break 'b16;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v218 = any(&v192);
					if v218 {
						'b26: {
							v260 = (((v140 as u64)) as *const u32).read_unaligned();
							v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v110), splat(2u32 as u32))));
							v267 = ldg_u32_o((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v192, v264), 1);
							v269 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v270 = v269;
							v271 = and_r(v192, v270);
							v272 = any(&v271);
							if v272 {
								v275 = i4d335cc41ee28926(cx, fp.wrapping_add(28672), v271, v124, v133, v136, v110, v157);
								v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
								v280 = v277;
								break 'b26;
							} else {
								v280 = v269;
								break 'b26;
							}
						}
						v281 = v280;
						v282 = and_r(v192, v281);
						v283 = any(&v282);
						if v283 {
							'b33: {
								v285 = i4d335cc41ee28926(cx, fp.wrapping_add(28672), v282, v124, v133, v136, v110, v157);
								v286 = and_r(v170, splat(2147483647u32 as u32));
								v287 = i980bf995a8ccbdd0(cx, fp.wrapping_add(28672), v282, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v286, v157, v159);
								v288 = cne_r(v287, splat(4294967295u32 as u32));
								v290 = add_r(splat(v159.wrapping_mul(8u32) as u32), v286);
								v292 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
								v298 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v282, v295), 1);
								v299 = cne_r(v298, splat(0u32 as u32));
								v302 = and_r(v299, splat(if ((v188 != 0u32)) { u32::MAX } else { 0 }));
								v303 = and_r(v282, v302);
								v304 = any(&v303);
								if v304 {
									'b34: {
										v307 = i980bf995a8ccbdd0(cx, fp.wrapping_add(28672), v303, v69, v124, v127, v130, v133, v180, v136, v139, v110, v168, v170, v157, v159);
										v308 = add_r(v168, splat(8u32 as u32));
										v311 = ldg_u32_o((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v303, v308), 1);
										v312 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v312 as u64) as *mut u8, 176);
										v314 = mul_r(splat(8u32 as u32), v285);
										v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(2u32 as u32))));
										v319 = add64(splat64(v133 as u64), cat_w(v317, R([vdupq_n_u32(0); 1])));
										v320 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v303, v317), 1);
										v321 = ia94d5337c984e8d0(cx, fp.wrapping_add(36352), v303, v312, v139, v307, v311, v320);
										v325 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v307), splat(2u32 as u32))));
										v328 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v303, v325), 1);
										v330 = cat_w(sub_r(splat(4294967295u32 as u32), v328), R([vdupq_n_u32(0); 1]));
										v331 = ceq_r(v321, splat(4294967295u32 as u32));
										v332 = v331;
										v333 = bic_r(v303, v332);
										v334 = any(&v333);
										if v334 {
											v343 = ld_u32((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v317), 1);
											v346 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v314, splat(1u32 as u32))));
											v349 = ldg_u32_o((0u64.wrapping_add((v133 as u64))) as *const u8, ix_on(v333, v346), 1);
											v351 = i4145d414ea34cd4f(cx, fp.wrapping_add(28672), v333, v69, v343, v321, sub_r(v349, splat(1u32 as u32)));
											v353 = bsl_r(v333, lt64s(v351, v330), v331);
											v356 = v353;
											break 'b34;
										} else {
											v356 = v331;
											break 'b34;
										}
									}
									v357 = bsl_r(v303, v356, splat(if false { u32::MAX } else { 0 }));
									v337 = v357;
									break 'b33;
								} else {
									v337 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v339 = orr_r(v288, v337);
							v340 = and_r(v282, v339);
							v341 = any(&v340);
							if v341 {
								v359 = (((v140 as u64)) as *const u32).read_unaligned();
								v363 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v359 as u32), v110), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v363, 1, v340, splat(1879048191u32 as u32));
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
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd49fffc166f3d3b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v11);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v18, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v18, v35, v19);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v18, v17, v19);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v47, v49);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v5, a1, v11);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `merge_ixplaces_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd530c1231a91e7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v60: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u32;
	'b3: {
		v1 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(54272);
		i1a24eaf414c40895(cx, fp.wrapping_add(34304), v1, a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(37376);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(34304), v1, v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v22);
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(34304), v1, a0, v25);
		v27 = (fp as u64).wrapping_add(34304);
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v32 = (fp as u64).wrapping_add(25600);
		v33 = (fp as u64).wrapping_add(48128);
		i6f16174e505e7481(cx, fp.wrapping_add(34304), v1, v26, v9, v31, v32.wrapping_sub(v33));
		core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v37 = (((v27 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v39 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v43 = (fp as u64).wrapping_add(32256);
			v44 = (fp as u64).wrapping_add(44032);
			i12390aa907de7a8b(cx, fp.wrapping_add(34304), v1, v9, v43.wrapping_sub(v44));
			v47 = (((v43 as u64)) as *const u32).read_unaligned();
			v48 = (fp as u64).wrapping_add(33024);
			i12390aa907de7a8b(cx, fp.wrapping_add(34304), v1, v9, v48.wrapping_sub(v44));
			v52 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v53 = v47.wrapping_add(v52);
			core::ptr::copy((v18 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v55 = (((v27 as u64)) as *const u64).read_unaligned();
			v57 = (((v55.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v58 = v53.wrapping_mul(v57);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd6f9b138d5b6b16(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v15: i64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v160: R<2>;
	let mut v224: R<1>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v26); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v28); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R([{ let r = 0usize; vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v31); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1)) }]);
		v34 = add64(a0, splat64(248u64 as u64));
		v35 = fla((fp as u64).wrapping_add(12544), 32);
		v36 = (l64(v34)[first(&v3) & 7] as u64);
		v38 = eq64(v34, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = any(&v39);
		if v40 {
			v42 = (fp as u64).wrapping_add(12544);
			v43 = (fp as u64).wrapping_add(27136);
			i03ee536b39f7a95c(cx, fp.wrapping_add(22016), v3, v34, v33, v30, v42.wrapping_sub(v43));
			break 'b3;
		} else {
			v47 = (fp as u64).wrapping_add(12544);
			v48 = (fp as u64).wrapping_add(27136);
			i0fa2e4e168cefdd3(cx, fp.wrapping_add(22016), v3, v36, v33, v30, v47.wrapping_sub(v48));
			break 'b3;
		}
	}
	v53 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = i53f501d01e0a5f23(cx, fp.wrapping_add(22016), v63, a0, v35, splat(0u32 as u32));
			v68 = i53f501d01e0a5f23(cx, fp.wrapping_add(22016), v63, a0, v35, sub_r(v53, splat(1u32 as u32)));
			v69 = ie281969f0bc44aec(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i53f501d01e0a5f23(cx, fp.wrapping_add(22016), v73, a0, v35, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = (!0u64);
		v85 = fla((fp as u64).wrapping_add(16384), 16);
		v86 = add64(v85, splat64(0u64 as u64));
		stj_u64(v63, splat64(v84 as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v88 = add64(v85, splat64(8u64 as u64));
		stj_u64(v63, splat64((9223372036854775807i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v90 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v91 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(8u64)) as *const u8, iota(0), 16);
		v92 = fla((fp as u64).wrapping_add(17408), 16);
		v93 = add64(v92, splat64(0u64 as u64));
		stj_u64(v63, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v95 = add64(v92, splat64(8u64 as u64));
		stj_u64(v63, splat64(v70 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v97 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v98 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(8u64)) as *const u8, iota(0), 16);
		(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), v90, v91, v97, v98);
		'l9: loop {
			'b14: {
				v110 = any(&v100);
				if v110 {
					v167 = clt_r(v101, v59);
					v168 = and_r(v100, v167);
					v169 = any(&v168);
					if v169 {
						v172 = i53f501d01e0a5f23(cx, fp.wrapping_add(22016), v168, a0, v35, v101);
						v174 = lt64s(v172, v102);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v102, v172), v102);
						v179 = lt64s(v103, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v103, v172), v103);
						v183 = ceq_r(v101, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v104));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v105, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v105);
						v191 = bsl_w(v168, v172, v104);
						v192 = (fp as u64).wrapping_add(19200);
						v193 = (fp as u64).wrapping_add(26624);
						i15d70e1201d92f2f(cx, fp.wrapping_add(22016), v168, v172, v66, v101, v69, v192.wrapping_sub(v193));
						v196 = fla((fp as u64).wrapping_add(19200), 16);
						v197 = fla((fp as u64).wrapping_add(20224), 16);
						v198 = (fp as u64).wrapping_add(20224);
						v199 = (fp as u64).wrapping_add(23552);
						ic77ba1b40c21dbd3(cx, fp.wrapping_add(22016), v168, v85, v196, v198.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v168, 16);
						v204 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v206 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v207 = bsl_w(v168, v204, v106);
						v208 = bsl_w(v168, v206, v107);
						v209 = fla((fp as u64).wrapping_add(20736), 16);
						v210 = (fp as u64).wrapping_add(20736);
						i541d447ad8f98b9b(cx, fp.wrapping_add(22016), v168, v92, v196, v210.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v168, 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v217 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v218 = bsl_w(v168, v215, v108);
						v219 = bsl_w(v168, v217, v109);
						v220 = bic_r(v168, v62);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v101, splat(1u32 as u32));
							(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v220, v224, v177, v182, v191, v190, v207, v208, v218, v219);
							continue 'l9;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v177, v182, v207, v208, v218, v219, v190);
							break 'b14;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
						break 'b14;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
					break 'b14;
				}
			}
			v119 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v34), &v63, 104);
			v121 = fla((fp as u64).wrapping_add(22060), 104);
			v122 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v125 = fla((fp as u64).wrapping_add(22108), 104);
			v126 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v130 = add_r(v122, mul_r(add_r(mul_r(v124, v126), v27), splat(64u32 as u32)));
			v131 = lda_u64(v34, v63);
			sta_u64_o(add64(v131, cat_w(v130, R([vdupq_n_u32(0); 1]))), v63, v112);
			v135 = lda_u64(v34, v63);
			sta_u64_o(add64(v135, cat_w(add_r(v130, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v113);
			v140 = lda_u64(v34, v63);
			sta_u64_o(add64(v140, cat_w(add_r(v130, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v114);
			v145 = lda_u64(v34, v63);
			sta_u64_o(add64(v145, cat_w(add_r(v130, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v115);
			v150 = lda_u64(v34, v63);
			sta_u64_o(add64(v150, cat_w(add_r(v130, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v116);
			v155 = lda_u64(v34, v63);
			sta_u64_o(add64(v155, cat_w(add_r(v130, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v117);
			v160 = lda_u64(v34, v63);
			sta_u32_o(add64(v160, cat_w(add_r(v130, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd8d9c3c27b588e8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iaf6f7340aa863392(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe1c5121231d1c8c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe226fcfcf4d0489(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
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
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ie250cbed1a946b99(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i4779da3d6f952a06(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i23bc78215341d52d(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i8e5a24ed11d3b0f9(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe49e441a01edb89(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe5349c0fe791335(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v125: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(38912);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(22016), v10, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v10) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(22016), v10, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(22016), v10, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v10, v98);
			v100 = bic_r(v10, v99);
			v101 = any(&v100);
			if v101 {
				'b14: {
					v104 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v105 = i3da52405010071fc(cx, fp.wrapping_add(22016), v100, v53, v104);
					v107 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v108 = i3da52405010071fc(cx, fp.wrapping_add(22016), v100, v53, v107);
					v110 = (((v105.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
					v112 = 336u32.wrapping_add(4480u32.wrapping_mul(v110));
					if v101 {
						if ((0u32 < v110)) {
							(v115, v116) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v122 = (((v108.wrapping_add(((336u32.wrapping_add(4480u32.wrapping_mul(v115)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v122 != 0u32)) {
										(((v108.wrapping_add(((v112.wrapping_add(4u32.wrapping_mul(v116)) as u64))) as u64)) as *mut u32).write_unaligned(v115);
										v143 = v116.wrapping_add(1u32);
										v146 = v143;
										break 'b18;
									} else {
										v146 = v116;
										break 'b18;
									}
								}
								if v101 {
									v148 = v115.wrapping_add(1u32);
									if v101 {
										if ((v148 < v110)) {
											(v115, v116) = (v148, v146);
											continue 'l15;
										} else {
											v125 = v146;
											break 'b14;
										}
									} else {
										v125 = v146;
										break 'b14;
									}
								} else {
									v125 = v146;
									break 'b14;
								}
							}
						} else {
							v125 = 0u32;
							break 'b14;
						}
					} else {
						v125 = 0u32;
						break 'b14;
					}
				}
				(((v108.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v125);
				(((v108.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v108.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v110);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe68253ce2cd27c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: i64;
	let mut v36: i64;
	let mut v38: u32;
	let mut v39: bool;
	let mut v42: u32;
	let mut v45: u64;
	let mut v46: u8;
	let mut v51: u8;
	let mut v52: u32;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v105: i64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v69: u8;
	let mut v71: bool;
	let mut v75: R<1>;
	let mut v113: bool;
	let mut v59: bool;
	let mut v79: u32;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v159: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v97: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v232: u64;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v165: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v154: u32;
	let mut v185: R<1>;
	let mut v193: R<1>;
	let mut v194: u32;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v197: bool;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v224: u32;
	let mut v205: R<2>;
	let mut v233: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: u32;
	'b13: {
		'b5: {
			v4 = k;
			v16 = R([vdupq_n_u32(0); 1]);
			v21 = false;
			v28 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v30 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v32 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v34 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
			v36 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
			v38 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v39 = (v28 != 0u32);
			if v39 {
				v42 = v32.wrapping_add(1704u32);
				v45 = v30.wrapping_add(((v42.wrapping_add(1536u32) as u64)));
				v46 = (((v45 as u64)) as *const u8).read_unaligned();
				if ((((v46 as u32)) != 255u32)) {
					'b11: {
						v51 = (((v45 as u64)) as *const u8).read_unaligned();
						v52 = (v51 as u32);
						if ((0u32 < v52)) {
							(v61, v62, v63, v64) = (v4, 0u32, splat(if v21 { u32::MAX } else { 0 }), v16);
							'l10: loop {
								'b20: {
									v69 = (((base_on(&v61, (v30.wrapping_add(((v42.wrapping_add(1544u32).wrapping_add(v62) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v71 = (((v69 as u32)) == 1u32);
									if v71 {
										v79 = v42.wrapping_add(1560u32);
										v84 = (((base_on(&v61, (v30.wrapping_add(((v79.wrapping_add(8u32.wrapping_mul(v62)) as u64))) as u64)) as u64)) as *const i64).read_unaligned();
										v86 = bsl_r(v61, eq64(splat64(v84 as u64), a2), splat(if v71 { u32::MAX } else { 0 }));
										v89 = v86;
										break 'b20;
									} else {
										v89 = splat(if v71 { u32::MAX } else { 0 });
										break 'b20;
									}
								}
								v90 = v89;
								v91 = and_r(v61, v90);
								v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v63);
								v93 = orr_r(v64, v91);
								v94 = bic_r(v61, v93);
								v95 = any(&v94);
								if v95 {
									v97 = v62.wrapping_add(1u32);
									if v95 {
										if ((v97 < v52)) {
											(v61, v62, v63, v64) = (v94, v97, v92, v93);
											continue 'l10;
										} else {
											(v73, v74) = (v93, v92);
											break 'b11;
										}
									} else {
										(v73, v74) = (v93, v92);
										break 'b11;
									}
								} else {
									(v73, v74) = (v93, v92);
									break 'b11;
								}
							}
						} else {
							(v73, v74) = (v16, splat(if v21 { u32::MAX } else { 0 }));
							break 'b11;
						}
					}
					v75 = bic_r(v4, v73);
					(v56, v57, v58) = (v75, v73, v74);
					break 'b13;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v39 {
			v105 = ((-1i64 as i32) as i64);
			v106 = i650a7be8f3bef751(cx, fp.wrapping_add(11264), v4, a0, v34, v36, v105, v105);
			(v109, v110, v111, v112) = (v4, 0u32, splat(if v21 { u32::MAX } else { 0 }), v16);
			'l12: loop {
				'b23: {
					v113 = any(&v109);
					if v113 {
						v120 = clt_r(splat(v110 as u32), v106);
						v121 = and_r(v109, v120);
						v122 = any(&v121);
						if v122 {
							'b36: {
								v126 = ic228c5f489dbeb74(cx, fp.wrapping_add(11264), v121, a0, v34, v36, v105, v105, ((v110 as i64)));
								v127 = cne_r(v126, splat(4294967295u32 as u32));
								v128 = v127;
								v129 = and_r(v121, v128);
								v130 = any(&v129);
								if v130 {
									v133 = cat_w(v126, R([vdupq_n_u32(0); 1]));
									v134 = fla((fp as u64).wrapping_add(10240), 4);
									v232 = (fp as u64).wrapping_add(10240);
									v135 = i39f6f533fa665a96(cx, fp.wrapping_add(11264), v129, splat64(a0 as u64), splat64(v34 as u64), v133, v232);
									v137 = bsl_r(v129, ceq_r(v135, splat(1u32 as u32)), v127);
									v140 = v137;
									break 'b36;
								} else {
									v140 = v127;
									break 'b36;
								}
							}
							v141 = v140;
							v142 = and_r(v121, v141);
							v143 = fla((fp as u64).wrapping_add(10240), 4);
							v144 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v147 = and_r(v140, eq64(v144, a2));
							v148 = and_r(v121, v147);
							v149 = bsl_r(v148, splat(if true { u32::MAX } else { 0 }), v111);
							v150 = orr_r(v112, v148);
							v151 = bic_r(v121, v150);
							v152 = any(&v151);
							if v152 {
								v154 = v110.wrapping_add(1u32);
								(v109, v110, v111, v112) = (v151, v154, v149, v150);
								continue 'l12;
							} else {
								(v115, v116) = (v150, v149);
								break 'b23;
							}
						} else {
							(v115, v116) = (v112, v111);
							break 'b23;
						}
					} else {
						(v115, v116) = (v112, v111);
						break 'b23;
					}
				}
				v117 = bic_r(v4, v115);
				(v56, v57, v58) = (v117, v115, v116);
				break 'b13;
			}
		} else {
			(v56, v57, v58) = (v4, v16, splat(if v21 { u32::MAX } else { 0 }));
			break 'b13;
		}
	}
	'b26: {
		v59 = any(&v56);
		if v59 {
			'b33: {
				if v59 {
					if ((0u32 < v38)) {
						(v161, v162, v163, v164) = (v56, 0u32, v57, v58);
						'l37: loop {
							'b45: {
								v165 = (v162 as u64);
								v169 = eq64(and_r(shr64(a3, (v165 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v170 = and_r(v161, v169);
								v171 = bic_r(v161, v170);
								v172 = bic_r(v171, v163);
								v173 = any(&v172);
								if v173 {
									v185 = ife0ffc4f40369569(cx, fp.wrapping_add(11264), v172, a0, a1, v162);
									(v193, v194, v195, v196) = (v172, 0u32, v164, v163);
									'l44: loop {
										v197 = any(&v193);
										if v197 {
											v200 = clt_r(splat(v194 as u32), v185);
											v201 = and_r(v193, v200);
											v202 = any(&v201);
											if v202 {
												v205 = fla((fp as u64).wrapping_add(10240), 4);
												v233 = (fp as u64).wrapping_add(10240);
												v206 = i04c69aa2b5badc1c(cx, fp.wrapping_add(11264), v201, splat64(a0 as u64), splat64(a1 as u64), splat(v162 as u32), v194, v233);
												v207 = ceq_r(v206, splat(1u32 as u32));
												v208 = v207;
												v209 = and_r(v201, v208);
												v210 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
												v213 = and_r(v207, eq64(v210, a2));
												v214 = and_r(v201, v213);
												v215 = bsl_r(v214, splat(if true { u32::MAX } else { 0 }), v195);
												v216 = orr_r(v196, v214);
												v217 = bic_r(v201, v216);
												v218 = any(&v217);
												if v218 {
													v221 = v194.wrapping_add(1u32);
													(v193, v194, v195, v196) = (v217, v221, v215, v216);
													continue 'l44;
												} else {
													(v188, v189) = (v216, v215);
													break 'b45;
												}
											} else {
												(v188, v189) = (v196, v195);
												break 'b45;
											}
										} else {
											(v188, v189) = (v196, v195);
											break 'b45;
										}
									}
								} else {
									(v188, v189) = (v163, v164);
									break 'b45;
								}
							}
							v190 = bic_r(v161, v188);
							v191 = any(&v190);
							if v191 {
								v224 = v162.wrapping_add(1u32);
								if v191 {
									if ((v224 < v38)) {
										(v161, v162, v163, v164) = (v190, v224, v188, v189);
										continue 'l37;
									} else {
										(v175, v176) = (v188, v189);
										break 'b33;
									}
								} else {
									(v175, v176) = (v188, v189);
									break 'b33;
								}
							} else {
								(v175, v176) = (v188, v189);
								break 'b33;
							}
						}
					} else {
						(v175, v176) = (v57, v58);
						break 'b33;
					}
				} else {
					(v175, v176) = (v57, v58);
					break 'b33;
				}
			}
			v177 = bic_r(v56, v175);
			v178 = bsl_r(v177, splat(if false { u32::MAX } else { 0 }), v176);
			v159 = v178;
			break 'b26;
		} else {
			v159 = v58;
			break 'b26;
		}
	}
	return v159;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe78dd4dfd13c9a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i0a5683c6abff36bc(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i7e42c064712dd78e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe82f90df80a5566(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<2>;
	v1 = k;
	v4 = lo::<1, 2>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<1, 2>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 2 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) } }]), _v), 4 => bsl_r(R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_k.0[0]) } else { vshuf_up4_u32(_k.0[r - 1], _k.0[r]) } }]), R([{ let r = 0usize; if r == 0 { vshuf_up4_first_u32(_v.0[0]) } else { vshuf_up4_u32(_v.0[r - 1], _v.0[r]) } }]), _v), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 1])));
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibecbfd3c9f4e2f5d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ifcd938e2b3e518a1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

