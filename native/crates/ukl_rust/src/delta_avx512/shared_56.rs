//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc955dec4dbb5dec(cx: Cx) {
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
	i28dead4f466e29b2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc9fa65a4eeb029e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v48: R<1>;
	let mut v62: bool;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v98: R<2>;
	let mut v101: u64;
	let mut v102: R<2>;
	let mut v105: u64;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v84: R<2>;
	let mut v88: i64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v95: u32;
	let mut v118: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla((fp as u64).wrapping_add(6400), 384);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((fp as u64).wrapping_add(38656), 384);
	v22 = fla((fp as u64).wrapping_add(50944), 384);
	i7cf265f09f9c6356(cx, fp.wrapping_add(75776), v4, a0, a1);
	v24 = fla((fp as u64).wrapping_add(94208), 384);
	cpyb((fp as u64).wrapping_add(50944), (fp as u64).wrapping_add(94208), &v4, 384);
	cpyb((fp as u64).wrapping_add(38656), (fp as u64).wrapping_add(50944), &v4, 384);
	v27 = fla((fp as u64).wrapping_add(38960), 384);
	stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(38936), 384);
	stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(38920), 384);
	stj_u64(v4, splat64(v20 as u64), |j| (((fp as u64).wrapping_add(38920)).wrapping_add(j as u64 * 384)) as *mut u8);
	v33 = fla((fp as u64).wrapping_add(63488), 384);
	cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(38656), &v4, 384);
	v35 = fla((fp as u64).wrapping_add(18688), 384);
	cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(63488), &v4, 384);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18688), &v4, 384);
	v38 = ie3d6360d3941fab9(cx, fp.wrapping_add(32256), v4, v18);
	(v40, v41, v42, v43) = (v4, v38, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v44 = any(&v40);
			if v44 {
				v52 = cne_r(v41, splat(4294967295u32 as u32));
				v53 = and_r(v40, v52);
				v54 = any(&v53);
				if v54 {
					(v59, v60, v61) = (v53, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v62 = any(&v59);
							if v62 {
								'b13: {
									v73 = (v60 < 4u32);
									if v73 {
										v76 = bsl_r(v59, v61, splat(if v73 { u32::MAX } else { 0 }));
										v79 = v76;
										break 'b13;
									} else {
										v79 = splat(if v73 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v80 = v79;
								v81 = and_r(v59, v80);
								v82 = any(&v81);
								if v82 {
									v84 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(32256), v81, a0, a1, v41, splat(v60 as u32));
									v88 = (((a2.wrapping_add((((v60 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v90 = bsl_r(v81, eq64(v84, splat64(v88 as u64)), v61);
									v91 = bic_r(v81, v42);
									v92 = any(&v91);
									if v92 {
										v95 = v60.wrapping_add(1u32);
										(v59, v60, v61) = (v91, v95, v90);
										continue 'l7;
									} else {
										v64 = v90;
										break 'b12;
									}
								} else {
									v64 = v61;
									break 'b12;
								}
							} else {
								v64 = v61;
								break 'b12;
							}
						}
						'b18: {
							v65 = bic_r(v53, v42);
							v67 = ceq_r(v64, R([vdupq_n_u32(0); 1]));
							v68 = and_r(v65, v67);
							v69 = bic_r(v65, v68);
							v70 = bic_r(v69, v42);
							v71 = any(&v70);
							if v71 {
								v98 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(32256), v70, a0, a1, v41, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v98)))[last(&v70)] as u32));
								v101 = a3.wrapping_add(4u64);
								v102 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(32256), v70, a0, a1, v41, splat(5u32 as u32));
								(((v101 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v102)))[last(&v70)] as u32));
								v105 = a3.wrapping_add(8u64);
								v106 = i1fd8fb6bd1accf76(cx, fp.wrapping_add(32256), v70, a0, a1, v41, splat(6u32 as u32));
								(((v105 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v106)))[last(&v70)] as u32));
								v109 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v43);
								v110 = orr_r(v42, v70);
								(v113, v114) = (v110, v109);
								break 'b18;
							} else {
								(v113, v114) = (v42, v43);
								break 'b18;
							}
						}
						v115 = bic_r(v53, v113);
						v116 = any(&v115);
						if v116 {
							v118 = ie3d6360d3941fab9(cx, fp.wrapping_add(32256), v115, v18);
							(v40, v41, v42, v43) = (v115, v118, v113, v114);
							continue 'l1;
						} else {
							(v46, v47) = (v113, v114);
							break 'b6;
						}
					}
				} else {
					(v46, v47) = (v42, v43);
					break 'b6;
				}
			} else {
				(v46, v47) = (v42, v43);
				break 'b6;
			}
		}
		v48 = bic_r(v4, v46);
		return bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
	}
}

