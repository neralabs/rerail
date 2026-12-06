//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `named_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9518e0a986bee94b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v87: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v92: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: u64;
	let mut v94: u64;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v95: u64;
	let mut v51: R<2>;
	let mut v96: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: u32;
	let mut v69: R<1>;
	let mut v71: u64;
	let mut v98: u64;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v79: u32;
	v0 = k;
	v87 = fla((fp as u64).wrapping_add(0), 4);
	v88 = (fp as u64).wrapping_add(0);
	v89 = a3.wrapping_sub(v88);
	v90 = add64(v87, splat64(v89 as u64));
	v14 = fla((fp as u64).wrapping_add(7424), 4);
	zrow((fp as u64).wrapping_add(7424), &v0, 12);
	v17 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
	{ let v = v17; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	v19 = fla((fp as u64).wrapping_add(7552), 4);
	v21 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
	{ let v = v21; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7552)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	v23 = fla((fp as u64).wrapping_add(7680), 4);
	v25 = lda_u32(add64(a1, splat64(32u64 as u64)), v0);
	{ let v = v25; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7680)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	(v28, v29) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v30 = any(&v0);
			if v30 {
				v32 = 0u32;
				'l4: loop {
					v33 = fla((fp as u64).wrapping_add(8448), 4);
					v35 = ((v32 as u64)).wrapping_mul(8u64);
					v92 = v35.wrapping_shl(5u64 as u32);
					v36 = add64(v33, splat64(v92 as u64));
					v37 = lda_u64(a1, v0);
					v38 = lo::<1, 2>(v37);
					v40 = ((v28 as u64)).wrapping_mul(4u64);
					v94 = v40.wrapping_shl(5u64 as u32);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7424).wrapping_add((v94 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v44 = i619b1e4c01709e64(cx, fp.wrapping_add(10752), v0, a0, v38, a2, add_r(v42, splat(v32 as u32)));
					{ let v: R<2> = v44; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8448).wrapping_add((v92 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					if v30 {
						v59 = v32.wrapping_add(1u32);
						if v30 {
							if ((v59 < 4u32)) {
								v32 = v59;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v48 = lda_u64(add64(a1, splat64(8u64 as u64)), v0);
			v49 = lo::<1, 2>(v48);
			v50 = fla((fp as u64).wrapping_add(8448), 4);
			v95 = (fp as u64).wrapping_add(8448);
			v51 = fla((fp as u64).wrapping_add(9472), 4);
			v96 = (fp as u64).wrapping_add(9472);
			v52 = ic977bf70ed67ffb3(cx, fp.wrapping_add(10752), v0, a0, v49, v95, v96);
			v53 = v52;
			v54 = and_r(v0, v53);
			v55 = any(&v54);
			if v55 {
				v69 = bsl_r(v54, orr_r(v29, splat(1u32.wrapping_shl(v28 as u32) as u32)), v29);
				v71 = ((v28 as u64)).wrapping_mul(4u64);
				v98 = v71.wrapping_shl(5u64 as u32);
				v72 = add64(v90, splat64(v98 as u64));
				v73 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let v = v73; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v98 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v54, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v89 as u64)).wrapping_add((v98 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v77 = v69;
				break 'b12;
			} else {
				v77 = v29;
				break 'b12;
			}
		}
		if v30 {
			v79 = v28.wrapping_add(1u32);
			if v30 {
				if ((v79 < 3u32)) {
					(v28, v29) = (v79, v77);
					continue 'l1;
				} else {
					return v77;
				}
			} else {
				return v77;
			}
		} else {
			return v77;
		}
	}
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i958ba83b82d4027b(cx: Cx) {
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
	i3f5d65e4b089e404(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9597d371c5d8c6ac(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v30: R<1>;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v148: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v151: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v13, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = lda_u32(add64(a1, splat64(52u64 as u64)), v22);
				v36 = clt_r(splat(v23 as u32), v34);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ceq_r(splat(v23 as u32), a2);
						v42 = v41;
						v43 = bic_r(v37, v42);
						if a4 {
							v46 = (v23 as u64);
							v50 = bsl_r(v43, eq64(and_r(shr64(a3, (v46 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b9;
						} else {
							v53 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v54 = orr_r(v41, v53);
						v55 = v54;
						v56 = bic_r(v37, v55);
						v57 = any(&v56);
						if v57 {
							v59 = i3a088f0896cf13f3(cx, fp.wrapping_add(11776), v56, a0, a1, splat(v23 as u32));
							v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 1])), v54);
							v64 = v61;
							break 'b12;
						} else {
							v64 = v54;
							break 'b12;
						}
					}
					'b17: {
						v65 = v64;
						v66 = and_r(v37, v65);
						v67 = bic_r(v37, v66);
						v68 = bic_r(v67, v24);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v71 = a5;
								v72 = and_r(v68, v71);
								v73 = any(&v72);
								if v73 {
									v82 = lda_u32(add64(a0, splat64(180u64 as u64)), v72);
									v84 = lda_u64(add64(a1, splat64(24u64 as u64)), v72);
									v86 = lda_u64(add64(a1, splat64(32u64 as u64)), v72);
									v87 = if69d300842baf717(cx, fp.wrapping_add(21504), v72, a0, v84, v86, splat(v23 as u32));
									v88 = i619b1e4c01709e64(cx, fp.wrapping_add(21504), v72, a0, v82, v87, splat(5u32 as u32));
									v90 = eq64(v88, a6);
									v91 = and_r(v72, v90);
									v92 = bsl_r(v91, splat(if true { u32::MAX } else { 0 }), v25);
									v93 = orr_r(v24, v91);
									v94 = bic_r(v72, v66);
									v95 = bic_r(v94, v93);
									v96 = orr_r(v66, v95);
									(v99, v100, v101) = (v96, v93, v92);
									break 'b18;
								} else {
									(v99, v100, v101) = (v66, v24, v25);
									break 'b18;
								}
							}
							v102 = bic_r(v68, v99);
							v103 = bic_r(v102, v100);
							v104 = any(&v103);
							if v104 {
								v106 = lda_u64(a1, v103);
								v107 = add64(a1, splat64(24u64 as u64));
								v108 = lda_u64(v107, v103);
								v109 = add64(a1, splat64(32u64 as u64));
								v110 = lda_u64(v109, v103);
								v111 = lda_u64(v107, v103);
								v112 = lda_u64(v109, v103);
								v113 = if69d300842baf717(cx, fp.wrapping_add(21504), v103, a0, v111, v112, splat(v23 as u32));
								v114 = i62a80597a90026d2(cx, fp.wrapping_add(21504), v103, a0, v106, v108, v110, v113);
								(v117, v118, v119, v120) = (v103, 0u32, v101, v100);
								'l23: loop {
									v121 = any(&v117);
									if v121 {
										v124 = clt_r(splat(v118 as u32), v114);
										v125 = and_r(v117, v124);
										v126 = any(&v125);
										if v126 {
											v129 = fla((fp as u64).wrapping_add(11008), 4);
											v151 = (fp as u64).wrapping_add(11008);
											v130 = i70ad58d45a603923(cx, fp.wrapping_add(11776), v125, a0, a1, splat(v23 as u32), v118, v151);
											v131 = ceq_r(v130, splat(1u32 as u32));
											v132 = v131;
											v133 = and_r(v125, v132);
											v134 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v137 = and_r(v131, eq64(v134, a6));
											v138 = and_r(v125, v137);
											v139 = bsl_r(v138, splat(if true { u32::MAX } else { 0 }), v119);
											v140 = orr_r(v120, v138);
											v141 = bic_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v145 = v118.wrapping_add(1u32);
												(v117, v118, v119, v120) = (v141, v145, v139, v140);
												continue 'l23;
											} else {
												(v76, v77) = (v140, v139);
												break 'b17;
											}
										} else {
											(v76, v77) = (v120, v119);
											break 'b17;
										}
									} else {
										(v76, v77) = (v120, v119);
										break 'b17;
									}
								}
							} else {
								(v76, v77) = (v100, v101);
								break 'b17;
							}
						} else {
							(v76, v77) = (v24, v25);
							break 'b17;
						}
					}
					v78 = bic_r(v37, v76);
					v79 = any(&v78);
					if v79 {
						v148 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v78, v148, v76, v77);
						continue 'l1;
					} else {
						(v28, v29) = (v76, v77);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		v30 = bic_r(v4, v28);
		return bsl_r(v30, splat(if false { u32::MAX } else { 0 }), v29);
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95c5a7e21c579cf5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95fd05e84998c9d9(cx: &Cx, fp: *mut u8, k: R<1>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i965049c8eaf379b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i1c86176e51c8829d(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9650f134f6e66c8b(cx: Cx) {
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
	id069a5a692fedfc0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i966298c3af3628be(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v69: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v87: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v237: u64;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v239: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v57: u32;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v241: u64;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v243: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: bool;
	let mut v199: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v205: R<1>;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v231: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				'b9: {
					v23 = fla((fp as u64).wrapping_add(18944), 4);
					v24 = (v22 as u64);
					v26 = add64(a0, splat64(v24.wrapping_mul(80u64) as u64));
					v27 = fla((fp as u64).wrapping_add(19200), 4);
					v28 = (l64(v26)[first(&v3) & 15] as u64);
					v30 = eq64(v26, splat64(v28 as u64));
					v31 = bic_r(v3, v30);
					v32 = any(&v31);
					if v32 {
						ib5983d5a962ae534(cx, fp.wrapping_add(20480), v3, v26, a2);
						v37 = fla((fp as u64).wrapping_add(24064), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(24064), &v3, 8);
						break 'b9;
					} else {
						iff3a2f28ec3a198b(cx, fp.wrapping_add(20480), v3, v28, a2);
						v41 = fla((fp as u64).wrapping_add(24064), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(24064), &v3, 8);
						break 'b9;
					}
				}
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v45 = fla((fp as u64).wrapping_add(1536), 4);
				v46 = v24.wrapping_mul(4u64);
				v237 = v46.wrapping_shl(5u64 as u32);
				v47 = add64(v45, splat64(v237 as u64));
				v48 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let v = v48; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v50 = fla((fp as u64).wrapping_add(9984), 4);
				v239 = v46.wrapping_shl(5u64 as u32);
				v51 = add64(v50, splat64(v239 as u64));
				v52 = fla((fp as u64).wrapping_add(19072), 4);
				v53 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let v = v53; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v55 = any(&v3);
				if v55 {
					v57 = v22.wrapping_add(1u32);
					if v55 {
						if ((v57 < a1)) {
							v22 = v57;
							continue 'l3;
						} else {
							(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			v69 = any(&v65);
			if v69 {
				if v20 {
					(v71, v72, v73) = (v65, 0u32, splat(4294967295u32 as u32));
					'l15: loop {
						'b29: {
							v74 = fla((fp as u64).wrapping_add(1536), 4);
							v75 = (v72 as u64);
							v76 = v75.wrapping_mul(4u64);
							v241 = v76.wrapping_shl(5u64 as u32);
							v77 = add64(v74, splat64(v241 as u64));
							v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v79 = fla((fp as u64).wrapping_add(9984), 4);
							v243 = v76.wrapping_shl(5u64 as u32);
							v81 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v243 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v82 = clt_r(v78, v81);
							v83 = v82;
							v84 = and_r(v71, v83);
							v85 = any(&v84);
							if v85 {
								'b35: {
									v101 = ceq_r(v73, splat(4294967295u32 as u32));
									v102 = v101;
									v103 = bic_r(v84, v102);
									v104 = any(&v103);
									if v104 {
										v115 = add64(a0, splat64(v75.wrapping_mul(80u64) as u64));
										v116 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
										v117 = cat_w(v73, R([vdupq_n_u32(0); 1]));
										v119 = add64(a0, mul64(v117, splat64(80u64 as u64)));
										v120 = mul64(v117, splat64(4u64 as u64));
										v122 = lda_u32(add64(v74, shl64(v120, (5u64 as u32) % 64)), v103);
										v123 = ic1ef2999920d890e(cx, fp.wrapping_add(20480), v103, v115, v116, v119, v122);
										v124 = bsl_r(v103, v123, v101);
										v127 = v124;
										break 'b35;
									} else {
										v127 = v101;
										break 'b35;
									}
								}
								v128 = bsl_r(v84, v127, v82);
								v107 = v128;
								break 'b29;
							} else {
								v107 = v82;
								break 'b29;
							}
						}
						v108 = v107;
						v109 = and_r(v71, v108);
						v110 = bsl_r(v109, splat(v72 as u32), v73);
						v111 = bic_r(v71, v66);
						v112 = any(&v111);
						if v112 {
							v130 = v72.wrapping_add(1u32);
							if v112 {
								if ((v130 < a1)) {
									(v71, v72, v73) = (v111, v130, v110);
									continue 'l15;
								} else {
									v87 = v110;
									break 'b12;
								}
							} else {
								v87 = v110;
								break 'b12;
							}
						} else {
							v87 = v110;
							break 'b12;
						}
					}
				} else {
					v87 = splat(4294967295u32 as u32);
					break 'b12;
				}
			} else {
				v87 = splat(4294967295u32 as u32);
				break 'b12;
			}
		}
		'b24: {
			v88 = bic_r(v65, v66);
			v90 = ceq_r(v87, splat(4294967295u32 as u32));
			v91 = and_r(v88, v90);
			v92 = bsl_r(v91, v67, v68);
			v93 = orr_r(v66, v91);
			v94 = bic_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				'b32: {
					v138 = fla((fp as u64).wrapping_add(1536), 4);
					v139 = cat_w(v87, R([vdupq_n_u32(0); 1]));
					v140 = mul64(v139, splat64(4u64 as u64));
					v141 = add64(v138, shl64(v140, (5u64 as u32) % 64));
					v142 = lda_u32(v141, v94);
					{ let v = add_r(v142, splat(1u32 as u32)); sta_u32(v141, v94, v); }
					v146 = add64(a0, mul64(v139, splat64(80u64 as u64)));
					v148 = cne_r(lda_u8(add64(v146, splat64(64u64 as u64)), v94), R([vdupq_n_u32(0); 1]));
					v149 = v148;
					v150 = and_r(v94, v149);
					v151 = any(&v150);
					if v151 {
						'b38: {
							v158 = fla((fp as u64).wrapping_add(20480), 80);
							cpy(at((fp as u64).wrapping_add(20480), iota(0), 80), l64(v146), &v150, 80);
							v160 = fla((fp as u64).wrapping_add(20540), 80);
							v161 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
							v163 = ceq_r(v161, splat(4294967295u32 as u32));
							v164 = bic_r(v150, v163);
							v165 = any(&v164);
							if v165 {
								v175 = ld_u32(((fp as u64).wrapping_add(20540)) as *const u8, iota(0), 80);
								v176 = i68e35512911ef231(cx, fp.wrapping_add(24064), v164, v158, v142, v175);
								v177 = bsl_w(v164, v176, splat64((0i64 as i64) as u64));
								v180 = v177;
								break 'b38;
							} else {
								v180 = splat64((0i64 as i64) as u64);
								break 'b38;
							}
						}
						v182 = bsl_r(v150, ne64(v180, a2), v148);
						v168 = v182;
						break 'b32;
					} else {
						v168 = v148;
						break 'b32;
					}
				}
				v169 = v168;
				v170 = and_r(v94, v169);
				v171 = bic_r(v94, v170);
				v172 = bic_r(v171, v93);
				v173 = any(&v172);
				if v173 {
					v184 = ib4b1cfd80ff4b430(cx, fp.wrapping_add(20480), v172, a0, v87, a2, v142);
					v185 = v184;
					v186 = and_r(v172, v185);
					v187 = orr_r(v170, v186);
					v188 = bic_r(v172, v187);
					v189 = bic_r(v188, v93);
					v190 = any(&v189);
					if v190 {
						'b50: {
							if ((a3 != 0u64)) {
								(v201, v202) = (v189, 0u32);
								'l49: loop {
									'b55: {
										v203 = any(&v201);
										if v203 {
											v217 = lda_u32(add64(v146, splat64(56u64 as u64)), v201);
											v219 = clt_r(splat(v202 as u32), v217);
											v220 = and_r(v201, v219);
											v221 = any(&v220);
											if v221 {
												v224 = add_r(a4, v67);
												v225 = i68e35512911ef231(cx, fp.wrapping_add(20480), v220, v146, v142, splat(v202 as u32));
												ie240f68871c3129d(cx, fp.wrapping_add(20480), v220, a3, v224, v202, v225);
												v227 = bic_r(v220, v93);
												v228 = any(&v227);
												if v228 {
													v231 = v202.wrapping_add(1u32);
													(v201, v202) = (v227, v231);
													continue 'l49;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										} else {
											break 'b55;
										}
									}
									v205 = add_r(a4, v67);
									v207 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v208 = mul_r(splat(4u32 as u32), v205);
									{ let i = words1(v208); stj_u32(v189, splat(a5 as u32), |j| ((0u64.wrapping_add((v207 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i0d70682d4eb91e0a(cx, fp.wrapping_add(22016), v189, a3, v205, a5);
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						v199 = bsl_r(v189, add_r(v67, splat(1u32 as u32)), v67);
						v154 = v199;
						break 'b24;
					} else {
						v154 = v67;
						break 'b24;
					}
				} else {
					v154 = v67;
					break 'b24;
				}
			} else {
				v154 = v67;
				break 'b24;
			}
		}
		v155 = bic_r(v65, v93);
		v156 = any(&v155);
		if v156 {
			(v65, v66, v67, v68) = (v155, v93, v154, v92);
			continue 'l4;
		} else {
			return v92;
		}
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9692049b1b539add(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: u32;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v53 = fla((fp as u64).wrapping_add(0), 4);
	v54 = (fp as u64).wrapping_add(0);
	v55 = a0.wrapping_sub(v54);
	v56 = add64(v53, splat64(v55 as u64));
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u64;
	(v13, v14, v15, v16, v17) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v5);
	'l1: loop {
		'b6: {
			v18 = ib62299c0e89f2593(cx, fp.wrapping_add(1536), v13, a0);
			v19 = v18;
			v21 = cat_w(and_r(v19, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
			v22 = (v14 as u64);
			v25 = bsl_w(v13, orr_r(v15, shl64(v21, (v22 as u32) % 64)), v15);
			v28 = ceq_r(and_r(v19, splat(128u32 as u32)), splat(0u32 as u32));
			v29 = and_r(v13, v28);
			v30 = bsl_w(v29, v25, v16);
			v31 = orr_r(v17, v29);
			v32 = bic_r(v13, v31);
			v33 = any(&v32);
			if v33 {
				v38 = v14.wrapping_add(7u32);
				if v33 {
					if ((v38 < 64u32)) {
						(v13, v14, v15, v16, v17) = (v32, v38, v25, v30, v31);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v35 = bic_r(v2, v31);
			v36 = any(&v35);
			if v36 {
				{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v35, v, |j| (((fp as u64).wrapping_add(0).wrapping_add((v55 as u64)).wrapping_add(512u64)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
				v48 = bsl_w(v35, splat64(0u64 as u64), v30);
				v51 = v48;
				break 'b11;
			} else {
				v51 = v30;
				break 'b11;
			}
		}
		return v51;
	}
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96fa7f744118ace4(cx: Cx) {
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
	i98012297506c3125(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i970f72b8adc9a329(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = if367d1ac87c03b16(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i709a6b4c62ad10b0(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i64d19f4053b9cd3c(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i977ce7399c2a83d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: bool;
	let mut v14: u32;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v29: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v15 = (v14 == 4294967295u32);
		if v15 {
			v19 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if v15 {
					v29 = 0u32;
					break 'b6;
				} else {
					v22 = (fp as u64).wrapping_add(14080);
					iee9670ae01b24017(cx, fp.wrapping_add(17408), v2, a0, v14);
					v24 = (fp as u64).wrapping_add(26112);
					core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
					v27 = (((v22.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v29 = v27;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v29)) {
					(v32, v33, v34, v35) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v7);
					'l9: loop {
						'b13: {
							v36 = i9a3234fe98f9b2d5(cx, fp.wrapping_add(8192), v32, a0, v14, v33);
							v37 = v36;
							v38 = and_r(v32, v37);
							v39 = any(&v38);
							if v39 {
								v48 = iaef4b2af3f79d036(cx, fp.wrapping_add(8192), v38, a0, v14, v33, 2u32);
								v50 = bsl_r(v38, eq64(v48, a1), v36);
								v53 = v50;
								break 'b13;
							} else {
								v53 = v36;
								break 'b13;
							}
						}
						v54 = v53;
						v55 = and_r(v32, v54);
						v56 = bsl_r(v55, splat(if true { u32::MAX } else { 0 }), v34);
						v57 = orr_r(v35, v55);
						v58 = bic_r(v32, v57);
						v59 = any(&v58);
						if v59 {
							v61 = v33.wrapping_add(1u32);
							if v59 {
								if ((v61 < v29)) {
									(v32, v33, v34, v35) = (v58, v61, v56, v57);
									continue 'l9;
								} else {
									(v41, v42) = (v57, v56);
									break 'b10;
								}
							} else {
								(v41, v42) = (v57, v56);
								break 'b10;
							}
						} else {
							(v41, v42) = (v57, v56);
							break 'b10;
						}
					}
				} else {
					(v41, v42) = (v7, splat(if v12 { u32::MAX } else { 0 }));
					break 'b10;
				}
			}
			v43 = bic_r(v2, v41);
			v44 = bsl_r(v43, splat(if false { u32::MAX } else { 0 }), v42);
			v19 = v44;
			break 'b3;
		}
	}
	return v19;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97a47105bc2d5b4a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97ab522f3ca61eed(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	'b3: {
		v1 = k;
		v11 = add64(a0, splat64(40u64 as u64));
		v12 = lda_u32(v11, v1);
		v14 = ceq_r(v12, splat(0u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u32(v11, v16);
			v21 = ceq_r(v19, splat(1u32 as u32));
			v22 = and_r(v16, v21);
			v23 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
			v24 = v23;
			v25 = bic_r(v22, v24);
			v26 = add64(a0, splat64(44u64 as u64));
			v27 = lda_u32(v26, v25);
			v29 = orr_r(v23, cne_r(v27, splat(1u32 as u32)));
			v32 = bsl_r(v22, orr_r(v29, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }])), splat(if true { u32::MAX } else { 0 }));
			v33 = orr_r(v15, v22);
			v34 = bic_r(v16, v33);
			v35 = a2;
			v36 = and_r(v34, v35);
			v37 = lda_u32(v26, v36);
			v39 = and_r(a2, ceq_r(v37, splat(2u32 as u32)));
			v42 = bsl_r(v34, and_r(v39, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }])), v32);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v45;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97bb4d949b3c0250(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v129: R<1>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u32;
	let mut v141: u32;
	let mut v144: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v50 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
				v64 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v56, v62);
				if ((v64 != 0u64)) {
					(((v64.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v64.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v77 = 0u32;
					'l13: loop {
						'b18: {
							v83 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v116 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v114 = bsl_r(v56, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v116 = v114;
										break 'b19;
									}
								}
								v118 = bsl_r(v56, ceq_r(v116, R([vdupq_n_u32(0); 1])), splat(if v91 { u32::MAX } else { 0 }));
								v105 = v118;
								break 'b18;
							} else {
								v105 = splat(if v91 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v106 = v105;
							v107 = and_r(v56, v106);
							v108 = any(&v107);
							if v108 {
								v123 = v84.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v124 = (((v123 as u64)) as *const u32).read_unaligned();
								(((v123 as u64)) as *mut u32).write_unaligned(v124.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v129 = bic_r(v56, v106);
							if v108 {
								v133 = a2.wrapping_add(((v77.wrapping_mul(v46) as u64)));
								v134 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
								v136 = idc2b57642b31b8a0(cx, fp.wrapping_add(28672), v107, v134, v133);
								v139 = v136;
								break 'b25;
							} else {
								v139 = v41;
								break 'b25;
							}
						}
						v141 = (words1(bsl_r(v129, splat(0u32 as u32), splat(v139 as u32)))[first(&v56) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v56, v84, v141);
						if v57 {
							v144 = v77.wrapping_add(1u32);
							if v57 {
								if ((v144 < v44)) {
									v77 = v144;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v56);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97bf5bacc3d3a8af(cx: Cx) {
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
	i386321fd5c0f424f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_hole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97c5af0c84e00913(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v36: u32;
	let mut v39: u32;
	v1 = k;
	v9 = add64(a0, splat64(324u64 as u64));
	v10 = lda_u32(v9, v1);
	v11 = lda_u32(v9, v1);
	v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v11, a1), splat(0u32 as u32))));
	(v17, v18) = (v1, 0u32);
	'l1: loop {
		v19 = any(&v17);
		if v19 {
			v22 = clt_r(splat(v18 as u32), v10);
			v23 = and_r(v17, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = add64(a0, cat_w(add_r(v15, splat(4u32.wrapping_mul(v18) as u32)), R([vdupq_n_u32(0); 1])));
					if ((v18 == 0u32)) {
						v36 = 4294967295u32;
						break 'b8;
					} else {
						v36 = 0u32;
						break 'b8;
					}
				}
				sta_u32(v30, v23, splat(v36 as u32));
				if v24 {
					v39 = v18.wrapping_add(1u32);
					(v17, v18) = (v23, v39);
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

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97c7762b4f0bbf92(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i0c36fbc260b9b11a(cx, fp.wrapping_add(12288), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i4fb76dcf55e48d4c(cx, fp.wrapping_add(12288), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R([{ let r = 0usize; vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1)) }]);
										v131 = i68e35512911ef231(cx, fp.wrapping_add(12288), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i68e35512911ef231(cx, fp.wrapping_add(12288), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i0c36fbc260b9b11a(cx, fp.wrapping_add(12288), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i4fb76dcf55e48d4c(cx, fp.wrapping_add(12288), v198, a0, a2, v207);
									v211 = ia36bd51a904162b8(cx, fp.wrapping_add(12288), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = ibcbd3c16d4f7898b(cx, fp.wrapping_add(12288), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = ibf807c0611de5ad9(cx, fp.wrapping_add(12288), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = i0c36fbc260b9b11a(cx, fp.wrapping_add(12288), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `po_colset`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i97cfe6bd96584a40(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: u64) -> R<2> {
	let mut v1: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v16: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: u64;
	let mut v35: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v46: R<2>;
	let mut v48: u32;
	v1 = k;
	v51 = fla((fp as u64).wrapping_add(0), 4);
	v52 = (fp as u64).wrapping_add(0);
	v53 = a2.wrapping_sub(v52);
	v54 = add64(v51, splat64(v53 as u64));
	{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(splat(v12 as u32), a0);
				v21 = and_r(v18, splat(if ((v12 < 16u32)) { u32::MAX } else { 0 }));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(a1.0[r], vdupq_n_s32(-(((v12 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = (v12 as u64);
							v35 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							v40 = bsl_w(v30, orr_r(v13, shlv64(splat64(v34 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
							v41 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
							{ let v = add_r(v41, splat(1u32 as u32)); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v30, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v53 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v48 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v22, v48, v46);
						continue 'l1;
					} else {
						v16 = v46;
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

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98012297506c3125(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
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
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = if762121b01fc084b(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = id2ad57e00e046617(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				i6bfcefcb98dbaecb(cx, fp.wrapping_add(38912), v100, v51, v65, v68, true);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				id097e43695e3481e(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				i790daa7a9be92cb2(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i983961de0807f82e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ldg_u32_o((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i294856b2085aaf17(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9847c781e6393d70(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i986af74e700dd554(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								iaebbcc477d1c5a94(cx, fp.wrapping_add(1536), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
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
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9886bb592ab98081(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v153: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v163: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: bool;
	let mut v164: u64;
	let mut v143: u32;
	let mut v167: u64;
	let mut v174: u64;
	let mut v172: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v138 = (v137.count_ones() as u64);
				v140 = v90.wrapping_add(((v138 as u32)));
				v141 = any(&v5);
				if v141 {
					v143 = v89.wrapping_add(8u32);
					if v141 {
						if ((v143 < v81)) {
							(v89, v90) = (v143, v140);
							continue 'l15;
						} else {
							v94 = v140;
							break 'b16;
						}
					} else {
						v94 = v140;
						break 'b16;
					}
				} else {
					v94 = v140;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v153 = v106;
			break 'b22;
		} else {
			v153 = v42;
			break 'b22;
		}
	}
	'b28: {
		v154 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v153, 2u32);
		v156 = v83.wrapping_add(((v154 as u32)));
		v158 = v156.wrapping_add(v94.wrapping_mul(v103));
		if ((v158 < v42)) {
			v163 = v158;
			break 'b28;
		} else {
			v163 = v42;
			break 'b28;
		}
	}
	'b35: {
		v164 = i6f4b73abca4242f9(cx, fp.wrapping_add(9216), v5, a0, v29, v163, 8u32);
		if ((v103 >= 8u32)) {
			v167 = (!0u64);
			v174 = v167;
			break 'b35;
		} else {
			v172 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v174 = v172;
			break 'b35;
		}
	}
	return ((v164 & v174));
}

/// `sk_group_steps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98920d0d0ee019ee(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<1>, a6: u32, a7: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v54: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v62: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v76: R<1>;
	let mut v117: R<1>;
	let mut v86: R<1>;
	let mut v77: R<2>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v90: R<2>;
	let mut v96: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v98: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v108: R<1>;
	let mut v99: R<1>;
	let mut v145: u32;
	let mut v112: R<2>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a0 as u64))) as *const u32, v21.0[r], v24.0[r]) }]);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((fp as u64).wrapping_add(3072), 4);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((fp as u64).wrapping_add(3328), 4);
					i11ff9b6c8976ed5b(cx, fp.wrapping_add(5120), v3, v36, a5, a6, a7);
					v39 = fla((fp as u64).wrapping_add(8704), 4);
					cpyw((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(8704), &v3, 8);
					cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(3328), &v3, 8);
					v42 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 1]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((fp as u64).wrapping_add(4096), 8);
					i94594d00166cdb52(cx, fp.wrapping_add(5120), v3, v63, a5, a6, a7);
					v66 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 1])));
						v129 = i760d4031cfbaa257(cx, fp.wrapping_add(5120), v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 1])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((fp as u64).wrapping_add(3200), 4);
				v136 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98a9c7cb4dddbe73(cx: Cx) {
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
	ifffc55c47d59ed89(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c585b693526ed6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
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
			v21 = fla((fp as u64).wrapping_add(8192), 368);
			v22 = fla((fp as u64).wrapping_add(39680), 368);
			v23 = (fp as u64).wrapping_add(51456);
			i2e8ee27b6599c040(cx, fp.wrapping_add(75264), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v23 as u64); 16], &v1, 368);
			v28 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(63488), 368);
			cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((fp as u64).wrapping_add(19968), 368);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i295ecb8fd4d31d67(cx, fp.wrapping_add(32768), v1, v21);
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
								v62 = i3ca7b91c874004f0(cx, fp.wrapping_add(32768), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i3ca7b91c874004f0(cx, fp.wrapping_add(32768), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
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
									v79 = i3ca7b91c874004f0(cx, fp.wrapping_add(32768), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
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
									v89 = i3ca7b91c874004f0(cx, fp.wrapping_add(32768), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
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
								v100 = i295ecb8fd4d31d67(cx, fp.wrapping_add(32768), v97, v21);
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

