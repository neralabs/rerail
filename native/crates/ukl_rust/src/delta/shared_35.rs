//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `change_rows_clear_items`'s chunk of every lane.
pub(super) unsafe fn i98178a2e2618758e(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i65b396803e6bd1e8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_map_entry`, called.
pub(super) unsafe fn i9825e9e2c9dc719f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v31: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v52: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = i4a3c20478ad36ed3(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 2]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = if6e9d55fc926835c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_stats_inner`, called.
pub(super) unsafe fn i98335c92ef13e2b2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(71680);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = (cx.fp as u64).wrapping_add(20992);
			v122 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v66, v69, true);
			v124 = (cx.fp as u64).wrapping_add(74240);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = (cx.fp as u64).wrapping_add(34304);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v131);
			v133 = (cx.fp as u64).wrapping_add(36352);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v132, v128);
			v135 = (cx.fp as u64).wrapping_add(57856);
			core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
			core::ptr::copy((v133 as u64) as *const u8, (v129 as u64) as *mut u8, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v138);
			v140 = (cx.fp as u64).wrapping_add(38656);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v52, v142);
			v144 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v129 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
			v146 = (((v144 as u64)) as *const u64).read_unaligned();
			v148 = (((v146.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = (cx.fp as u64).wrapping_add(41984);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v143, v121, v148);
			v151 = (cx.fp as u64).wrapping_add(80384);
			core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 104);
			core::ptr::copy((v149 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
			v154 = fla((cx.fp as u64).wrapping_add(45312), 280);
			i999a28bd7ae627c4(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v121, v139);
			v156 = fla((cx.fp as u64).wrapping_add(78848), 280);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(78848), &v6, 280);
			ic54d8b52b1cc3b26(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v6, v139, v140, v154, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i987c153dce768e68(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ic5670a908a2c708b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_page_remove`, called.
pub(super) unsafe fn i9893b21d5687ee19(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v4: R<2>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: i64;
	let mut v19: i64;
	let mut v20: bool;
	let mut v22: bool;
	let mut v25: bool;
	let mut v27: bool;
	let mut v30: bool;
	let mut v32: u32;
	let mut v35: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v68: u64;
	let mut v69: u64;
	'b3: {
		v4 = k;
		v16 = a0.wrapping_add(24u64);
		v17 = (((v16 as u64)) as *const i64).read_unaligned();
		v18 = a1.wrapping_sub(v17);
		v19 = (((v16 as u64)) as *const i64).read_unaligned();
		v20 = (a1 >= v19);
		if v20 {
			v22 = (v18 >= (0i64 as i64));
			v25 = v22;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b6: {
		if v25 {
			v27 = (v18 < (4096i64 as i64));
			v30 = v27;
			break 'b6;
		} else {
			v30 = v25;
			break 'b6;
		}
	}
	'b9: {
		if v30 {
			v32 = (v18 as u32);
			v35 = v32;
			break 'b9;
		} else {
			v35 = 4294967295u32;
			break 'b9;
		}
	}
	if ((v35 == 4294967295u32)) {
		return ;
	} else {
		'b14: {
			v39 = a0.wrapping_add(2384u64);
			v42 = v39.wrapping_add((((v35 as u64)).wrapping_mul(4u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (v43 as u64);
			if ((a2 < v44)) {
				v49 = a2;
				break 'b14;
			} else {
				v49 = v44;
				break 'b14;
			}
		}
		if ((v49 == 0u64)) {
			return ;
		} else {
			v53 = a0.wrapping_add(40u64);
			v55 = 2u64.wrapping_mul(v44).wrapping_mul(v49);
			v57 = v55.wrapping_sub(v49.wrapping_mul(v49));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned(v58.wrapping_sub(v57));
			v61 = (v49 as u32);
			v62 = (((v42 as u64)) as *const u32).read_unaligned();
			(((v42 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v61));
			v65 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((v65 == 0u32)) {
				v68 = a0.wrapping_add(32u64);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				(((v68 as u64)) as *mut u64).write_unaligned(v69.wrapping_sub(1u64));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_cell`, called.
pub(super) unsafe fn i98cda4251616e5b4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: u64;
	let mut v48: R<4>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, splat(a2 as u32), splat(a5 as u32));
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, splat64(a0 as u64), splat(a3 as u32), splat(a4 as u32));
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, splat64(a0 as u64), v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, splat64(a0 as u64), splat(a3 as u32), splat(a4 as u32));
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, splat64(a0 as u64), v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, splat(a4 as u32), splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words2(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v65 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = i27be14eb40c6aa2b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), splat(v65 as u32), v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 2])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `merge_encsum`'s chunk of every lane.
pub(super) unsafe fn i98f0439220c2673f(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i2d8aba8c9192fbd5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `drop_parts_clear_items_inner`, called.
pub(super) unsafe fn i991f4ad1959ab1fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i865ebbf033f10fb7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `change_rows_change_items`'s chunk of every lane.
pub(super) unsafe fn i99218716b74b85be(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ic55ac8c9c280d2ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_items_inner`, called.
pub(super) unsafe fn i995ae89de7ffc1f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `drop_parts_clear`'s chunk of every lane.
pub(super) unsafe fn i995fda980e85619d(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i53d1df73d435c7a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `stats_of`, called.
pub(super) unsafe fn i999a28bd7ae627c4(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v60: R<2>;
	let mut v70: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<4>;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla((cx.fp as u64).wrapping_add(6912), 280);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = (cx.fp as u64).wrapping_add(16128);
	i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 240);
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(40u64), iota(0), 280), [(v24 as u64); 8], &v4, 240);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6916), 280);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(6920), 280);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6924), 280);
	{ let i = words2(iota(0)); stj_u32(v4, splat(v21 as u32), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(6928), 280);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v47 = fla((cx.fp as u64).wrapping_add(6932), 280);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = iaa677c3874e3e397(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(6912).wrapping_add((v53 as u64))) as *const u8, iota(0), 280);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 280)) as *mut u8); }
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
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
		v57 = fla((cx.fp as u64).wrapping_add(24064), 280);
		cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(6912), &v4, 280);
		return ;
	}
}

/// `state_end`, called.
pub(super) unsafe fn i99b0eef847ec2bd4(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v16: u32;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			v9 = (cx.fp as u64).wrapping_add(5888);
			i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = (cx.fp as u64).wrapping_add(17920);
			core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 80);
			v14 = (((v9.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `wv_rfits`, called.
pub(super) unsafe fn i99bbe6d7ea84ff2c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v33: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	(v22, v23, v24, v25, v26, v27, v28) = (v2, 0u32, splat(v9 as u32), splat(v9 as u32), splat(if v20 { u32::MAX } else { 0 }), v10, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v22);
			if v29 {
				v36 = add64(a0, splat64(176u64 as u64));
				v37 = lda_u64(v36, v22);
				v41 = lda_u32(add64(v37, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v22);
				v42 = bsl_r(v22, v41, v24);
				v44 = clt_r(splat(v23 as u32), v42);
				v45 = and_r(v22, v44);
				v46 = any(&v45);
				if v46 {
					'b9: {
						v53 = bsl_r(v45, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v23))) as u32)), v25);
						v54 = lda_u64(v36, v45);
						v55 = cat_w(v53, R([vdupq_n_u32(0); 2]));
						v57 = lda_u32(add64(v54, v55), v45);
						v59 = ceq_r(v57, splat(3u32 as u32));
						v60 = and_r(v45, v59);
						v61 = bic_r(v45, v59);
						v62 = any(&v60);
						if v62 {
							v65 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v60, a3, a4, splat(v23 as u32));
							v66 = lda_u64(v36, v60);
							v70 = lda_u32(add64(v66, cat_w(add_r(v53, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v60);
							v73 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v60, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v70.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v75 = ne64(v65, v73);
							v76 = and_r(v60, v75);
							v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v26);
							v78 = orr_r(v27, v76);
							(v81, v82) = (v77, v78);
							break 'b9;
						} else {
							(v81, v82) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v83 = any(&v61);
						if v83 {
							'b15: {
								v85 = lda_u64(v36, v61);
								v87 = lda_u32(add64(v85, v55), v61);
								v88 = ceq_r(v87, splat(2u32 as u32));
								v90 = orr_r(v88, ceq_r(v87, splat(4u32 as u32)));
								v93 = bsl_r(v61, orr_r(v90, ceq_r(v87, splat(5u32 as u32))), v28);
								v94 = v93;
								v95 = and_r(v61, v94);
								v96 = any(&v95);
								if v96 {
									v105 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, a3, a4, splat(v23 as u32));
									v106 = i8a528c187f581c51(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, a0, a1, v53);
									v108 = bsl_r(v95, ne64(v105, v106), v93);
									v111 = v108;
									break 'b15;
								} else {
									v111 = v93;
									break 'b15;
								}
							}
							v112 = v111;
							v113 = and_r(v61, v112);
							v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v81);
							v115 = orr_r(v82, v113);
							(v99, v100, v101) = (v115, v114, v93);
							break 'b14;
						} else {
							(v99, v100, v101) = (v82, v81, v28);
							break 'b14;
						}
					}
					v102 = bic_r(v45, v99);
					v103 = any(&v102);
					if v103 {
						v117 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25, v26, v27, v28) = (v102, v117, v42, v53, v100, v99, v101);
						continue 'l1;
					} else {
						(v31, v32) = (v99, v100);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v26);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v26);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v32);
	}
}

/// `claim`, called.
pub(super) unsafe fn i9a723c37ddd13436(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v8: R<2>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 2]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v26 = and_r(v23, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 2]));
			v30 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 2]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v26, a2)); let b = bits(&v36); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `packed_get`, called.
pub(super) unsafe fn i9a867fc93e02af61(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = ib7805452aa38d351(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i5c0724b5e8f3c829(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = ib7805452aa38d351(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = i5c0724b5e8f3c829(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i7b9352c16036c091(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ib82b386834f81cf1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wave_semi_count_inner`, called.
pub(super) unsafe fn i9a8c96b25df8f231(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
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
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v168: R<4>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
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
			v116 = (((v70.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v117 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v116);
			v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v119);
			v121 = v70.wrapping_add(20u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v56, v122);
			v124 = (((v73 as u64)) as *const u32).read_unaligned();
			v125 = ia803f005e1502479(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v103, v117, v123, v120, v84, v124, 3u32);
			v127 = ceq_r(v125, splat(4294967295u32 as u32));
			v128 = and_r(v103, v127);
			v129 = orr_r(v102, v128);
			v130 = bic_r(v103, v129);
			v131 = any(&v130);
			if v131 {
				v134 = (cx.fp as u64).wrapping_add(20736);
				v135 = v70.wrapping_add(24u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v136);
				v139 = (((v70.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v139);
				v142 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = (cx.fp as u64).wrapping_add(22272);
				if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v70, v137, v140, 8u32, v142, v144);
				v147 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 48);
				core::ptr::copy((v145 as u64) as *const u8, (v134 as u64) as *mut u8, 48);
				v151 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v151);
				v154 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v154);
				v156 = (((v121 as u64)) as *const u32).read_unaligned();
				v157 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v156);
				v158 = (((v135 as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v158);
				v160 = icafbbb401f91fe91(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v130, v56, v117, v152, v155, v157, v159, v134, v120, v84, v125, 3u32, 0u64, 0u32);
				v162 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v84), splat(3u32 as u32))));
				v168 = add64(splat64(v120 as u64), cat_w(v166, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v166); stj_u32(v130, orr_r(splat(805306368u32 as u32), v160), |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ord_place`, called.
pub(super) unsafe fn i9aaeffeb3a17f775(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v96: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v8 = 0u32;
	v12 = a4.wrapping_mul(16u32);
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v12 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v12 as u32));
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v18 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v21 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v18), 1);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(splat(a3 as u32), v14), splat(v12 as u32));
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, splat(v12 as u32)), splat(a3 as u32));
	(v31, v32, v33, v34) = (v0, v14, splat(v8 as u32), v23);
	'l1: loop {
		'b6: {
			v35 = any(&v31);
			if v35 {
				v40 = clt_r(v32, v29);
				v41 = and_r(v31, v40);
				v42 = any(&v41);
				if v42 {
					'b10: {
						v46 = ceq_r(v32, v16);
						v47 = and_r(v41, v46);
						v48 = bic_r(v41, v47);
						v49 = any(&v48);
						if v49 {
							v54 = clt_r(sub_r(v29, v32), splat(a4 as u32));
							v55 = and_r(v48, v54);
							v56 = bic_r(v48, v54);
							v57 = bsl_r(v55, v29, v33);
							v59 = bsl_r(v56, add_r(v32, splat(a4 as u32)), v57);
							(v65, v66, v67) = (v48, v32, v59);
							'l9: loop {
								'b17: {
									v68 = any(&v65);
									if v68 {
										v75 = clt_r(v66, v67);
										v76 = and_r(v65, v75);
										v77 = any(&v76);
										if v77 {
											v81 = R(core::array::from_fn(|r| vshlq_u32(add_r(v66, v67).0[r], vdupq_n_s32(-1))));
											v83 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v81));
											v86 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v76, v83), 1);
											v87 = i2570bdf39a9f39b6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v76, a0, v86, v21);
											v88 = v87;
											v89 = and_r(v76, v88);
											v90 = bic_r(v76, v88);
											v92 = bsl_r(v89, add_r(v81, splat(1u32 as u32)), v66);
											v93 = bsl_r(v90, v81, v67);
											(v65, v66, v67) = (v76, v92, v93);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v72 = bsl_r(v48, add_r(v34, sub_r(v66, v32)), v34);
								(v62, v63) = (v59, v72);
								break 'b10;
							}
						} else {
							(v62, v63) = (v33, v34);
							break 'b10;
						}
					}
					if v42 {
						v96 = add_r(v32, splat(a4 as u32));
						(v31, v32, v33, v34) = (v41, v96, v62, v63);
						continue 'l1;
					} else {
						v37 = v63;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i9adaf297f7869e16(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7ae77e50cc97fce4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ifc640c69e93ce84d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `row_before`, called.
pub(super) unsafe fn i9af3ff89ec739d9d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v48: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v6);
			'l3: loop {
				'b9: {
					v32 = any(&v28);
					if v32 {
						v40 = lda_u32(add64(a0, splat64(56u64 as u64)), v28);
						v42 = clt_r(splat(v29 as u32), v40);
						v43 = and_r(v28, v42);
						v44 = any(&v43);
						if v44 {
							v48 = lda_u64(add64(a0, splat64(24u64 as u64)), v43);
							v51 = lda_u8(add64(v48, splat64(((v29 as u64)) as u64)), v43);
							v52 = v51;
							v53 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a0, a1, v52);
							v54 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v43, a2, a3, v52);
							v56 = ne64(v53, v54);
							v57 = and_r(v43, v56);
							v59 = bsl_r(v57, lt64s(v53, v54), v30);
							v60 = orr_r(v31, v57);
							v61 = bic_r(v43, v60);
							v62 = any(&v61);
							if v62 {
								v65 = v29.wrapping_add(1u32);
								(v28, v29, v30, v31) = (v61, v65, v59, v60);
								continue 'l3;
							} else {
								(v34, v35) = (v60, v59);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v1, v34);
				v37 = bsl_r(v36, splat(if false { u32::MAX } else { 0 }), v35);
				v26 = v37;
				break 'b4;
			}
		} else {
			v24 = i3f6512c673221387(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn i9b0b2647f1f58805(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i818335d0509ad25c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `member_kills`, called.
pub(super) unsafe fn i9b7962ecf7d7b283(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: i32;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i32;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
				v21 = v20;
				v22 = and_r(v0, v21);
				v23 = bic_r(v0, v21);
				v24 = any(&v22);
				if v24 {
					v30 = i8febd4246422b18b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v22, a0, a1, a3);
					v32 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v30.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
					v35 = v32;
					break 'b6;
				} else {
					v35 = splat(v7 as u32);
					break 'b6;
				}
			}
			'b9: {
				v36 = any(&v23);
				if v36 {
					v38 = i0735efc4d1c6e829(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v23, a0, a2, a3);
					v40 = bsl_r(v23, and_r(v38, splat(1)), v35);
					v43 = v40;
					break 'b9;
				} else {
					v43 = v35;
					break 'b9;
				}
			}
			v44 = cne_r(v43, R([vdupq_n_u32(0); 2]));
			v28 = v44;
			break 'b5;
		} else {
			v26 = i2b6c1aa4186d0e23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2, a3);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `consolidate_digests_inner`, called.
pub(super) unsafe fn i9b79c9ffb5aaa404(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u64;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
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
			v121 = (cx.fp as u64).wrapping_add(20992);
			v122 = (cx.fp as u64).wrapping_add(27648);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v66, v69, true);
			v124 = (cx.fp as u64).wrapping_add(65536);
			core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			core::ptr::copy((v122 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			v128 = (((v122.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v129 = (cx.fp as u64).wrapping_add(34304);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v131);
			v133 = (cx.fp as u64).wrapping_add(36352);
			i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v132, v128);
			v135 = (cx.fp as u64).wrapping_add(49152);
			core::ptr::copy((v135 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
			core::ptr::copy((v133 as u64) as *const u8, (v129 as u64) as *mut u8, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v138);
			v140 = (cx.fp as u64).wrapping_add(38656);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v52, v142);
			v144 = (cx.fp as u64).wrapping_add(46080);
			core::ptr::copy((v129 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
			v146 = (((v144 as u64)) as *const u64).read_unaligned();
			v148 = (((v146.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = (cx.fp as u64).wrapping_add(41984);
			if6ab644807f13d58(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v143, v121, v148);
			v151 = (cx.fp as u64).wrapping_add(71680);
			core::ptr::copy((v151 as u64) as *const u8, (v149 as u64) as *mut u8, 104);
			core::ptr::copy((v149 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
			ifbeceb19bb586855(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `order_seal_items_n`, called.
pub(super) unsafe fn i9bc02a7595eb272d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v8 = (cx.fp as u64).wrapping_add(12032);
		idbe5c669d93aa71b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v10 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		v13 = ((((v8.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v15);
		if v13 {
			v20 = 0u32;
			break 'b3;
		} else {
			v20 = 1u32;
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_count_inner`, called.
pub(super) unsafe fn i9bf2602a5b499003(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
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
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: u32;
	let mut v190: R<2>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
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
				v115 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words2(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v118 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v119 = i67e38734376a172c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(27136), 136);
				zrob((cx.fp as u64).wrapping_add(27136), &v103, 136);
				zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(27168), 136);
				zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(27200), 136);
				zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v103, 64);
				{ let i = words2(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(27264), 136);
				{ let i = words2(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(27268), 136);
				{ let i = words2(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v134 = i8ff185400545a801(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(33792);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v151);
						v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32))));
						v162 = add64(splat64(v137 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						{ let i = words2(v160); stj_u32(v103, v166, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v176 = v152.wrapping_add(1u32);
							if v104 {
								if ((v176 < 8u32)) {
									(v151, v152) = (v156, v176);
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
			v170 = cne_r(v134, splat(4294967295u32 as u32));
			v171 = and_r(v103, v170);
			v172 = any(&v171);
			if v172 {
				v186 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v190 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words2(v190); stj_u32(v171, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_start`, called.
#[inline]
pub(super) unsafe fn i9c4fb28211db882f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v8 = i313927204afde9dd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `ix_of`, called.
pub(super) unsafe fn i9c558ebff90ee675(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b4: {
		v1 = k;
		v13 = (cx.fp as u64).wrapping_add(6912);
		v14 = (cx.fp as u64).wrapping_add(22016);
		i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
		v16 = (cx.fp as u64).wrapping_add(67584);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v21 = (v20 as u32);
		v22 = v13.wrapping_add(232u64);
		v23 = (cx.fp as u64).wrapping_add(28928);
		i1c97078f3b865afd(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
		v25 = (cx.fp as u64).wrapping_add(69120);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 240);
		core::ptr::copy((v23 as u64) as *const u8, (v22 as u64) as *mut u8, 240);
		v28 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v22);
		v32 = (((a1.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v28)) {
			v35 = 1u32;
			'l3: loop {
				v36 = v35.wrapping_mul(2u32);
				v37 = any(&v1);
				if v37 {
					if ((v36 < v28)) {
						v35 = v36;
						continue 'l3;
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = 1u32;
			break 'b4;
		}
	}
	v40 = (cx.fp as u64).wrapping_add(36864);
	v41 = v40.wrapping_add(0u64);
	v42 = v13.wrapping_add(0u64);
	core::ptr::copy((v42 as u64) as *const u8, (v41 as u64) as *mut u8, 216);
	v44 = v40.wrapping_add(232u64);
	core::ptr::copy((v22 as u64) as *const u8, (v44 as u64) as *mut u8, 240);
	(((v40.wrapping_add(216u64) as u64)) as *mut u32).write_unaligned(v21);
	(((v40.wrapping_add(220u64) as u64)) as *mut u32).write_unaligned(v28);
	(((v40.wrapping_add(224u64) as u64)) as *mut u32).write_unaligned(v32);
	(((v40.wrapping_add(228u64) as u64)) as *mut u32).write_unaligned(v39);
	return ;
}

/// `k0_nodes`, called.
pub(super) unsafe fn i9cb1736a1eabcfef(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i9ccff51586e952cd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_slope`, called.
pub(super) unsafe fn i9cd34b62026962ad(cx: Cx, k: R<2>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<2>;
	let mut v56: i64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v42: i64;
	let mut v43: bool;
	let mut v47: u64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v60: u64;
	let mut v64: i64;
	let mut v69: i64;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: i64;
	let mut v101: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v56 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v18 = (cx.fp as u64).wrapping_add(768);
				v19 = (cx.fp as u64).wrapping_add(7424);
				(((v19 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v22 = (cx.fp as u64).wrapping_add(7432);
				(((v22 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v25 = (cx.fp as u64).wrapping_add(8192);
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v27 = (cx.fp as u64).wrapping_add(1792);
				core::ptr::copy((v25 as u64) as *const u8, (v27 as u64) as *mut u8, 16);
				(((v19 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v22 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v34 = (cx.fp as u64).wrapping_add(2304);
				core::ptr::copy((v25 as u64) as *const u8, (v34 as u64) as *mut u8, 16);
				v36 = (cx.fp as u64).wrapping_add(1280);
				ie0222959271116f8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v27, v34);
				v38 = (cx.fp as u64).wrapping_add(8704);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 16);
				core::ptr::copy((v36 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
				v42 = (((v36.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v43 = (v42 < (0i64 as i64));
				(((v19 as u64)) as *mut u64).write_unaligned(0u64);
				(((v22 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 16);
				v47 = (cx.fp as u64).wrapping_add(4096);
				core::ptr::copy((v25 as u64) as *const u8, (v47 as u64) as *mut u8, 16);
				v49 = (cx.fp as u64).wrapping_add(3584);
				ie0222959271116f8(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v47, v18);
				core::ptr::copy((v38 as u64) as *const u8, (v49 as u64) as *mut u8, 16);
				core::ptr::copy((v49 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v53 = (cx.fp as u64).wrapping_add(7936);
				core::ptr::copy((v18 as u64) as *const u8, (v53 as u64) as *mut u8, 16);
				if v43 {
					v58 = (((v19 as u64)) as *const u64).read_unaligned();
					v62 = v58;
					break 'b6;
				} else {
					v60 = (((v53 as u64)) as *const u64).read_unaligned();
					v62 = v60;
					break 'b6;
				}
			}
			'b9: {
				if v43 {
					v64 = (((v22 as u64)) as *const i64).read_unaligned();
					v69 = v64;
					break 'b9;
				} else {
					v66 = (cx.fp as u64).wrapping_add(7944);
					v67 = (((v66 as u64)) as *const i64).read_unaligned();
					v69 = v67;
					break 'b9;
				}
			}
			v70 = (cx.fp as u64).wrapping_add(9216);
			(((v70.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v62);
			(((v70.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v69);
			v75 = (cx.fp as u64).wrapping_add(3072);
			core::ptr::copy((v70 as u64) as *const u8, (v75 as u64) as *mut u8, 16);
			core::ptr::copy((v75 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
			v79 = (((v75.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v81 = (a2.wrapping_sub(1u32) as u64);
			v82 = v79.wrapping_shl(16u64 as u32);
			v85 = v79.wrapping_shr(48u64 as u32).checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v87 = (v85 | v82.wrapping_shr(32u64 as u32));
			v88 = v87.checked_div(v81).unwrap_or(0);
			v90 = v87.checked_rem(v81).unwrap_or(0).wrapping_shl(32u64 as u32);
			v93 = (v90 | ((v82 & ((4294967295u32 as u64)))));
			v94 = v88.wrapping_shl(32u64 as u32);
			v96 = (v94 | v93.checked_div(v81).unwrap_or(0));
			if v43 {
				v99 = (0u64.wrapping_sub(v96) as i64);
				v56 = v99;
				break 'b3;
			} else {
				v101 = (v96 as i64);
				v56 = v101;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i9cd85b8358879aa5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 2]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `rr_lang_name`, called.
pub(super) unsafe fn i9cf0d7b4b7a4e42e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	v3 = k;
	v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
	v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
	v18 = fla((cx.fp as u64).wrapping_add(1536), 24);
	zrob((cx.fp as u64).wrapping_add(1536), &v3, 24);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(1544), 24);
	v23 = cgt_r(a1, splat(0u32 as u32));
	v24 = and_r(v3, v23);
	v25 = bic_r(v3, v23);
	v28 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), sub_r(a1, splat(1u32 as u32))));
	v31 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v28), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), bsl_r(v25, splat(0u32 as u32), v31)), |j| (((cx.fp as u64).wrapping_add(1544)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(1548), 24);
	v37 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v37), 1);
	{ let i = words2(iota(0)); stj_u32(v3, add_r(splat(v17 as u32), v40), |j| (((cx.fp as u64).wrapping_add(1548)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(1552), 24);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1552)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(1536), &v3, 24);
	return ;
}

/// `wv_value`, called.
pub(super) unsafe fn i9d3bc8eaa89514b9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64, a3: u64, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v25: R<4>;
	let mut v23: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v44: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v42: u32;
	let mut v45: R<4>;
	'b3: {
		v1 = k;
		v15 = (a5 & 255u32);
		v17 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v19 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v17 == 255u32)) {
			v25 = splat64(a2 as u64);
			break 'b3;
		} else {
			'b6: {
				v23 = (v17 == 6u32);
				if v23 {
					v30 = v23;
					break 'b6;
				} else {
					v28 = (v15 == 255u32);
					v30 = v28;
					break 'b6;
				}
			}
			'b9: {
				if v30 {
					v44 = 0u32;
					break 'b9;
				} else {
					v33 = 4u32.wrapping_add(v15);
					v35 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(a4).wrapping_add(v33))) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = v42;
					break 'b9;
				}
			}
			v45 = i8dfe5c023adfc9dd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, v17, v44, v19);
			v25 = v45;
			break 'b3;
		}
	}
	return v25;
}

/// `probe_none`, called.
pub(super) unsafe fn i9d70fb852419add2(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v2: R<2>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	v2 = k;
	v26 = (cx.fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = (cx.fp as u64).wrapping_add(17408);
	v29 = v28.wrapping_add(0u64);
	v30 = v26.wrapping_add(0u64);
	core::ptr::copy((v30 as u64) as *const u8, (v29 as u64) as *mut u8, 176);
	(((v28.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v28.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v28.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v28.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v28.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v28.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v28.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v28.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v28.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v28.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