/// `wv_ours`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcb6b5e7120ac42c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v47: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v1 = k;
		v14 = a2.wrapping_add(324u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v15 as u32), a3), splat(0u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v19), 1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = (((v14 as u64)) as *const u32).read_unaligned();
				v33 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v29 as u32), a3), splat(0u32 as u32))));
				v36 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v26, v33), 1);
				v37 = i5bac8f01e32aaaa0(cx, fp.wrapping_add(2560), v26, a0, v36, a4);
				v38 = (a5 == 6u32);
				if v38 {
					v47 = splat(if v38 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v44 = i3ccee57f7958354a(cx, fp.wrapping_add(2560), v26, splat64(a0 as u64), v37);
					v45 = cne_r(v44, splat(a5 as u32));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v26, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v14 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = ife65447fe3b46127(cx, fp.wrapping_add(2560), v49, splat64(a0 as u64), a1, v59, a6);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 1])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v26, v66);
			v68 = orr_r(v25, v67);
			v69 = bic_r(v26, v68);
			v70 = bsl_r(v69, v37, splat(4294967295u32 as u32));
			v41 = v70;
			break 'b5;
		} else {
			v41 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v41;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcbd3c16d4f7898b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32_o(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32_o(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32_o(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R([{ let r = 0usize; vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]));
				v72 = lda_u32_o(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32_o(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = if3472ad078f518d5(cx, fp.wrapping_add(0), v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd26800012ba08a8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: i64;
	let mut v42: i32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v96: bool;
	let mut v99: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(((v22.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((v20.wrapping_add(((v22.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
		v31 = v26.wrapping_add(v30);
		v35 = (((v20.wrapping_add(((v22.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = v22.wrapping_add(80u32);
		v39 = (((v36 & ((!7u32)))) as i64);
		v42 = (((v20.wrapping_add(((v36 as u64))) as u64)) as *const i32).read_unaligned();
		v46 = (v39.wrapping_add((((v42 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = (a2.wrapping_shr(32u64 as u32) as u32);
		v49 = (v35 as u64);
		v50 = v49.wrapping_add(1u64);
		v53 = (((((a2 as u32)) & v35)) as u64);
		if ((0u64 < v50)) {
			(v56, v57, v58, v59) = (v53, v8, 0u64, v19);
			'l3: loop {
				'b7: {
					v62 = v46.wrapping_add(8u32.wrapping_mul(((v56 as u32))));
					v65 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 == 0u32)) {
						v75 = orr_r(v57, v3);
						(v84, v85) = (v75, 4294967295u32);
						break 'b7;
					} else {
						v77 = v65.wrapping_sub(1u32);
						v81 = (((v20.wrapping_add(((v62.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v81 == v48)) {
							if ((v77 >= v26)) {
								if ((v77 < v31)) {
									v96 = ie5e000212647d5d4(cx, fp.wrapping_add(4608), v3, a0, v77.wrapping_sub(v26), a1);
									if v96 {
										v99 = orr_r(v57, v3);
										(v84, v85) = (v99, v77);
										break 'b7;
									} else {
										(v84, v85) = (v57, v59);
										break 'b7;
									}
								} else {
									(v84, v85) = (v57, v59);
									break 'b7;
								}
							} else {
								(v84, v85) = (v57, v59);
								break 'b7;
							}
						} else {
							(v84, v85) = (v57, v59);
							break 'b7;
						}
					}
				}
				v86 = bic_r(v3, v84);
				v87 = any(&v86);
				if v87 {
					v102 = v58.wrapping_add(1u64);
					v104 = (v56.wrapping_add(1u64) & v49);
					if v87 {
						if ((v102 < v50)) {
							(v56, v57, v58, v59) = (v104, v84, v102, v85);
							continue 'l3;
						} else {
							(v68, v69) = (v84, v85);
							break 'b4;
						}
					} else {
						(v68, v69) = (v84, v85);
						break 'b4;
					}
				} else {
					(v68, v69) = (v84, v85);
					break 'b4;
				}
			}
		} else {
			(v68, v69) = (v8, v19);
			break 'b4;
		}
	}
	v70 = bic_r(v3, v68);
	return (if any(&v70) { 4294967295u32 } else { v69 });
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda1d8c0a6b64158(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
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
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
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
				v40 = lda_u8_o(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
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
					(v56, v57, v58) = (splat(v8 as u32), splat(v8 as u32), splat(v8 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = ib1a7d0665e6ccfdc(cx, fp.wrapping_add(3584), v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v8);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = id1839f4fc104860a(cx, fp.wrapping_add(3584), v110, v113, v106, v107);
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
						v130 = lda_u32(v32, v129);
						v132 = and_r(v127, clt_r(v108, v130));
						v133 = v132;
						v134 = and_r(v121, v133);
						v135 = lda_u32(v32, v134);
						v138 = and_r(v132, cgt_r(sub_r(v135, v108), splat(1u32 as u32)));
						v139 = v138;
						v140 = and_r(v121, v139);
						v141 = lda_u64(a0, v140);
						v144 = lda_u8_o(add64(v141, cat_w(v108, R([vdupq_n_u32(0); 1]))), v140);
						v147 = and_r(v138, ceq_r(v144, splat((92i64 as i32) as u32)));
						v148 = v147;
						v149 = and_r(v121, v148);
						v150 = lda_u64(a0, v149);
						v154 = lda_u8_o(add64(v150, cat_w(add_r(v108, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v149);
						v158 = and_r(v147, ceq_r(v154, splat((117i64 as i32) as u32)));
						v159 = and_r(v121, v158);
						v160 = any(&v159);
						if v160 {
							'b27: {
								v163 = lda_u64(a0, v159);
								v164 = add_r(v108, splat(2u32 as u32));
								v165 = lda_u32(v32, v159);
								v166 = ib1a7d0665e6ccfdc(cx, fp.wrapping_add(3584), v159, v163, v164, v165, 4u32);
								v168 = ceq_r(v166, splat(4294967295u32 as u32));
								v169 = bic_r(v159, v168);
								v170 = any(&v169);
								if v170 {
									v178 = lda_u64(a0, v169);
									v179 = id1839f4fc104860a(cx, fp.wrapping_add(3584), v169, v178, v164, v166);
									v180 = bsl_r(v169, v179, splat(4294967295u32 as u32));
									v183 = v180;
									break 'b27;
								} else {
									v183 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v184 = cge_r(v183, splat(56320u32 as u32));
							v187 = and_r(v184, clt_r(v183, splat(57344u32 as u32)));
							v188 = and_r(v159, v187);
							v189 = any(&v188);
							if v189 {
								sta_u32(a1, v188, v166);
								v194 = add_r(splat(65536u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))) }]));
								v197 = bsl_r(v188, add_r(v194, sub_r(v183, splat(56320u32 as u32))), v119);
								v198 = orr_r(v120, v188);
								(v173, v174) = (v198, v197);
								break 'b26;
							} else {
								(v173, v174) = (v120, v119);
								break 'b26;
							}
						} else {
							(v173, v174) = (v120, v119);
							break 'b26;
						}
					}
					v175 = bic_r(v121, v173);
					v176 = any(&v175);
					if v176 {
						v201 = clt_r(v114, splat(55296u32 as u32));
						v202 = cge_r(v114, splat(57344u32 as u32));
						v206 = orr_r(v201, and_r(v202, cle_r(v114, splat(1114111u32 as u32))));
						v207 = bic_r(v175, v206);
						v209 = bsl_r(v175, bsl_r(v207, splat(4294967295u32 as u32), v114), v174);
						v51 = v209;
						break 'b5;
					} else {
						v51 = v174;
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
			v49 = i5007399da533cbbf(cx, fp.wrapping_add(0), v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd7b27288710bd8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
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
		v11 = 0u32;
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
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i1c86176e51c8829d(cx, fp.wrapping_add(1536), v22, a0);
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
			v52 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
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

/// `po_key_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibde336be5ab60440(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words1(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words1(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdf787f1c8a321eb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i02fd7ca20066cd41(cx, fp.wrapping_add(3072), v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfb8409c217f5c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i4445c39fcefbe17c(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `ch_analyse`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe05d52ea4412a68(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v82: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: u64;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v280: R<2>;
	let mut v284: R<2>;
	let mut v164: bool;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v266: R<2>;
	let mut v267: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v176: bool;
	let mut v166: R<1>;
	let mut v293: bool;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v295: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v220: R<1>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v260: R<1>;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v383: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v324: R<1>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: R<1>;
	let mut v327: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v216: u32;
	let mut v334: bool;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v397: R<1>;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v404: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v336: R<1>;
	let mut v374: R<1>;
	let mut v412: bool;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<2>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v359: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v426: R<1>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<2>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v445: R<2>;
	let mut v446: R<1>;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v578: R<1>;
	let mut v579: u32;
	let mut v580: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v371: u32;
	let mut v460: bool;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v581: bool;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v564: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v567: R<2>;
	let mut v568: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v583: R<1>;
	let mut v1278: u32;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: u64;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v486: R<1>;
	let mut v487: u32;
	let mut v488: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v611: R<2>;
	let mut v615: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: u64;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v489: bool;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v619: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v702: R<2>;
	let mut v706: R<2>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v491: R<1>;
	let mut v561: u32;
	let mut v624: bool;
	let mut v710: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<2>;
	let mut v1177: R<2>;
	let mut v1178: R<2>;
	let mut v1179: u64;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1183: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v626: R<1>;
	let mut v715: bool;
	let mut v1187: R<2>;
	let mut v1191: R<2>;
	let mut v507: R<1>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v644: R<1>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v717: R<2>;
	let mut v1196: R<1>;
	let mut v1197: R<1>;
	let mut v1198: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v652: R<1>;
	let mut v653: R<2>;
	let mut v655: R<1>;
	let mut v658: R<1>;
	let mut v681: u32;
	let mut v727: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v718: R<1>;
	let mut v719: bool;
	let mut v1200: R<1>;
	let mut v1230: R<1>;
	let mut v1231: R<1>;
	let mut v1232: R<1>;
	let mut v1203: R<1>;
	let mut v523: u32;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: bool;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<2>;
	let mut v742: R<2>;
	let mut v794: R<1>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v1233: bool;
	let mut v1226: R<2>;
	let mut v551: R<1>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v558: R<1>;
	let mut v663: R<1>;
	let mut v668: R<2>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v673: R<1>;
	let mut v749: bool;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v797: bool;
	let mut v1236: R<1>;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v789: R<1>;
	let mut v800: R<2>;
	let mut v802: R<2>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v1241: R<1>;
	let mut v1242: R<2>;
	let mut v1243: R<1>;
	let mut v1244: R<1>;
	let mut v1245: R<1>;
	let mut v1246: bool;
	let mut v678: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: bool;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v817: R<1>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: u64;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v1249: R<1>;
	let mut v1250: R<2>;
	let mut v1252: R<1>;
	let mut v1255: R<1>;
	let mut v765: R<1>;
	let mut v770: R<2>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v775: R<1>;
	let mut v832: R<2>;
	let mut v836: R<2>;
	let mut v990: R<1>;
	let mut v991: u32;
	let mut v992: R<1>;
	let mut v1256: R<1>;
	let mut v1257: R<1>;
	let mut v1258: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<2>;
	let mut v782: R<2>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v840: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v993: bool;
	let mut v1260: R<1>;
	let mut v1261: R<2>;
	let mut v1262: R<1>;
	let mut v1264: R<1>;
	let mut v1267: R<1>;
	let mut v786: u32;
	let mut v845: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: bool;
	let mut v995: R<1>;
	let mut v1268: R<1>;
	let mut v1269: R<1>;
	let mut v1271: R<1>;
	let mut v1272: R<1>;
	let mut v1273: bool;
	let mut v856: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: bool;
	let mut v847: R<1>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: u64;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v999: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1275: R<1>;
	let mut v864: R<1>;
	let mut v865: R<2>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: bool;
	let mut v848: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v1022: R<2>;
	let mut v1026: R<2>;
	let mut v1098: R<1>;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v877: R<1>;
	let mut v880: R<1>;
	let mut v890: R<2>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v897: R<2>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: u64;
	let mut v1109: R<1>;
	let mut v1110: R<1>;
	let mut v1111: bool;
	let mut v881: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v898: bool;
	let mut v1035: bool;
	let mut v1115: R<2>;
	let mut v1119: R<2>;
	let mut v887: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v1046: R<1>;
	let mut v1049: R<1>;
	let mut v1050: R<1>;
	let mut v1051: bool;
	let mut v1037: R<1>;
	let mut v1123: R<1>;
	let mut v1125: R<1>;
	let mut v1126: R<1>;
	let mut v1127: R<1>;
	let mut v906: R<2>;
	let mut v907: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v1054: R<1>;
	let mut v1055: R<2>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v1038: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1043: R<1>;
	let mut v1044: bool;
	let mut v1128: bool;
	let mut v916: R<2>;
	let mut v917: R<2>;
	let mut v918: u64;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<2>;
	let mut v1062: R<2>;
	let mut v1063: R<1>;
	let mut v1064: R<2>;
	let mut v1069: R<1>;
	let mut v1072: R<1>;
	let mut v1095: u32;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v1133: bool;
	let mut v930: R<2>;
	let mut v934: R<2>;
	let mut v926: R<1>;
	let mut v927: bool;
	let mut v1073: R<1>;
	let mut v1074: R<1>;
	let mut v1075: bool;
	let mut v1136: R<1>;
	let mut v1137: R<2>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v938: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<2>;
	let mut v985: u32;
	let mut v1077: R<1>;
	let mut v1082: R<2>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1087: R<1>;
	let mut v1144: R<2>;
	let mut v1145: R<1>;
	let mut v1146: R<2>;
	let mut v1151: R<1>;
	let mut v1154: R<1>;
	let mut v943: bool;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: bool;
	let mut v1155: R<1>;
	let mut v1156: R<1>;
	let mut v1157: bool;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: bool;
	let mut v1092: R<1>;
	let mut v1159: R<1>;
	let mut v1160: R<2>;
	let mut v1161: R<1>;
	let mut v1163: R<1>;
	let mut v1166: R<1>;
	let mut v951: R<1>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v956: R<1>;
	let mut v957: R<2>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: bool;
	let mut v967: R<2>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v1174: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v978: R<2>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v982: R<1>;
	'b5: {
		v5 = k;
		v38 = add64(a0, splat64(180u64 as u64));
		v39 = lda_u32(v38, v5);
		v41 = ceq_r(v39, splat(4294967295u32 as u32));
		v42 = and_r(v5, v41);
		v43 = bic_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			v47 = cgt_r(a3, splat(32u32 as u32));
			v48 = and_r(v43, v47);
			v49 = bsl_r(v48, splat(1u32 as u32), splat(0u32 as u32));
			v50 = orr_r(v42, v48);
			v51 = bic_r(v43, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = fla((fp as u64).wrapping_add(8960), 384);
					v58 = fla((fp as u64).wrapping_add(21248), 384);
					v59 = (l64(a0)[first(&v51) & 15] as u64);
					v61 = eq64(a0, splat64(v59 as u64));
					v62 = bic_r(v51, v61);
					v63 = any(&v62);
					if v63 {
						icc295e07eb173dca(cx, fp.wrapping_add(137216), v51, a0, a4, a5);
						v67 = fla((fp as u64).wrapping_add(157184), 384);
						cpyb((fp as u64).wrapping_add(21248), (fp as u64).wrapping_add(157184), &v51, 384);
						break 'b8;
					} else {
						i72769f3e2475f182(cx, fp.wrapping_add(137216), v51, v59, a4, a5);
						v71 = fla((fp as u64).wrapping_add(157184), 384);
						cpyb((fp as u64).wrapping_add(21248), (fp as u64).wrapping_add(157184), &v51, 384);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(21248), &v51, 384);
				v75 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v51, v57);
				(v77, v78, v79) = (v51, v75, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v80 = any(&v77);
						if v80 {
							v92 = cne_r(v78, splat(4294967295u32 as u32));
							v93 = and_r(v77, v92);
							v94 = any(&v93);
							if v94 {
								v98 = bsl_r(v93, add_r(v79, splat(1u32 as u32)), v79);
								v99 = bic_r(v93, v50);
								v100 = any(&v99);
								if v100 {
									v103 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v99, v57);
									(v77, v78, v79) = (v99, v103, v98);
									continue 'l9;
								} else {
									v82 = v98;
									break 'b14;
								}
							} else {
								v82 = v79;
								break 'b14;
							}
						} else {
							v82 = v79;
							break 'b14;
						}
					}
					v84 = cgt_r(v82, splat(64u32 as u32));
					v85 = and_r(v51, v84);
					v86 = bsl_r(v85, splat(1u32 as u32), v49);
					v87 = orr_r(v50, v85);
					v88 = bic_r(v51, v87);
					v89 = any(&v88);
					if v89 {
						v106 = i240c5b381f1ed0d3(cx, fp.wrapping_add(137216), v88, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v109, v110, v111, v112, v113) = (v88, v106, v86, v87, splat(0u32 as u32));
						'l19: loop {
							'b24: {
								v114 = any(&v109);
								if v114 {
									v122 = cne_r(v110, splat(4294967295u32 as u32));
									v123 = and_r(v109, v122);
									v124 = any(&v123);
									if v124 {
										'b31: {
											v127 = lda_u32(v38, v123);
											v128 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v123, a0, v127, v110, splat(2u32 as u32));
											v129 = lda_u32(v38, v123);
											v130 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v123, a0, v129, v110, splat(3u32 as u32));
											v131 = lt64s(v128, splat64((0i64 as i64) as u64));
											v133 = orr_r(v131, ge64s(v128, splat64((64i64 as i64) as u64)));
											v136 = orr_r(v133, ge64s(v130, splat64((64i64 as i64) as u64)));
											v137 = and_r(v123, v136);
											v138 = bsl_r(v137, splat(1u32 as u32), v111);
											v139 = orr_r(v112, v137);
											v140 = bic_r(v123, v139);
											v141 = any(&v140);
											if v141 {
												v144 = ie92424dd58acb4b7(cx, fp.wrapping_add(137216), v140, a0, a1, v110);
												v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
												v147 = and_r(v140, v146);
												v148 = bic_r(v140, v147);
												v149 = bic_r(v148, v139);
												v150 = any(&v149);
												if v150 {
													(v161, v162, v163) = (v149, 0u32, splat(4294967295u32 as u32));
													'l34: loop {
														'b43: {
															v164 = any(&v161);
															if v164 {
																'b46: {
																	v176 = (v162 < 4u32);
																	if v176 {
																		v180 = bsl_r(v161, ceq_r(v163, splat(4294967295u32 as u32)), splat(if v176 { u32::MAX } else { 0 }));
																		v183 = v180;
																		break 'b46;
																	} else {
																		v183 = splat(if v176 { u32::MAX } else { 0 });
																		break 'b46;
																	}
																}
																v184 = v183;
																v185 = and_r(v161, v184);
																v186 = any(&v185);
																if v186 {
																	'b62: {
																		v192 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(29u32.wrapping_add(v162))) as u64)) as u64));
																		v193 = lda_u32(v192, v185);
																		v195 = ne64(cat_w(v193, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64));
																		v196 = v195;
																		v197 = and_r(v185, v196);
																		v198 = any(&v197);
																		if v198 {
																			v201 = lda_u32(v192, v197);
																			v202 = cat_w(v201, R([vdupq_n_u32(0); 1]));
																			v203 = lda_u32(v38, v197);
																			v204 = i7cae2714e7bca420(cx, fp.wrapping_add(137216), v197, a0, v203, v110, splat(5u32 as u32));
																			v206 = bsl_r(v197, eq64(v202, v204), v195);
																			v209 = v206;
																			break 'b62;
																		} else {
																			v209 = v195;
																			break 'b62;
																		}
																	}
																	v210 = v209;
																	v211 = and_r(v185, v210);
																	v212 = bsl_r(v211, splat(v162 as u32), v163);
																	v213 = bic_r(v185, v139);
																	v214 = any(&v213);
																	if v214 {
																		v216 = v162.wrapping_add(1u32);
																		(v161, v162, v163) = (v213, v216, v212);
																		continue 'l34;
																	} else {
																		v166 = v212;
																		break 'b43;
																	}
																} else {
																	v166 = v163;
																	break 'b43;
																}
															} else {
																v166 = v163;
																break 'b43;
															}
														}
														v168 = ceq_r(v166, splat(4294967295u32 as u32));
														v169 = and_r(v149, v168);
														v170 = bsl_r(v169, splat(13u32 as u32), v138);
														v171 = orr_r(v139, v169);
														v172 = bic_r(v149, v147);
														v173 = bic_r(v172, v171);
														v174 = any(&v173);
														if v174 {
															v220 = add_r(a2, mul_r(splat(168u32 as u32), v113));
															v223 = add64(a1, cat_w(add_r(v220, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v223, v173, (lo::<1, 2>(v128)));
															v228 = add64(a1, cat_w(add_r(v220, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
															sta_u32(v228, v173, add_r(v166, splat(1u32 as u32)));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, v113);
															sta_u32(add64(a1, cat_w(add_r(v220, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u32(add64(a1, cat_w(add_r(v220, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat(0u32 as u32));
															sta_u64(add64(a1, cat_w(add_r(v220, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v173, splat64(0u64 as u64));
															v260 = bsl_r(v173, add_r(v113, splat(1u32 as u32)), v113);
															(v153, v154, v155) = (v171, v170, v260);
															break 'b31;
														} else {
															(v153, v154, v155) = (v171, v170, v113);
															break 'b31;
														}
													}
												} else {
													(v153, v154, v155) = (v139, v138, v113);
													break 'b31;
												}
											} else {
												(v153, v154, v155) = (v139, v138, v113);
												break 'b31;
											}
										}
										v156 = bic_r(v123, v153);
										v157 = any(&v156);
										if v157 {
											v263 = lda_u32(v38, v156);
											v264 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v156, a0, v263, v110, splat(2u32 as u32));
											v265 = lda_u32(v38, v156);
											v266 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v156, a0, v265, v110, splat(3u32 as u32));
											v267 = i240c5b381f1ed0d3(cx, fp.wrapping_add(137216), v156, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v264, v266);
											(v109, v110, v111, v112, v113) = (v156, v267, v154, v153, v155);
											continue 'l19;
										} else {
											(v116, v117) = (v153, v154);
											break 'b24;
										}
									} else {
										(v116, v117) = (v112, v111);
										break 'b24;
									}
								} else {
									(v116, v117) = (v112, v111);
									break 'b24;
								}
							}
							v118 = bic_r(v88, v116);
							v119 = any(&v118);
							if v119 {
								'b37: {
									v270 = fla((fp as u64).wrapping_add(33792), 384);
									v271 = fla((fp as u64).wrapping_add(46080), 384);
									v272 = (l64(a0)[first(&v118) & 15] as u64);
									v274 = eq64(a0, splat64(v272 as u64));
									v275 = bic_r(v118, v274);
									v276 = any(&v275);
									if v276 {
										icc295e07eb173dca(cx, fp.wrapping_add(137216), v118, a0, a4, a5);
										v280 = fla((fp as u64).wrapping_add(157184), 384);
										cpyb((fp as u64).wrapping_add(46080), (fp as u64).wrapping_add(157184), &v118, 384);
										break 'b37;
									} else {
										i72769f3e2475f182(cx, fp.wrapping_add(137216), v118, v272, a4, a5);
										v284 = fla((fp as u64).wrapping_add(157184), 384);
										cpyb((fp as u64).wrapping_add(46080), (fp as u64).wrapping_add(157184), &v118, 384);
										break 'b37;
									}
								}
								cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(46080), &v118, 384);
								v288 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v118, v270);
								(v290, v291, v292) = (v118, v288, splat64(0u64 as u64));
								'l40: loop {
									'b51: {
										v293 = any(&v290);
										if v293 {
											v298 = cne_r(v291, splat(4294967295u32 as u32));
											v299 = and_r(v290, v298);
											v300 = any(&v299);
											if v300 {
												'b60: {
													v303 = lda_u32(v38, v299);
													v304 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v299, a0, v303, v291, splat(2u32 as u32));
													v305 = lda_u32(v38, v299);
													v306 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v299, a0, v305, v291, splat(3u32 as u32));
													v307 = ge64s(v306, splat64((0i64 as i64) as u64));
													v308 = v307;
													v309 = bic_r(v299, v308);
													v310 = any(&v309);
													if v310 {
														v313 = ie92424dd58acb4b7(cx, fp.wrapping_add(137216), v309, a0, a1, v291);
														v314 = bsl_r(v309, v313, v307);
														v317 = v314;
														break 'b60;
													} else {
														v317 = v307;
														break 'b60;
													}
												}
												'b70: {
													v318 = v317;
													v319 = and_r(v299, v318);
													v320 = bic_r(v299, v319);
													v321 = bic_r(v320, v116);
													v322 = any(&v321);
													if v322 {
														v324 = i9d2d06590a7755fd(cx, fp.wrapping_add(137216), v321, a0, a4, a5, v304, v306);
														(v331, v332, v333) = (v321, 0u32, splat(if true { u32::MAX } else { 0 }));
														'l69: loop {
															'b81: {
																v334 = any(&v331);
																if v334 {
																	v346 = and_r(clt_r(splat(v332 as u32), v324), v333);
																	v347 = and_r(v331, v346);
																	v348 = any(&v347);
																	if v348 {
																		'b89: {
																			v351 = fla((fp as u64).wrapping_add(59904), 8);
																			v352 = if391412acccbd177(cx, fp.wrapping_add(137216), v347, a0, a1, a4, a5, v291, splat(v332 as u32), v351);
																			v353 = ceq_r(v352, splat(1u32 as u32));
																			v354 = v353;
																			v355 = and_r(v347, v354);
																			v356 = any(&v355);
																			if v356 {
																				v359 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v360 = i26dd22ca18c15835(cx, fp.wrapping_add(137216), v355, a0, a1, a4, a5, v359);
																				v361 = bsl_r(v355, v360, v353);
																				v364 = v361;
																				break 'b89;
																			} else {
																				v364 = v353;
																				break 'b89;
																			}
																		}
																		v365 = v364;
																		v366 = and_r(v347, v365);
																		v367 = bsl_r(v366, splat(if false { u32::MAX } else { 0 }), v333);
																		v368 = bic_r(v347, v116);
																		v369 = any(&v368);
																		if v369 {
																			v371 = v332.wrapping_add(1u32);
																			(v331, v332, v333) = (v368, v371, v367);
																			continue 'l69;
																		} else {
																			v336 = v367;
																			break 'b81;
																		}
																	} else {
																		v336 = v333;
																		break 'b81;
																	}
																} else {
																	v336 = v333;
																	break 'b81;
																}
															}
															v337 = v336;
															v338 = and_r(v321, v337);
															v342 = bsl_w(v338, orr_r(v292, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v304), splat(63)))), v292);
															v327 = v342;
															break 'b70;
														}
													} else {
														v327 = v292;
														break 'b70;
													}
												}
												v328 = bic_r(v299, v116);
												v329 = any(&v328);
												if v329 {
													v374 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v328, v270);
													(v290, v291, v292) = (v328, v374, v327);
													continue 'l40;
												} else {
													v295 = v327;
													break 'b51;
												}
											} else {
												v295 = v292;
												break 'b51;
											}
										} else {
											v295 = v292;
											break 'b51;
										}
									}
									if v119 {
										(v379, v380, v381, v382) = (v118, 0u32, v116, v117);
										'l61: loop {
											'b73: {
												v383 = any(&v379);
												if v383 {
													v391 = clt_r(splat(v380 as u32), a3);
													v392 = and_r(v379, v391);
													v393 = any(&v392);
													if v393 {
														v397 = add_r(a2, splat(168u32.wrapping_mul(v380) as u32));
														v401 = lda_u32(add64(a1, cat_w(add_r(v397, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v392);
														v403 = sx64(v401);
														v404 = i240c5b381f1ed0d3(cx, fp.wrapping_add(137216), v392, a0, a4, a5, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
														(v407, v408, v409, v410, v411) = (v392, v404, v381, splat(0u32 as u32), v382);
														'l78: loop {
															'b88: {
																v412 = any(&v407);
																if v412 {
																	v421 = cne_r(v408, splat(4294967295u32 as u32));
																	v422 = and_r(v407, v421);
																	v423 = any(&v422);
																	if v423 {
																		'b97: {
																			v426 = lda_u32(v38, v422);
																			v427 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v422, a0, v426, v408, splat(2u32 as u32));
																			v428 = fla((fp as u64).wrapping_add(59904), 8);
																			v429 = lda_u32(v38, v422);
																			v430 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v422, a0, v429, v408, splat(3u32 as u32));
																			{ let o = ld64n((fp as u64).wrapping_add(59904) as u64); st64n((fp as u64).wrapping_add(59904) as u64, bsl_w(v422, v430, o)); }
																			v432 = ne64(v427, v403);
																			v433 = v432;
																			v434 = bic_r(v422, v433);
																			v435 = ld64n((fp as u64).wrapping_add(59904) as u64);
																			v438 = orr_r(v432, lt64s(v435, splat64((0i64 as i64) as u64)));
																			v439 = and_r(v422, v438);
																			v440 = bic_r(v422, v439);
																			v441 = bic_r(v440, v409);
																			v442 = any(&v441);
																			if v442 {
																				v445 = ld64n((fp as u64).wrapping_add(59904) as u64);
																				v446 = i9d2d06590a7755fd(cx, fp.wrapping_add(137216), v441, a0, a4, a5, v427, v445);
																				(v455, v456, v457, v458, v459) = (v441, 0u32, v409, v410, v411);
																				'l96: loop {
																					v460 = any(&v455);
																					if v460 {
																						v463 = clt_r(splat(v456 as u32), v446);
																						v464 = and_r(v455, v463);
																						v465 = any(&v464);
																						if v465 {
																							'b120: {
																								v468 = fla((fp as u64).wrapping_add(60672), 8);
																								v469 = if391412acccbd177(cx, fp.wrapping_add(137216), v464, a0, a1, a4, a5, v408, splat(v456 as u32), v468);
																								v471 = cne_r(v469, splat(1u32 as u32));
																								v472 = and_r(v464, v471);
																								v473 = bic_r(v464, v472);
																								v474 = bic_r(v473, v457);
																								v475 = any(&v474);
																								if v475 {
																									(v486, v487, v488) = (v474, 0u32, splat(if false { u32::MAX } else { 0 }));
																									'l119: loop {
																										'b135: {
																											v489 = any(&v486);
																											if v489 {
																												v497 = clt_r(splat(v487 as u32), v458);
																												v498 = and_r(v486, v497);
																												v499 = any(&v498);
																												if v499 {
																													'b151: {
																														v502 = v488;
																														v503 = bic_r(v498, v502);
																														v504 = any(&v503);
																														if v504 {
																															v507 = add_r(v397, splat(40u32 as u32));
																															v512 = lda_u64(add64(a1, cat_w(add_r(v507, splat(8u32.wrapping_mul(v487) as u32)), R([vdupq_n_u32(0); 1]))), v503);
																															v513 = ld64n((fp as u64).wrapping_add(60672) as u64);
																															v515 = bsl_r(v503, eq64(v512, v513), v488);
																															v518 = v515;
																															break 'b151;
																														} else {
																															v518 = v488;
																															break 'b151;
																														}
																													}
																													v519 = bsl_r(v498, v518, v488);
																													v520 = bic_r(v498, v457);
																													v521 = any(&v520);
																													if v521 {
																														v523 = v487.wrapping_add(1u32);
																														(v486, v487, v488) = (v520, v523, v519);
																														continue 'l119;
																													} else {
																														v491 = v519;
																														break 'b135;
																													}
																												} else {
																													v491 = v488;
																													break 'b135;
																												}
																											} else {
																												v491 = v488;
																												break 'b135;
																											}
																										}
																										'b152: {
																											v492 = v491;
																											v493 = bic_r(v474, v492);
																											v494 = any(&v493);
																											if v494 {
																												v526 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												v527 = if83e88cdb0036788(cx, fp.wrapping_add(137216), v493, a0, a4, a5, v403, v526);
																												v529 = bsl_r(v493, ceq_r(v527, R([vdupq_n_u32(0); 1])), v491);
																												v532 = v529;
																												break 'b152;
																											} else {
																												v532 = v491;
																												break 'b152;
																											}
																										}
																										v533 = v532;
																										v534 = and_r(v474, v533);
																										v535 = orr_r(v472, v534);
																										v536 = bic_r(v474, v535);
																										v537 = bic_r(v536, v457);
																										v538 = any(&v537);
																										if v538 {
																											v540 = add_r(v458, splat(1u32 as u32));
																											v542 = cge_r(v540, splat(16u32 as u32));
																											v543 = and_r(v537, v542);
																											v544 = bsl_r(v543, splat(2u32 as u32), v459);
																											v545 = orr_r(v457, v543);
																											v546 = bic_r(v537, v535);
																											v547 = bic_r(v546, v545);
																											v548 = any(&v547);
																											if v548 {
																												v551 = add_r(v397, splat(40u32 as u32));
																												v555 = add64(a1, cat_w(add_r(v551, mul_r(splat(8u32 as u32), v458)), R([vdupq_n_u32(0); 1])));
																												v556 = ld64n((fp as u64).wrapping_add(60672) as u64);
																												sta_u64(v555, v547, v556);
																												v558 = bsl_r(v547, v540, v458);
																												(v480, v481, v482) = (v545, v558, v544);
																												break 'b120;
																											} else {
																												(v480, v481, v482) = (v545, v458, v544);
																												break 'b120;
																											}
																										} else {
																											(v480, v481, v482) = (v457, v458, v459);
																											break 'b120;
																										}
																									}
																								} else {
																									(v480, v481, v482) = (v457, v458, v459);
																									break 'b120;
																								}
																							}
																							v483 = bic_r(v464, v480);
																							v484 = any(&v483);
																							if v484 {
																								v561 = v456.wrapping_add(1u32);
																								(v455, v456, v457, v458, v459) = (v483, v561, v480, v481, v482);
																								continue 'l96;
																							} else {
																								(v449, v450, v451) = (v480, v481, v482);
																								break 'b97;
																							}
																						} else {
																							(v449, v450, v451) = (v457, v458, v459);
																							break 'b97;
																						}
																					} else {
																						(v449, v450, v451) = (v457, v458, v459);
																						break 'b97;
																					}
																				}
																			} else {
																				(v449, v450, v451) = (v409, v410, v411);
																				break 'b97;
																			}
																		}
																		v452 = bic_r(v422, v449);
																		v453 = any(&v452);
																		if v453 {
																			v564 = lda_u32(v38, v452);
																			v565 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v452, a0, v564, v408, splat(2u32 as u32));
																			v566 = lda_u32(v38, v452);
																			v567 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v452, a0, v566, v408, splat(3u32 as u32));
																			v568 = i240c5b381f1ed0d3(cx, fp.wrapping_add(137216), v452, a0, a4, a5, splat(if false { u32::MAX } else { 0 }), v565, v567);
																			(v407, v408, v409, v410, v411) = (v452, v568, v449, v450, v451);
																			continue 'l78;
																		} else {
																			(v414, v415, v416) = (v449, v450, v451);
																			break 'b88;
																		}
																	} else {
																		(v414, v415, v416) = (v409, v410, v411);
																		break 'b88;
																	}
																} else {
																	(v414, v415, v416) = (v409, v410, v411);
																	break 'b88;
																}
															}
															'b99: {
																v417 = bic_r(v392, v414);
																v418 = any(&v417);
																if v418 {
																	(v578, v579, v580) = (v417, 0u32, splat(0u32 as u32));
																	'l98: loop {
																		'b112: {
																			v581 = any(&v578);
																			if v581 {
																				v596 = clt_r(splat(v579 as u32), v415);
																				v597 = and_r(v578, v596);
																				v598 = any(&v597);
																				if v598 {
																					'b121: {
																						v601 = fla((fp as u64).wrapping_add(60160), 384);
																						v602 = fla((fp as u64).wrapping_add(72448), 384);
																						v603 = (l64(a0)[first(&v597) & 15] as u64);
																						v605 = eq64(a0, splat64(v603 as u64));
																						v606 = bic_r(v597, v605);
																						v607 = any(&v606);
																						if v607 {
																							icc295e07eb173dca(cx, fp.wrapping_add(137216), v597, a0, a4, a5);
																							v611 = fla((fp as u64).wrapping_add(157184), 384);
																							cpyb((fp as u64).wrapping_add(72448), (fp as u64).wrapping_add(157184), &v597, 384);
																							break 'b121;
																						} else {
																							i72769f3e2475f182(cx, fp.wrapping_add(137216), v597, v603, a4, a5);
																							v615 = fla((fp as u64).wrapping_add(157184), 384);
																							cpyb((fp as u64).wrapping_add(72448), (fp as u64).wrapping_add(157184), &v597, 384);
																							break 'b121;
																						}
																					}
																					cpyb((fp as u64).wrapping_add(60160), (fp as u64).wrapping_add(72448), &v597, 384);
																					v619 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v597, v601);
																					(v621, v622, v623) = (v597, v619, splat(if false { u32::MAX } else { 0 }));
																					'l129: loop {
																						'b147: {
																							v624 = any(&v621);
																							if v624 {
																								v636 = cne_r(v622, splat(4294967295u32 as u32));
																								v639 = and_r(v636, ceq_r(v623, R([vdupq_n_u32(0); 1])));
																								v640 = and_r(v621, v639);
																								v641 = any(&v640);
																								if v641 {
																									'b166: {
																										v644 = lda_u32(v38, v640);
																										v645 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v640, a0, v644, v622, splat(2u32 as u32));
																										v646 = eq64(v645, v403);
																										v647 = v646;
																										v648 = and_r(v640, v647);
																										v649 = any(&v648);
																										if v649 {
																											v652 = lda_u32(v38, v648);
																											v653 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v648, a0, v652, v622, splat(3u32 as u32));
																											v655 = bsl_r(v648, ge64s(v653, splat64((0i64 as i64) as u64)), v646);
																											v658 = v655;
																											break 'b166;
																										} else {
																											v658 = v646;
																											break 'b166;
																										}
																									}
																									'b182: {
																										v659 = v658;
																										v660 = and_r(v640, v659);
																										v661 = any(&v660);
																										if v661 {
																											v663 = add_r(v397, splat(40u32 as u32));
																											v668 = lda_u64(add64(a1, cat_w(add_r(v663, splat(8u32.wrapping_mul(v579) as u32)), R([vdupq_n_u32(0); 1]))), v660);
																											v669 = ifbac3ffc635098c0(cx, fp.wrapping_add(137216), v660, a0, a1, a4, a5, v622, v668);
																											v670 = bsl_r(v660, v669, v658);
																											v673 = v670;
																											break 'b182;
																										} else {
																											v673 = v658;
																											break 'b182;
																										}
																									}
																									v674 = bsl_r(v640, v673, v623);
																									v675 = bic_r(v640, v414);
																									v676 = any(&v675);
																									if v676 {
																										v678 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v675, v601);
																										(v621, v622, v623) = (v675, v678, v674);
																										continue 'l129;
																									} else {
																										v626 = v674;
																										break 'b147;
																									}
																								} else {
																									v626 = v623;
																									break 'b147;
																								}
																							} else {
																								v626 = v623;
																								break 'b147;
																							}
																						}
																						v627 = bic_r(v597, v414);
																						v629 = ceq_r(v626, R([vdupq_n_u32(0); 1]));
																						v630 = and_r(v627, v629);
																						v633 = bsl_r(v630, orr_r(v580, splat(1u32.wrapping_shl(v579 as u32) as u32)), v580);
																						v634 = any(&v627);
																						if v634 {
																							v681 = v579.wrapping_add(1u32);
																							(v578, v579, v580) = (v627, v681, v633);
																							continue 'l98;
																						} else {
																							v583 = v633;
																							break 'b112;
																						}
																					}
																				} else {
																					v583 = v580;
																					break 'b112;
																				}
																			} else {
																				v583 = v580;
																				break 'b112;
																			}
																		}
																		'b124: {
																			v584 = a6;
																			v585 = bic_r(v417, v584);
																			v587 = cne_r(v583, splat(0u32 as u32));
																			v588 = bic_r(v585, v587);
																			v591 = bsl_r(v585, add_r(splat(1u32 as u32), bsl_r(v588, splat(0u32 as u32), splat(1u32 as u32))), splat(1u32 as u32));
																			v592 = and_r(v417, v587);
																			v593 = any(&v592);
																			if v593 {
																				'b130: {
																					v684 = fla((fp as u64).wrapping_add(60672), 384);
																					v685 = fla((fp as u64).wrapping_add(72960), 384);
																					v686 = (l64(a0)[first(&v592) & 15] as u64);
																					v688 = eq64(a0, splat64(v686 as u64));
																					v689 = bic_r(v592, v688);
																					v690 = any(&v689);
																					if v690 {
																						icc295e07eb173dca(cx, fp.wrapping_add(137216), v592, a0, a4, a5);
																						v702 = fla((fp as u64).wrapping_add(157184), 384);
																						cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v592, 384);
																						break 'b130;
																					} else {
																						i72769f3e2475f182(cx, fp.wrapping_add(137216), v592, v686, a4, a5);
																						v706 = fla((fp as u64).wrapping_add(157184), 384);
																						cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v592, 384);
																						break 'b130;
																					}
																				}
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(72960), &v592, 384);
																				v710 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v592, v684);
																				(v712, v713, v714) = (v592, v710, splat64((0i64 as i64) as u64));
																				'l138: loop {
																					'b159: {
																						v715 = any(&v712);
																						if v715 {
																							v722 = cne_r(v713, splat(4294967295u32 as u32));
																							v723 = and_r(v712, v722);
																							v724 = any(&v723);
																							if v724 {
																								'b178: {
																									v727 = lda_u32(v38, v723);
																									v728 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v723, a0, v727, v713, splat(2u32 as u32));
																									v729 = v728;
																									v733 = eq64(and_r(shrv64(v295, and_r(lo::<1, 2>(v729), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																									v734 = and_r(v723, v733);
																									v735 = bic_r(v723, v734);
																									v736 = bic_r(v735, v414);
																									v737 = any(&v736);
																									if v737 {
																										(v746, v747, v748) = (v736, 0u32, v714);
																										'l177: loop {
																											v749 = any(&v746);
																											if v749 {
																												v752 = clt_r(splat(v747 as u32), v415);
																												v753 = and_r(v746, v752);
																												v754 = any(&v753);
																												if v754 {
																													'b207: {
																														v759 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v583.0[r], vdupq_n_s32(-(((v747 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																														v760 = v759;
																														v761 = and_r(v753, v760);
																														v762 = any(&v761);
																														if v762 {
																															v765 = add_r(v397, splat(40u32 as u32));
																															v770 = lda_u64(add64(a1, cat_w(add_r(v765, splat(8u32.wrapping_mul(v747) as u32)), R([vdupq_n_u32(0); 1]))), v761);
																															v771 = i10313c6ad9d93c04(cx, fp.wrapping_add(137216), v761, a0, a1, a4, a5, v713, v770);
																															v772 = bsl_r(v761, v771, v759);
																															v775 = v772;
																															break 'b207;
																														} else {
																															v775 = v759;
																															break 'b207;
																														}
																													}
																													v776 = v775;
																													v777 = and_r(v753, v776);
																													v778 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v729), splat(63)));
																													v782 = bsl_w(v777, orr_r(v748, v778), v748);
																													v783 = bic_r(v753, v414);
																													v784 = any(&v783);
																													if v784 {
																														v786 = v747.wrapping_add(1u32);
																														(v746, v747, v748) = (v783, v786, v782);
																														continue 'l177;
																													} else {
																														v742 = v782;
																														break 'b178;
																													}
																												} else {
																													v742 = v748;
																													break 'b178;
																												}
																											} else {
																												v742 = v748;
																												break 'b178;
																											}
																										}
																									} else {
																										v742 = v714;
																										break 'b178;
																									}
																								}
																								v743 = bic_r(v723, v414);
																								v744 = any(&v743);
																								if v744 {
																									v789 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v743, v684);
																									(v712, v713, v714) = (v743, v789, v742);
																									continue 'l138;
																								} else {
																									v717 = v742;
																									break 'b159;
																								}
																							} else {
																								v717 = v714;
																								break 'b159;
																							}
																						} else {
																							v717 = v714;
																							break 'b159;
																						}
																					}
																					v718 = bic_r(v592, v414);
																					v719 = any(&v718);
																					if v719 {
																						(v794, v795, v796) = (v718, v717, splat64(0u64 as u64));
																						'l179: loop {
																							'b197: {
																								v797 = any(&v794);
																								if v797 {
																									v800 = v795;
																									v802 = and_r(v800, mvn_r(v796));
																									v804 = ne64(v802, splat64(0u64 as u64));
																									v805 = and_r(v794, v804);
																									v806 = any(&v805);
																									if v806 {
																										'b208: {
																											v810 = eq64(v802, splat64(0u64 as u64));
																											v811 = bic_r(v805, v810);
																											v813 = and_r(v802, sub64(splat64(0u64 as u64), v802));
																											v814 = { let w0 = l64(v813); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
																											v817 = bsl_r(v811, sub_r(splat(63u32 as u32), (lo::<1, 2>(v814))), splat(64u32 as u32));
																											v821 = bsl_w(v805, orr_r(v796, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v817, R([vdupq_n_u32(0); 1]))), splat(63)))), v796);
																											v822 = fla((fp as u64).wrapping_add(86016), 384);
																											v823 = fla((fp as u64).wrapping_add(98304), 384);
																											v824 = (l64(a0)[first(&v805) & 15] as u64);
																											v826 = eq64(a0, splat64(v824 as u64));
																											v827 = bic_r(v805, v826);
																											v828 = any(&v827);
																											if v828 {
																												icc295e07eb173dca(cx, fp.wrapping_add(137216), v805, a0, a4, a5);
																												v832 = fla((fp as u64).wrapping_add(157184), 384);
																												cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v805, 384);
																												break 'b208;
																											} else {
																												i72769f3e2475f182(cx, fp.wrapping_add(137216), v805, v824, a4, a5);
																												v836 = fla((fp as u64).wrapping_add(157184), 384);
																												cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v805, 384);
																												break 'b208;
																											}
																										}
																										cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(98304), &v805, 384);
																										v840 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v805, v822);
																										(v842, v843, v844) = (v805, v840, splat(4294967295u32 as u32));
																										'l214: loop {
																											'b227: {
																												v845 = any(&v842);
																												if v845 {
																													v856 = cne_r(v843, splat(4294967295u32 as u32));
																													v859 = and_r(v856, ceq_r(v844, splat(4294967295u32 as u32)));
																													v860 = and_r(v842, v859);
																													v861 = any(&v860);
																													if v861 {
																														'b239: {
																															v864 = lda_u32(v38, v860);
																															v865 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v860, a0, v864, v843, splat(2u32 as u32));
																															v867 = eq64(v865, cat_w(v817, R([vdupq_n_u32(0); 1])));
																															v868 = v867;
																															v869 = and_r(v860, v868);
																															v870 = any(&v869);
																															if v870 {
																																v873 = lda_u32(v38, v869);
																																v874 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v869, a0, v873, v843, splat(3u32 as u32));
																																v877 = bsl_r(v869, eq64(v874, splat64((((-1i64 as i32) as i64)) as u64)), v867);
																																v880 = v877;
																																break 'b239;
																															} else {
																																v880 = v867;
																																break 'b239;
																															}
																														}
																														v881 = v880;
																														v882 = and_r(v860, v881);
																														v883 = bsl_r(v882, v843, v844);
																														v884 = bic_r(v860, v414);
																														v885 = any(&v884);
																														if v885 {
																															v887 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v884, v822);
																															(v842, v843, v844) = (v884, v887, v883);
																															continue 'l214;
																														} else {
																															v847 = v883;
																															break 'b227;
																														}
																													} else {
																														v847 = v844;
																														break 'b227;
																													}
																												} else {
																													v847 = v844;
																													break 'b227;
																												}
																											}
																											v848 = bic_r(v805, v414);
																											v850 = ceq_r(v847, splat(4294967295u32 as u32));
																											v851 = and_r(v848, v850);
																											v852 = bic_r(v848, v851);
																											v853 = bic_r(v852, v414);
																											v854 = any(&v853);
																											if v854 {
																												v890 = cat_w(v817, R([vdupq_n_u32(0); 1]));
																												v892 = i9d2d06590a7755fd(cx, fp.wrapping_add(137216), v853, a0, a4, a5, v890, splat64((((-1i64 as i32) as i64)) as u64));
																												(v895, v896, v897) = (v853, 0u32, v795);
																												'l240: loop {
																													v898 = any(&v895);
																													if v898 {
																														v901 = clt_r(splat(v896 as u32), v892);
																														v902 = and_r(v895, v901);
																														v903 = any(&v902);
																														if v903 {
																															'b267: {
																																v906 = fla((fp as u64).wrapping_add(111104), 8);
																																v907 = if391412acccbd177(cx, fp.wrapping_add(137216), v902, a0, a1, a4, a5, v847, splat(v896 as u32), v906);
																																v909 = cne_r(v907, splat(1u32 as u32));
																																v910 = and_r(v902, v909);
																																v911 = bic_r(v902, v910);
																																v912 = bic_r(v911, v414);
																																v913 = any(&v912);
																																if v913 {
																																	'b271: {
																																		v916 = fla((fp as u64).wrapping_add(111360), 384);
																																		v917 = fla((fp as u64).wrapping_add(123648), 384);
																																		v918 = (l64(a0)[first(&v912) & 15] as u64);
																																		v920 = eq64(a0, splat64(v918 as u64));
																																		v921 = bic_r(v912, v920);
																																		v922 = any(&v921);
																																		if v922 {
																																			icc295e07eb173dca(cx, fp.wrapping_add(137216), v912, a0, a4, a5);
																																			v930 = fla((fp as u64).wrapping_add(157184), 384);
																																			cpyb((fp as u64).wrapping_add(123648), (fp as u64).wrapping_add(157184), &v912, 384);
																																			break 'b271;
																																		} else {
																																			i72769f3e2475f182(cx, fp.wrapping_add(137216), v912, v918, a4, a5);
																																			v934 = fla((fp as u64).wrapping_add(157184), 384);
																																			cpyb((fp as u64).wrapping_add(123648), (fp as u64).wrapping_add(157184), &v912, 384);
																																			break 'b271;
																																		}
																																	}
																																	cpyb((fp as u64).wrapping_add(111360), (fp as u64).wrapping_add(123648), &v912, 384);
																																	v938 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v912, v916);
																																	(v940, v941, v942) = (v912, v938, v897);
																																	'l278: loop {
																																		v943 = any(&v940);
																																		if v943 {
																																			v946 = cne_r(v941, splat(4294967295u32 as u32));
																																			v947 = and_r(v940, v946);
																																			v948 = any(&v947);
																																			if v948 {
																																				'b294: {
																																					v951 = lda_u32(v38, v947);
																																					v952 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v947, a0, v951, v941, splat(2u32 as u32));
																																					v953 = v952;
																																					v956 = ne64(and_r(shrv64(v295, and_r(lo::<1, 2>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
																																					v957 = v942;
																																					v961 = and_r(v956, eq64(and_r(shrv64(v957, and_r(lo::<1, 2>(v953), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																																					v962 = v961;
																																					v963 = and_r(v947, v962);
																																					v964 = any(&v963);
																																					if v964 {
																																						v967 = ld64n((fp as u64).wrapping_add(111104) as u64);
																																						v968 = i10313c6ad9d93c04(cx, fp.wrapping_add(137216), v963, a0, a1, a4, a5, v941, v967);
																																						v969 = bsl_r(v963, v968, v961);
																																						v972 = v969;
																																						break 'b294;
																																					} else {
																																						v972 = v961;
																																						break 'b294;
																																					}
																																				}
																																				v973 = v972;
																																				v974 = and_r(v947, v973);
																																				v978 = bsl_w(v974, orr_r(v957, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v953), splat(63)))), v942);
																																				v979 = bic_r(v947, v414);
																																				v980 = any(&v979);
																																				if v980 {
																																					v982 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v979, v916);
																																					(v940, v941, v942) = (v979, v982, v978);
																																					continue 'l278;
																																				} else {
																																					v925 = v978;
																																					break 'b267;
																																				}
																																			} else {
																																				v925 = v942;
																																				break 'b267;
																																			}
																																		} else {
																																			v925 = v942;
																																			break 'b267;
																																		}
																																	}
																																} else {
																																	v925 = v897;
																																	break 'b267;
																																}
																															}
																															v926 = bic_r(v902, v414);
																															v927 = any(&v926);
																															if v927 {
																																v985 = v896.wrapping_add(1u32);
																																(v895, v896, v897) = (v926, v985, v925);
																																continue 'l240;
																															} else {
																																(v794, v795, v796) = (v848, v925, v821);
																																continue 'l179;
																															}
																														} else {
																															(v794, v795, v796) = (v848, v897, v821);
																															continue 'l179;
																														}
																													} else {
																														(v794, v795, v796) = (v848, v897, v821);
																														continue 'l179;
																													}
																												}
																											} else {
																												(v794, v795, v796) = (v848, v795, v821);
																												continue 'l179;
																											}
																										}
																									} else {
																										break 'b197;
																									}
																								} else {
																									break 'b197;
																								}
																							}
																							if v719 {
																								(v990, v991, v992) = (v718, 0u32, splat(0u32 as u32));
																								'l209: loop {
																									'b222: {
																										v993 = any(&v990);
																										if v993 {
																											v1007 = clt_r(splat(v991 as u32), v415);
																											v1008 = and_r(v990, v1007);
																											v1009 = any(&v1008);
																											if v1009 {
																												'b236: {
																													v1012 = fla((fp as u64).wrapping_add(86016), 384);
																													v1013 = fla((fp as u64).wrapping_add(98304), 384);
																													v1014 = (l64(a0)[first(&v1008) & 15] as u64);
																													v1016 = eq64(a0, splat64(v1014 as u64));
																													v1017 = bic_r(v1008, v1016);
																													v1018 = any(&v1017);
																													if v1018 {
																														icc295e07eb173dca(cx, fp.wrapping_add(137216), v1008, a0, a4, a5);
																														v1022 = fla((fp as u64).wrapping_add(157184), 384);
																														cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v1008, 384);
																														break 'b236;
																													} else {
																														i72769f3e2475f182(cx, fp.wrapping_add(137216), v1008, v1014, a4, a5);
																														v1026 = fla((fp as u64).wrapping_add(157184), 384);
																														cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(157184), &v1008, 384);
																														break 'b236;
																													}
																												}
																												cpyb((fp as u64).wrapping_add(86016), (fp as u64).wrapping_add(98304), &v1008, 384);
																												v1030 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1008, v1012);
																												(v1032, v1033, v1034) = (v1008, v1030, splat(if false { u32::MAX } else { 0 }));
																												'l241: loop {
																													'b255: {
																														v1035 = any(&v1032);
																														if v1035 {
																															v1046 = cne_r(v1033, splat(4294967295u32 as u32));
																															v1049 = and_r(v1046, ceq_r(v1034, R([vdupq_n_u32(0); 1])));
																															v1050 = and_r(v1032, v1049);
																															v1051 = any(&v1050);
																															if v1051 {
																																'b268: {
																																	v1054 = lda_u32(v38, v1050);
																																	v1055 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1050, a0, v1054, v1033, splat(3u32 as u32));
																																	v1056 = lt64s(v1055, splat64((0i64 as i64) as u64));
																																	v1057 = v1056;
																																	v1058 = and_r(v1050, v1057);
																																	v1059 = any(&v1058);
																																	if v1059 {
																																		v1062 = v795;
																																		v1063 = lda_u32(v38, v1058);
																																		v1064 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1058, a0, v1063, v1033, splat(2u32 as u32));
																																		v1069 = bsl_r(v1058, ne64(and_r(shrv64(v1062, and_r(lo::<1, 2>(v1064), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1056);
																																		v1072 = v1069;
																																		break 'b268;
																																	} else {
																																		v1072 = v1056;
																																		break 'b268;
																																	}
																																}
																																'b279: {
																																	v1073 = v1072;
																																	v1074 = and_r(v1050, v1073);
																																	v1075 = any(&v1074);
																																	if v1075 {
																																		v1077 = add_r(v397, splat(40u32 as u32));
																																		v1082 = lda_u64(add64(a1, cat_w(add_r(v1077, splat(8u32.wrapping_mul(v991) as u32)), R([vdupq_n_u32(0); 1]))), v1074);
																																		v1083 = ifbac3ffc635098c0(cx, fp.wrapping_add(137216), v1074, a0, a1, a4, a5, v1033, v1082);
																																		v1084 = bsl_r(v1074, v1083, v1072);
																																		v1087 = v1084;
																																		break 'b279;
																																	} else {
																																		v1087 = v1072;
																																		break 'b279;
																																	}
																																}
																																v1088 = bsl_r(v1050, v1087, v1034);
																																v1089 = bic_r(v1050, v414);
																																v1090 = any(&v1089);
																																if v1090 {
																																	v1092 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1089, v1012);
																																	(v1032, v1033, v1034) = (v1089, v1092, v1088);
																																	continue 'l241;
																																} else {
																																	v1037 = v1088;
																																	break 'b255;
																																}
																															} else {
																																v1037 = v1034;
																																break 'b255;
																															}
																														} else {
																															v1037 = v1034;
																															break 'b255;
																														}
																													}
																													v1038 = bic_r(v1008, v414);
																													v1039 = v1037;
																													v1040 = and_r(v1038, v1039);
																													v1043 = bsl_r(v1040, orr_r(v992, splat(1u32.wrapping_shl(v991 as u32) as u32)), v992);
																													v1044 = any(&v1038);
																													if v1044 {
																														v1095 = v991.wrapping_add(1u32);
																														(v990, v991, v992) = (v1038, v1095, v1043);
																														continue 'l209;
																													} else {
																														v995 = v1043;
																														break 'b222;
																													}
																												}
																											} else {
																												v995 = v992;
																												break 'b222;
																											}
																										} else {
																											v995 = v992;
																											break 'b222;
																										}
																									}
																									v999 = cne_r(and_r(v583, mvn_r(v995)), splat(0u32 as u32));
																									v1000 = and_r(v718, v999);
																									v1001 = bsl_r(v1000, splat(14u32 as u32), v416);
																									v1002 = orr_r(v414, v1000);
																									v1003 = bic_r(v718, v1002);
																									v1004 = any(&v1003);
																									if v1004 {
																										v1098 = bsl_r(v1003, splat(1u32 as u32), splat(0u32 as u32));
																										v1100 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
																										v1101 = and_r(v1003, v1100);
																										v1102 = any(&v1101);
																										if v1102 {
																											'b250: {
																												v1105 = fla((fp as u64).wrapping_add(85504), 384);
																												v1106 = fla((fp as u64).wrapping_add(97792), 384);
																												v1107 = (l64(a0)[first(&v1101) & 15] as u64);
																												v1109 = eq64(a0, splat64(v1107 as u64));
																												v1110 = bic_r(v1101, v1109);
																												v1111 = any(&v1110);
																												if v1111 {
																													icc295e07eb173dca(cx, fp.wrapping_add(137216), v1101, a0, a4, a5);
																													v1115 = fla((fp as u64).wrapping_add(157184), 384);
																													cpyb((fp as u64).wrapping_add(97792), (fp as u64).wrapping_add(157184), &v1101, 384);
																													break 'b250;
																												} else {
																													i72769f3e2475f182(cx, fp.wrapping_add(137216), v1101, v1107, a4, a5);
																													v1119 = fla((fp as u64).wrapping_add(157184), 384);
																													cpyb((fp as u64).wrapping_add(97792), (fp as u64).wrapping_add(157184), &v1101, 384);
																													break 'b250;
																												}
																											}
																											cpyb((fp as u64).wrapping_add(85504), (fp as u64).wrapping_add(97792), &v1101, 384);
																											v1123 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1101, v1105);
																											(v1125, v1126, v1127) = (v1101, v1123, v1098);
																											'l256: loop {
																												v1128 = any(&v1125);
																												if v1128 {
																													v1131 = cne_r(v1126, splat(4294967295u32 as u32));
																													v1132 = and_r(v1125, v1131);
																													v1133 = any(&v1132);
																													if v1133 {
																														'b280: {
																															v1136 = lda_u32(v38, v1132);
																															v1137 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1132, a0, v1136, v1126, splat(3u32 as u32));
																															v1138 = lt64s(v1137, splat64((0i64 as i64) as u64));
																															v1139 = v1138;
																															v1140 = and_r(v1132, v1139);
																															v1141 = any(&v1140);
																															if v1141 {
																																v1144 = v795;
																																v1145 = lda_u32(v38, v1140);
																																v1146 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1140, a0, v1145, v1126, splat(2u32 as u32));
																																v1151 = bsl_r(v1140, ne64(and_r(shrv64(v1144, and_r(lo::<1, 2>(v1146), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v1138);
																																v1154 = v1151;
																																break 'b280;
																															} else {
																																v1154 = v1138;
																																break 'b280;
																															}
																														}
																														'b289: {
																															v1155 = v1154;
																															v1156 = and_r(v1132, v1155);
																															v1157 = any(&v1156);
																															if v1157 {
																																v1159 = lda_u32(v38, v1156);
																																v1160 = i7cae2714e7bca420(cx, fp.wrapping_add(137216), v1156, a0, v1159, v1126, splat(4u32 as u32));
																																v1161 = if24a622e0ef0d173(cx, fp.wrapping_add(137216), v1156, a1, v1160);
																																v1163 = bsl_r(v1156, ceq_r(v1161, R([vdupq_n_u32(0); 1])), v1154);
																																v1166 = v1163;
																																break 'b289;
																															} else {
																																v1166 = v1154;
																																break 'b289;
																															}
																														}
																														v1167 = v1166;
																														v1168 = and_r(v1132, v1167);
																														v1170 = bsl_r(v1168, add_r(v1127, splat(1u32 as u32)), v1127);
																														v1171 = bic_r(v1132, v1002);
																														v1172 = any(&v1171);
																														if v1172 {
																															v1174 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1171, v1105);
																															(v1125, v1126, v1127) = (v1171, v1174, v1170);
																															continue 'l256;
																														} else {
																															(v693, v694, v695, v696, v697) = (v1002, v995, v1170, v795, v1001);
																															break 'b124;
																														}
																													} else {
																														(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																														break 'b124;
																													}
																												} else {
																													(v693, v694, v695, v696, v697) = (v1002, v995, v1127, v795, v1001);
																													break 'b124;
																												}
																											}
																										} else {
																											(v693, v694, v695, v696, v697) = (v1002, v995, v1098, v795, v1001);
																											break 'b124;
																										}
																									} else {
																										(v693, v694, v695, v696, v697) = (v1002, v995, splat(0u32 as u32), v795, v1001);
																										break 'b124;
																									}
																								}
																							} else {
																								(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v795, v416);
																								break 'b124;
																							}
																						}
																					} else {
																						(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), v717, v416);
																						break 'b124;
																					}
																				}
																			} else {
																				(v693, v694, v695, v696, v697) = (v414, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), v416);
																				break 'b124;
																			}
																		}
																		v698 = bic_r(v417, v693);
																		v699 = any(&v698);
																		if v699 {
																			'b150: {
																				v1177 = fla((fp as u64).wrapping_add(60672), 384);
																				v1178 = fla((fp as u64).wrapping_add(72960), 384);
																				v1179 = (l64(a0)[first(&v698) & 15] as u64);
																				v1181 = eq64(a0, splat64(v1179 as u64));
																				v1182 = bic_r(v698, v1181);
																				v1183 = any(&v1182);
																				if v1183 {
																					icc295e07eb173dca(cx, fp.wrapping_add(137216), v698, a0, a4, a5);
																					v1187 = fla((fp as u64).wrapping_add(157184), 384);
																					cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v698, 384);
																					break 'b150;
																				} else {
																					i72769f3e2475f182(cx, fp.wrapping_add(137216), v698, v1179, a4, a5);
																					v1191 = fla((fp as u64).wrapping_add(157184), 384);
																					cpyb((fp as u64).wrapping_add(72960), (fp as u64).wrapping_add(157184), &v698, 384);
																					break 'b150;
																				}
																			}
																			'b172: {
																				cpyb((fp as u64).wrapping_add(60672), (fp as u64).wrapping_add(72960), &v698, 384);
																				v1196 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
																				v1197 = and_r(v698, v1196);
																				v1198 = any(&v1197);
																				if v1198 {
																					v1200 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1197, v1177);
																					(v1230, v1231, v1232) = (v1197, v1200, v591);
																					'l171: loop {
																						v1233 = any(&v1230);
																						if v1233 {
																							v1236 = cne_r(v1231, splat(4294967295u32 as u32));
																							v1237 = and_r(v1230, v1236);
																							v1238 = any(&v1237);
																							if v1238 {
																								'b206: {
																									v1241 = lda_u32(v38, v1237);
																									v1242 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1237, a0, v1241, v1231, splat(2u32 as u32));
																									v1243 = eq64(v1242, v403);
																									v1244 = v1243;
																									v1245 = and_r(v1237, v1244);
																									v1246 = any(&v1245);
																									if v1246 {
																										v1249 = lda_u32(v38, v1245);
																										v1250 = i7cae2714e7bca420(cx, fp.wrapping_add(144896), v1245, a0, v1249, v1231, splat(3u32 as u32));
																										v1252 = bsl_r(v1245, ge64s(v1250, splat64((0i64 as i64) as u64)), v1243);
																										v1255 = v1252;
																										break 'b206;
																									} else {
																										v1255 = v1243;
																										break 'b206;
																									}
																								}
																								'b217: {
																									v1256 = v1255;
																									v1257 = and_r(v1237, v1256);
																									v1258 = any(&v1257);
																									if v1258 {
																										v1260 = lda_u32(v38, v1257);
																										v1261 = i7cae2714e7bca420(cx, fp.wrapping_add(137216), v1257, a0, v1260, v1231, splat(4u32 as u32));
																										v1262 = if24a622e0ef0d173(cx, fp.wrapping_add(137216), v1257, a1, v1261);
																										v1264 = bsl_r(v1257, ceq_r(v1262, R([vdupq_n_u32(0); 1])), v1255);
																										v1267 = v1264;
																										break 'b217;
																									} else {
																										v1267 = v1255;
																										break 'b217;
																									}
																								}
																								v1268 = v1267;
																								v1269 = and_r(v1237, v1268);
																								v1271 = bsl_r(v1269, add_r(v1232, splat(1u32 as u32)), v1232);
																								v1272 = bic_r(v1237, v693);
																								v1273 = any(&v1272);
																								if v1273 {
																									v1275 = ie3d6360d3941fab9(cx, fp.wrapping_add(137216), v1272, v1177);
																									(v1230, v1231, v1232) = (v1272, v1275, v1271);
																									continue 'l171;
																								} else {
																									v1203 = v1271;
																									break 'b172;
																								}
																							} else {
																								v1203 = v1232;
																								break 'b172;
																							}
																						} else {
																							v1203 = v1232;
																							break 'b172;
																						}
																					}
																				} else {
																					v1203 = v591;
																					break 'b172;
																				}
																			}
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v415);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v694);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v583);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v695);
																			sta_u32(add64(a1, cat_w(add_r(v397, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v698, v1203);
																			v1226 = add64(a1, cat_w(add_r(v397, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
																			sta_u64(v1226, v698, v696);
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		} else {
																			(v573, v574) = (v693, v697);
																			break 'b99;
																		}
																	}
																} else {
																	(v573, v574) = (v414, v416);
																	break 'b99;
																}
															}
															v575 = bic_r(v392, v573);
															v576 = any(&v575);
															if v576 {
																v1278 = v380.wrapping_add(1u32);
																(v379, v380, v381, v382) = (v575, v1278, v573, v574);
																continue 'l61;
															} else {
																(v385, v386) = (v573, v574);
																break 'b73;
															}
														}
													} else {
														(v385, v386) = (v381, v382);
														break 'b73;
													}
												} else {
													(v385, v386) = (v381, v382);
													break 'b73;
												}
											}
											v387 = bic_r(v118, v385);
											v388 = bsl_r(v387, splat(0u32 as u32), v386);
											v55 = v388;
											break 'b5;
										}
									} else {
										v55 = v117;
										break 'b5;
									}
								}
							} else {
								v55 = v117;
								break 'b5;
							}
						}
					} else {
						v55 = v86;
						break 'b5;
					}
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v55;
}

