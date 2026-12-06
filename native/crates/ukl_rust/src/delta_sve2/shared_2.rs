//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i03ebd560ef6a1337(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic7605b13d9bd3c8f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0429a5532b7010a9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: R<2>, a6: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: bool;
	let mut v39: bool;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v58: R<2>;
	let mut v49: R<4>;
	let mut v190: u64;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v125: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v150: R<4>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	'b3: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(256u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = (fp as u64).wrapping_add(13824);
		core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
		v30 = (fp as u64).wrapping_add(13876);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 2u32);
		if v32 {
			v34 = (fp as u64).wrapping_add(13868);
			v35 = (((v34 as u64)) as *const u32).read_unaligned();
			v36 = (v35 == 1u32);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v32;
			break 'b3;
		}
	}
	'b6: {
		if v39 {
			v41 = (fp as u64).wrapping_add(13864);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (v42 != 0u32);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v39;
			break 'b6;
		}
	}
	'b9: {
		if v46 {
			v58 = splat(a6 as u32);
			break 'b9;
		} else {
			v49 = fla((fp as u64).wrapping_add(10752), 4);
			v190 = (fp as u64).wrapping_add(10752);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v51 = i981cd4b9317335de(cx, fp.wrapping_add(13824), v3, splat64(a0 as u64), a1, a2, v190);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				v60 = (fp as u64).wrapping_add(19456);
				core::ptr::copy((v27 as u64) as *const u8, (v60 as u64) as *mut u8, 56);
				v62 = (((v60 as u64)) as *const u64).read_unaligned();
				v63 = (fp as u64).wrapping_add(19488);
				v64 = (((v63 as u64)) as *const u32).read_unaligned();
				v65 = add_r(splat(v64 as u32), a2);
				v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v62 as u64))) as *const u32, v65.0[r], v55.0[r]); r += 1; } R(_o) };
				v70 = ib095e4b410ba869d(cx, fp.wrapping_add(22016), v55, a0, v69);
				v72 = lda_u32(add64(v70, splat64(344u64 as u64)), v55);
				v73 = sub_r(v72, splat(1u32 as u32));
				v74 = ib5638b3030290b67(cx, fp.wrapping_add(13824), v55, a0);
				v77 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v55, v51), 1);
				(v80, v81, v82, v83, v84) = (v55, v77, v54, splat(a6 as u32), splat(a6 as u32));
				'l12: loop {
					'b17: {
						v85 = any(&v80);
						if v85 {
							v94 = cne_r(v81, splat(0u32 as u32));
							v95 = and_r(v80, v94);
							v96 = any(&v95);
							if v96 {
								'b22: {
									v99 = sub_r(v81, splat(1u32 as u32));
									v100 = ifb54c7d1c5c79263(cx, fp.wrapping_add(13824), v95, splat64(a0 as u64), a1, v70, v99);
									v101 = v100;
									v102 = and_r(v95, v101);
									v103 = any(&v102);
									if v103 {
										if ((v74 != 0u64)) {
											{ let b = bits(&v102); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v74.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v110 = lda_u64(add64(v70, splat64(600u64 as u64)), v95);
									v111 = mul_r(splat(4u32 as u32), v99);
									v116 = lda_u32(add64(v70, add64(v110, cat_w(v111, R([vdupq_n_u32(0); 2])))), v95);
									v118 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v116.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v119 = and_r(v95, v118);
									v120 = bic_r(v95, v119);
									v121 = bic_r(v120, v82);
									v122 = any(&v121);
									if v122 {
										'b28: {
											core::ptr::copy((v27 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
											v129 = (((v30 as u64)) as *const u32).read_unaligned();
											v130 = (v129 == 4u32);
											if v130 {
												v139 = (fp as u64).wrapping_add(13868);
												v140 = (((v139 as u64)) as *const u32).read_unaligned();
												v142 = bsl_r(v121, splat(if ((v140 == 1u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
												v145 = v142;
												break 'b28;
											} else {
												v145 = splat(if v130 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v146 = v145;
											v147 = and_r(v121, v146);
											v148 = any(&v147);
											if v148 {
												v150 = i76a67fe81132699f(cx, fp.wrapping_add(13824), v147, v70, v99, v73);
												v153 = bsl_r(v147, lt64s(splat64(((v26 as i64)) as u64), v150), v145);
												v156 = v153;
												break 'b33;
											} else {
												v156 = v145;
												break 'b33;
											}
										}
										v157 = v156;
										v158 = and_r(v121, v157);
										v159 = orr_r(v119, v158);
										v160 = bic_r(v121, v159);
										v161 = bic_r(v160, v82);
										v162 = any(&v161);
										if v162 {
											v164 = i4949f533b79ef426(cx, fp.wrapping_add(13824), v161, splat64(a0 as u64), a1, v70, v99);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 2]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v82);
											v171 = any(&v170);
											if v171 {
												v175 = i72de91c4b04dbb05(cx, fp.wrapping_add(13824), v170, splat64(a0 as u64), a1, orr_r(v99, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v83);
												v176 = bsl_r(v170, v175, v83);
												if a3 {
													v179 = bsl_r(v170, v175, v84);
													v180 = orr_r(v82, v170);
													(v133, v134, v135) = (v180, v176, v179);
													break 'b27;
												} else {
													(v133, v134, v135) = (v82, v176, v84);
													break 'b27;
												}
											} else {
												(v133, v134, v135) = (v82, v83, v84);
												break 'b27;
											}
										} else {
											(v133, v134, v135) = (v82, v83, v84);
											break 'b27;
										}
									} else {
										(v133, v134, v135) = (v82, v83, v84);
										break 'b27;
									}
								}
								v136 = bic_r(v95, v133);
								v137 = any(&v136);
								if v137 {
									v183 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v184 = add_r(v183, v111);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v136, v184), 1);
									(v80, v81, v82, v83, v84) = (v136, v187, v133, v134, v135);
									continue 'l12;
								} else {
									(v87, v88, v89) = (v133, v134, v135);
									break 'b17;
								}
							} else {
								(v87, v88, v89) = (v82, v83, v84);
								break 'b17;
							}
						} else {
							(v87, v88, v89) = (v82, v83, v84);
							break 'b17;
						}
					}
					v90 = bic_r(v55, v87);
					v91 = bsl_r(v90, v88, v89);
					v58 = v91;
					break 'b9;
				}
			} else {
				v58 = splat(a6 as u32);
				break 'b9;
			}
		}
	}
	return v58;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0465900a1f701142(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	icf232c2f99874105(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i046627a612a3623e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i635b5bab2efd9e47(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0471aca894593cd1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i99af924929b11657(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i04a43c4a627ffec8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v25: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = if759477829c8a117(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i37095b1c0b0ad295(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i676d9edddcccd1d6(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i04dc3976ac7fd46e(cx: &Cx, fp: *mut u8, k: R<2>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `src_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i04dca891f5788662(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<2>;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v63: u32;
	let mut v85: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v113: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v135: u32;
	let mut v138: u32;
	v5 = k;
	v28 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v28 as u64) as *mut u8, 176);
	v31 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v32 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v5, a0, v31);
	v33 = v32.wrapping_add(432u64);
	if a3 {
		'b7: {
			v36 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v37 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v5, a0, v36);
			v38 = v37.wrapping_add(344u64);
			v39 = (((a2 as u64)) as *const u32).read_unaligned();
			v41 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v43 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v41 < v43)) {
				v63 = v41;
				break 'b7;
			} else {
				v63 = v43;
				break 'b7;
			}
		}
		v64 = fla((fp as u64).wrapping_add(19968), 216);
		v65 = add64(v64, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 216), [(v28.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(v37 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v33 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v39 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v63 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v46 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v46 as u64) as *mut u8, 20);
			v48 = (((v46 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(13316);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(13320);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v53 = (((v46 as u64)) as *const u32).read_unaligned();
			v54 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v5, a0, v53);
			v55 = (((v46 as u64)) as *const u32).read_unaligned();
			v56 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v5, a0, v55);
			v58 = (((v56.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v58 == 810440018u32)) {
				v85 = 344u32;
				break 'b8;
			} else {
				v85 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v87 = v54.wrapping_add(((v85 as u64)));
			v88 = (((v46 as u64)) as *const u32).read_unaligned();
			v89 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v89)) {
				(v92, v93, v94) = (splat(v88 as u32), splat(0u32 as u32), 0u32);
				'l11: loop {
					v95 = fla((fp as u64).wrapping_add(14592), 80);
					v96 = fla((fp as u64).wrapping_add(17152), 80);
					ib8f1e233fd8b0629(cx, fp.wrapping_add(27136), v5, a0, v92);
					v98 = fla((fp as u64).wrapping_add(35840), 80);
					cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(35840), &v5, 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(17152), &v5, 80);
					v102 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v104 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v106 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v107 = sub_r(v104, v102);
					v108 = i84abe53036b4510b(cx, fp.wrapping_add(27136), v5, v95);
					v110 = add_r(v93, add_r(v107, v108));
					v111 = any(&v5);
					if v111 {
						v135 = v94.wrapping_add(1u32);
						if v111 {
							v138 = (((v49 as u64)) as *const u32).read_unaligned();
							if ((v135 < v138)) {
								(v92, v93, v94) = (v106, v110, v135);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = splat(0u32 as u32);
				break 'b12;
			}
		}
		v114 = fla((fp as u64).wrapping_add(19968), 216);
		v115 = add64(v114, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 216), [(v28.wrapping_add(0u64) as u64); 8], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v33 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v87 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v48 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v50 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v52 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, v113, |j| (((fp as u64).wrapping_add(19968).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0507676c69f9ccc8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i575cdd8185f5810b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sw_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i056812388f808bfe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v120: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v127: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: u32;
	let mut v167: u64;
	'b3: {
		v7 = k;
		v52 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v55 = (fp as u64).wrapping_add(17664);
		ibe55576298da7a80(cx, fp.wrapping_add(29696), v7, a1);
		v57 = (fp as u64).wrapping_add(45568);
		core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 216);
		v60 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = v60.wrapping_add(v62).wrapping_mul(a2);
		v67 = (!63u32);
		v69 = ((383u32 & v67)).wrapping_add(4194304u32);
		v72 = v52.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v76 = (v69.wrapping_add(8u32.wrapping_mul(v52)).wrapping_add(63u32) & v67);
		v81 = (v76.wrapping_add(8u32.wrapping_mul(v72.wrapping_add(1u32))).wrapping_add(63u32) & v67);
		v88 = (v81.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v52.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v67);
		v92 = (v88.wrapping_add(8u32.wrapping_mul(v66)).wrapping_add(63u32) & v67);
		v93 = 4u32.wrapping_mul(v66);
		v96 = (v92.wrapping_add(v93).wrapping_add(63u32) & v67);
		v99 = (v96.wrapping_add(v93).wrapping_add(63u32) & v67);
		v101 = (((v54.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (((v54.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v104 = a2.wrapping_add(128u32);
		v106 = v104.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v107 = v104.checked_div(128u32).unwrap_or(0);
		v108 = (v103 == 2u32);
		if v108 {
			v112 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v115 = v112;
			break 'b3;
		} else {
			v115 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v103 == 0u32)) {
			v122 = 0u32;
			break 'b6;
		} else {
			v120 = v101.wrapping_add(2u32.wrapping_mul(v62));
			v122 = v120;
			break 'b6;
		}
	}
	'b9: {
		if v108 {
			v125 = 2u32.wrapping_mul(v101).wrapping_mul(v115);
			v131 = v125;
			break 'b9;
		} else {
			v127 = 4u32.wrapping_mul(v101);
			v129 = v127.wrapping_add(6u32.wrapping_mul(v64));
			v131 = v129;
			break 'b9;
		}
	}
	v136 = (v99.wrapping_add(384u32.wrapping_mul(v122).wrapping_mul(v106)).wrapping_add(63u32) & v67);
	v141 = (v136.wrapping_add(768u32.wrapping_mul(v122).wrapping_mul(v115)).wrapping_add(63u32) & v67);
	v146 = (v141.wrapping_add(128u32.wrapping_mul(v64).wrapping_mul(v107)).wrapping_add(63u32) & v67);
	v150 = (v146.wrapping_add(256u32.wrapping_mul(v64)).wrapping_add(63u32) & v67);
	v151 = 4u32.wrapping_mul(v62);
	v156 = (v150.wrapping_add(v151.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v67);
	v161 = (v156.wrapping_add(8u32.wrapping_mul(v62).wrapping_mul(a2)).wrapping_add(63u32) & v67);
	v162 = v161.wrapping_add(64u32);
	v166 = (v162.wrapping_add(32u32.wrapping_mul(v131)).wrapping_add(63u32) & v67);
	v167 = (fp as u64).wrapping_add(26112);
	(((v167.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v167.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v69);
	(((v167.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v76);
	(((v167.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v81);
	(((v167.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v88);
	(((v167.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v92);
	(((v167.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v96);
	(((v167.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v166);
	(((v167.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v99);
	(((v167.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v136);
	(((v167.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v141);
	(((v167.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v146);
	(((v167.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v150);
	(((v167.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v156);
	(((v167.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v161);
	(((v167.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v167.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v101);
	(((v167.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v103);
	(((v167.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v167.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v167.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	(((v167.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v106);
	(((v167.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v167.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v115);
	(((v167.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v122);
	return ;
}

/// `wv_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i05c7ea0a4247d746(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<2>;
	let mut v17: R<2>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i9ddca76cc7c9d672(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = i92fc8fef8db3a991(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `src_written`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0609c880218cee56(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> bool {
	let mut v6: R<2>;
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
		v18 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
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

/// `clif_f16_end_stated`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i060f318a0c01baff(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	v0 = k;
	v6 = i56d4affbef6be48a(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v7 = iff925b337920716a(cx, fp.wrapping_add(3072), v0, a0, a1, a2, 2u32, a3);
	return v6.wrapping_add(((v7 as u32)));
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i061a0e940202475a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic8c276d57c7b5301(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i061cfc3c7b1ac06c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (fp as u64).wrapping_add(3072);
		v8 = (fp as u64).wrapping_add(11008);
		i46c5b09797158e06(cx, fp.wrapping_add(25600), v1, a0, 32u32);
		v10 = (fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = i5084e22cba87e612(cx, fp.wrapping_add(25600), v1, v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (fp as u64).wrapping_add(19200);
				v21 = (fp as u64).wrapping_add(21248);
				i4c65d47ae3bd3385(cx, fp.wrapping_add(25600), v1, v7, a1);
				v23 = (fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
					return ;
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
	v31 = (fp as u64).wrapping_add(19200);
	i95ba281f3006f36c(cx, fp.wrapping_add(25600), v1, v7);
	v33 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (fp as u64).wrapping_add(23552);
	core::ptr::copy((v31 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `sk_clear`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i061db52e395751ce(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v2: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `chains_finish_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i0650e873f422aaae(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<2>;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: u32;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v182: u32;
	let mut v186: u32;
	let mut v187: bool;
	let mut v238: bool;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: bool;
	let mut v290: bool;
	let mut v203: u32;
	let mut v207: u32;
	let mut v208: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v258: u32;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v226: bool;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v310: u32;
	let mut v312: bool;
	let mut v340: bool;
	let mut v231: R<2>;
	let mut v233: u32;
	let mut v277: u32;
	let mut v315: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v349: u32;
	let mut v353: u32;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v380: bool;
	let mut v285: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: u32;
	let mut v398: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v335: u32;
	let mut v370: u32;
	let mut v415: bool;
	let mut v426: R<2>;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v554: R<2>;
	let mut v555: u32;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v433: bool;
	let mut v423: R<2>;
	let mut v424: bool;
	let mut v568: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: bool;
	let mut v543: u32;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: bool;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v446: u32;
	let mut v450: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v464: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: u32;
	let mut v585: u32;
	let mut v588: u32;
	let mut v592: u32;
	let mut v596: u32;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: bool;
	let mut v604: R<2>;
	let mut v605: u64;
	let mut v607: u32;
	let mut v608: u64;
	let mut v610: u64;
	let mut v612: i64;
	let mut v613: i32;
	let mut v615: u32;
	let mut v618: i64;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v924: u64;
	let mut v925: u32;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v643: bool;
	let mut v657: R<2>;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v966: u64;
	let mut v968: u32;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: bool;
	let mut v540: u32;
	let mut v491: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v667: bool;
	let mut v654: R<2>;
	let mut v655: bool;
	let mut v499: bool;
	let mut v502: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: bool;
	let mut v921: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v521: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v675: u32;
	let mut v680: u32;
	let mut v684: u32;
	let mut v685: u32;
	let mut v689: u32;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v703: u32;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v709: u32;
	let mut v533: bool;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v538: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: bool;
	let mut v731: u64;
	let mut v732: u32;
	let mut v735: R<2>;
	let mut v736: u32;
	let mut v737: R<2>;
	let mut v918: u32;
	let mut v738: bool;
	let mut v766: bool;
	let mut v740: R<2>;
	let mut v770: R<2>;
	let mut v773: R<2>;
	let mut v741: R<2>;
	let mut v746: R<2>;
	let mut v747: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v755: u64;
	let mut v756: u32;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: u32;
	let mut v761: R<2>;
	let mut v762: u32;
	let mut v764: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v802: R<2>;
	let mut v804: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v778: bool;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v883: R<2>;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v825: bool;
	let mut v786: u32;
	let mut v788: R<2>;
	let mut v791: R<2>;
	let mut v884: bool;
	let mut v830: u32;
	let mut v831: u32;
	let mut v832: bool;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: bool;
	let mut v838: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: bool;
	let mut v886: R<2>;
	let mut v844: bool;
	let mut v845: R<2>;
	let mut v848: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v798: u32;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: bool;
	let mut v849: R<2>;
	let mut v852: R<2>;
	let mut v854: R<2>;
	let mut v860: R<2>;
	let mut v907: u32;
	let mut v910: R<2>;
	let mut v912: R<4>;
	let mut v913: R<2>;
	let mut v861: bool;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(44544), v27);
	v91 = (fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = ia215259217eebe44(cx, fp.wrapping_add(44544), v27, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = i6506bd37c82c5674(cx, fp.wrapping_add(44544), v27, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v114 = v113.wrapping_add(360u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v27, v135);
			v137 = bic_r(v27, v136);
			v138 = any(&v137);
			if v138 {
				v141 = cne_r(v128, splat(0u32 as u32));
				v142 = and_r(v137, v141);
				v143 = orr_r(v136, v142);
				v144 = bic_r(v137, v143);
				v145 = any(&v144);
				if v145 {
					v148 = (fp as u64).wrapping_add(26880);
					i42a04ba904ef2a7c(cx, fp.wrapping_add(44544), v144, v88, v105);
					v150 = (fp as u64).wrapping_add(59392);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = ic615d51c72033cfa(cx, fp.wrapping_add(44544), v144, v88, v155);
					v157 = i11b996a8baa4ff58(cx, fp.wrapping_add(44544), v144, v88, v105);
					v159 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(504u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					(v164, v165) = (v144, 0u32);
					'l12: loop {
						'b17: {
							v166 = any(&v164);
							if v166 {
								v169 = splat(if ((v165 < v157)) { u32::MAX } else { 0 });
								v170 = and_r(v164, v169);
								v171 = any(&v170);
								if v171 {
									'b22: {
										v175 = 2784u32.wrapping_add(16u32.wrapping_mul(v165));
										v178 = (((v156.wrapping_add(((v175 as u64))) as u64)) as *const u32).read_unaligned();
										v182 = (((v156.wrapping_add(((v175.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v186 = (((v156.wrapping_add(((v175.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (v186 == 0u32);
										if v187 {
											v191 = bsl_r(v170, splat(if ((v182 > 0u32)) { u32::MAX } else { 0 }), splat(if v187 { u32::MAX } else { 0 }));
											v194 = v191;
											break 'b22;
										} else {
											v194 = splat(if v187 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v195 = v194;
										v196 = and_r(v170, v195);
										v197 = any(&v196);
										if v197 {
											'b39: {
												v203 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v178)) as u64))) as u64)) as *const u32).read_unaligned();
												v207 = (((v156.wrapping_add(((v203.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (v207 != 0u32);
												v209 = splat(if v208 { u32::MAX } else { 0 });
												v210 = and_r(v196, v209);
												v211 = any(&v210);
												if v211 {
													v226 = ia0b503ca5bd77804(cx, fp.wrapping_add(44544), v210, v156, v203);
													v227 = bsl_r(v210, splat(if v226 { u32::MAX } else { 0 }), splat(if v208 { u32::MAX } else { 0 }));
													v230 = v227;
													break 'b39;
												} else {
													v230 = splat(if v208 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v231 = bsl_r(v196, v230, splat(if false { u32::MAX } else { 0 }));
											v214 = v231;
											break 'b34;
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v217 = v156.wrapping_add(((v175.wrapping_add(8u32) as u64)));
									v218 = v214;
									v219 = bic_r(v170, v218);
									v221 = (words2(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[first(&v170) & 7] as u32);
									(((v217 as u64)) as *mut u32).write_unaligned(v221);
									v223 = bic_r(v170, v143);
									v224 = any(&v223);
									if v224 {
										v233 = v165.wrapping_add(1u32);
										(v164, v165) = (v223, v233);
										continue 'l12;
									} else {
										(v236, v237) = (v144, 0u32);
										break 'b17;
									}
								} else {
									(v236, v237) = (v144, 0u32);
									break 'b17;
								}
							} else {
								(v236, v237) = (v144, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v238 = any(&v236);
								if v238 {
									v241 = splat(if ((v237 < v157)) { u32::MAX } else { 0 });
									v242 = and_r(v236, v241);
									v243 = any(&v242);
									if v243 {
										'b35: {
											v247 = 2784u32.wrapping_add(16u32.wrapping_mul(v237));
											v250 = v156.wrapping_add(((v247.wrapping_add(8u32) as u64)));
											v251 = (((v250 as u64)) as *const u32).read_unaligned();
											v253 = (((v251 & 1u32)) != 0u32);
											if v253 {
												v258 = (((v156.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
												v263 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v258)) as u64))) as u64)) as *const u32).read_unaligned();
												v267 = (((v156.wrapping_add(((v263.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = iead967f395f65526(cx, fp.wrapping_add(46592), v242, v156, v157, v159, v267, v267);
												v269 = bsl_r(v242, splat(if v268 { u32::MAX } else { 0 }), splat(if v253 { u32::MAX } else { 0 }));
												v272 = v269;
												break 'b35;
											} else {
												v272 = splat(if v253 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v273 = v272;
											v274 = and_r(v242, v273);
											v275 = any(&v274);
											if v275 {
												v277 = (((v250 as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v282 = bic_r(v242, v143);
										v283 = any(&v282);
										if v283 {
											v285 = v237.wrapping_add(1u32);
											(v236, v237) = (v282, v285);
											continue 'l17;
										} else {
											(v288, v289) = (v144, 0u32);
											break 'b25;
										}
									} else {
										(v288, v289) = (v144, 0u32);
										break 'b25;
									}
								} else {
									(v288, v289) = (v144, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v290 = any(&v288);
									if v290 {
										v293 = splat(if ((v289 < v157)) { u32::MAX } else { 0 });
										v294 = and_r(v288, v293);
										v295 = any(&v294);
										if v295 {
											'b49: {
												v299 = 2784u32.wrapping_add(16u32.wrapping_mul(v289));
												v303 = (((v156.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v304 = (v303 == 0u32);
												v305 = splat(if v304 { u32::MAX } else { 0 });
												v306 = and_r(v294, v305);
												v310 = (((base_on(&v306, (v156.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v312 = (v304 & ((v310 > 0u32)));
												if v312 {
													v315 = i139f53d07ee1c1c1(cx, fp.wrapping_add(44544), v294, v156, v157, v159, v289);
													v316 = bsl_r(v294, splat(if v315 { u32::MAX } else { 0 }), splat(if v312 { u32::MAX } else { 0 }));
													v319 = v316;
													break 'b49;
												} else {
													v319 = splat(if v312 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v320 = v319;
												v321 = and_r(v294, v320);
												v322 = any(&v321);
												if v322 {
													v326 = v156.wrapping_add(((v299.wrapping_add(8u32) as u64)));
													v327 = (((v326 as u64)) as *const u32).read_unaligned();
													(((v326 as u64)) as *mut u32).write_unaligned(((v327 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v332 = bic_r(v294, v143);
											v333 = any(&v332);
											if v333 {
												v335 = v289.wrapping_add(1u32);
												(v288, v289) = (v332, v335);
												continue 'l25;
											} else {
												(v338, v339) = (v144, 0u32);
												break 'b38;
											}
										} else {
											(v338, v339) = (v144, 0u32);
											break 'b38;
										}
									} else {
										(v338, v339) = (v144, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v340 = any(&v338);
										if v340 {
											v343 = splat(if ((v339 < v157)) { u32::MAX } else { 0 });
											v344 = and_r(v338, v343);
											v345 = any(&v344);
											if v345 {
												'b62: {
													v349 = 2784u32.wrapping_add(16u32.wrapping_mul(v339));
													v353 = (((v156.wrapping_add(((v349.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v356 = splat(if ((((v353 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v357 = and_r(v344, v356);
													v358 = any(&v357);
													if v358 {
														(((v156.wrapping_add(((v349.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v367 = bic_r(v344, v143);
												v368 = any(&v367);
												if v368 {
													v370 = v339.wrapping_add(1u32);
													(v338, v339) = (v367, v370);
													continue 'l38;
												} else {
													(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v373, v374, v375, v376, v377, v378, v379) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v380 = any(&v373);
											if v380 {
												v389 = splat(if ((v374 < v157)) { u32::MAX } else { 0 });
												v390 = and_r(v373, v389);
												v391 = any(&v390);
												if v391 {
													'b75: {
														v395 = 2784u32.wrapping_add(16u32.wrapping_mul(v374));
														v398 = (((v156.wrapping_add(((v395 as u64))) as u64)) as *const u32).read_unaligned();
														v402 = (((v156.wrapping_add(((v395.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v406 = (((v156.wrapping_add(((v395.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v408 = splat(if ((v406 != 0u32)) { u32::MAX } else { 0 });
														v409 = and_r(v390, v408);
														v410 = bic_r(v390, v409);
														v411 = bic_r(v410, v143);
														v412 = any(&v411);
														if v412 {
															v415 = i452a6225912f6590(cx, fp.wrapping_add(44544), v411, v156, v157, v159, v374);
															(v426, v427, v428, v429, v430, v431, v432) = (v411, 0u32, v375, v376, v377, v378, v379);
															'l74: loop {
																v433 = any(&v426);
																if v433 {
																	v436 = splat(if ((v427 < v402)) { u32::MAX } else { 0 });
																	v437 = and_r(v426, v436);
																	v438 = any(&v437);
																	if v438 {
																		'b100: {
																			'b96: {
																				v446 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v398.wrapping_add(v427))) as u64))) as u64)) as *const u32).read_unaligned();
																				v450 = (((v156.wrapping_add(((v446.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v452 = splat(if ((v450 == 0u32)) { u32::MAX } else { 0 });
																				v453 = and_r(v437, v452);
																				v454 = bic_r(v437, v453);
																				v456 = splat(if ((v450 == 2u32)) { u32::MAX } else { 0 });
																				v457 = and_r(v454, v456);
																				v458 = bsl_r(v457, splat(3u32 as u32), splat(0u32 as u32));
																				v459 = orr_r(v453, v457);
																				v460 = bic_r(v454, v459);
																				v464 = (((base_on(&v460, (v156.wrapping_add(((v446.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v466 = splat(if ((v464 == 4294967295u32)) { u32::MAX } else { 0 });
																				v467 = bic_r(v460, v466);
																				v470 = (words2(bsl_r(v460, bsl_r(v467, splat(2u32 as u32), splat(1u32 as u32)), v458))[first(&v437) & 7] as u32);
																				if v415 {
																					if ((v470 == 3u32)) {
																						(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v438 {
																				'b114: {
																					if ((v470 == 0u32)) {
																						v491 = bsl_r(v437, add_r(v428, splat(1u32 as u32)), v428);
																						(v495, v496, v497, v498) = (v491, v429, v430, v431);
																						break 'b114;
																					} else {
																						if ((v470 == 1u32)) {
																							v502 = bsl_r(v437, add_r(v429, splat(1u32 as u32)), v429);
																							(v495, v496, v497, v498) = (v428, v502, v430, v431);
																							break 'b114;
																						} else {
																							if ((v470 == 2u32)) {
																								v507 = bsl_r(v437, add_r(v430, splat(1u32 as u32)), v430);
																								(v495, v496, v497, v498) = (v428, v429, v507, v431);
																								break 'b114;
																							} else {
																								v510 = bsl_r(v437, add_r(v431, splat(1u32 as u32)), v431);
																								(v495, v496, v497, v498) = (v428, v429, v430, v510);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v499 = (v470 == 2u32);
																					if v499 {
																						'b132: {
																							v516 = (((v156.wrapping_add(((v446.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v520 = (((v156.wrapping_add(((v446.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (v516 == v520);
																							v522 = splat(if v521 { u32::MAX } else { 0 });
																							v523 = bic_r(v437, v522);
																							v524 = any(&v523);
																							if v524 {
																								v533 = iead967f395f65526(cx, fp.wrapping_add(46592), v523, v156, v157, v159, v516, v520);
																								v534 = bsl_r(v523, splat(if v533 { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																								v537 = v534;
																								break 'b132;
																							} else {
																								v537 = splat(if v521 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v538 = bsl_r(v437, v537, splat(if v499 { u32::MAX } else { 0 }));
																						v527 = v538;
																						break 'b129;
																					} else {
																						v527 = splat(if v499 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v528 = v527;
																				v529 = and_r(v437, v528);
																				v531 = bsl_r(v529, add_r(v432, splat(1u32 as u32)), v432);
																				(v479, v480, v481, v482, v483) = (v495, v496, v497, v498, v531);
																				break 'b100;
																			} else {
																				(v479, v480, v481, v482, v483) = (v428, v429, v430, v431, v432);
																				break 'b100;
																			}
																		}
																		v484 = bic_r(v437, v143);
																		v485 = any(&v484);
																		if v485 {
																			v540 = v427.wrapping_add(1u32);
																			(v426, v427, v428, v429, v430, v431, v432) = (v484, v540, v479, v480, v481, v482, v483);
																			continue 'l74;
																		} else {
																			(v418, v419, v420, v421, v422) = (v479, v480, v481, v482, v483);
																			break 'b75;
																		}
																	} else {
																		(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																		break 'b75;
																	}
																} else {
																	(v418, v419, v420, v421, v422) = (v428, v429, v430, v431, v432);
																	break 'b75;
																}
															}
														} else {
															(v418, v419, v420, v421, v422) = (v375, v376, v377, v378, v379);
															break 'b75;
														}
													}
													v423 = bic_r(v390, v143);
													v424 = any(&v423);
													if v424 {
														v543 = v374.wrapping_add(1u32);
														(v373, v374, v375, v376, v377, v378, v379) = (v423, v543, v418, v419, v420, v421, v422);
														continue 'l52;
													} else {
														(v382, v383, v384, v385, v386) = (v418, v419, v420, v422, v421);
														break 'b65;
													}
												} else {
													(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
													break 'b65;
												}
											} else {
												(v382, v383, v384, v385, v386) = (v375, v376, v377, v379, v378);
												break 'b65;
											}
										}
										if v145 {
											v547 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v382));
											v549 = add_r(v547, mul_r(splat(4u32 as u32), v383));
											v551 = add_r(v549, mul_r(splat(4u32 as u32), v384));
											(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v144, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v385, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v568 = any(&v554);
													if v568 {
														v579 = splat(if ((v555 < v157)) { u32::MAX } else { 0 });
														v580 = and_r(v554, v579);
														v581 = any(&v580);
														if v581 {
															'b97: {
																v585 = 2784u32.wrapping_add(16u32.wrapping_mul(v555));
																v588 = (((v156.wrapping_add(((v585 as u64))) as u64)) as *const u32).read_unaligned();
																v592 = (((v156.wrapping_add(((v585.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v596 = (((v156.wrapping_add(((v585.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v598 = splat(if ((v596 != 0u32)) { u32::MAX } else { 0 });
																v599 = and_r(v580, v598);
																v600 = any(&v599);
																if v600 {
																	v604 = bsl_r(v599, add_r(v556, splat(1u32 as u32)), v556);
																	v605 = (fp as u64).wrapping_add(44544);
																	core::ptr::copy((v88 as u64) as *const u8, (v605 as u64) as *mut u8, 176);
																	v607 = i22ea2bf9bf97d6b9(cx, fp.wrapping_add(54272), v599, v605, v153, v555);
																	v608 = (fp as u64).wrapping_add(50944);
																	ib0b879522bbc598d(cx, fp.wrapping_add(54272), v599, v605, v607);
																	v610 = (fp as u64).wrapping_add(62976);
																	core::ptr::copy((v610 as u64) as *const u8, (v608 as u64) as *mut u8, 80);
																	v612 = i42c09bdb7f0b0600(cx, fp.wrapping_add(54272), v599, v608, v555, 0u32);
																	v613 = (v612 as i32);
																	core::ptr::copy((v88 as u64) as *const u8, (v605 as u64) as *mut u8, 176);
																	v615 = i22ea2bf9bf97d6b9(cx, fp.wrapping_add(54272), v599, v605, v153, v555);
																	ib0b879522bbc598d(cx, fp.wrapping_add(54272), v599, v605, v615);
																	core::ptr::copy((v610 as u64) as *const u8, (v608 as u64) as *mut u8, 80);
																	v618 = i42c09bdb7f0b0600(cx, fp.wrapping_add(54272), v599, v608, v555, 1u32);
																	v619 = (v618 as u32);
																	v620 = ceq_r(v557, splat(0u32 as u32));
																	v622 = orr_r(v620, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(splat(v613 as u32).0[r]), vreinterpretq_s32_u32(v558.0[r])); r += 1; } R(_o) }));
																	v623 = ceq_r(splat(v613 as u32), v558);
																	v627 = orr_r(v622, and_r(v623, clt_r(splat(v619 as u32), v559)));
																	v628 = and_r(v599, v627);
																	v629 = bsl_r(v628, splat(v613 as u32), v558);
																	v630 = bsl_r(v628, splat(v619 as u32), v559);
																	v631 = bsl_r(v628, splat(v596 as u32), v557);
																	(v634, v635, v636, v637, v638) = (v599, v604, v631, v629, v630);
																	break 'b97;
																} else {
																	(v634, v635, v636, v637, v638) = (v58, v556, v557, v558, v559);
																	break 'b97;
																}
															}
															'b111: {
																v639 = bic_r(v580, v634);
																v640 = bic_r(v639, v143);
																v641 = any(&v640);
																if v641 {
																	v643 = i452a6225912f6590(cx, fp.wrapping_add(44544), v640, v156, v157, v159, v555);
																	(v657, v658, v659, v660, v661, v662, v663, v664, v665, v666) = (v640, 0u32, v560, v561, v562, v563, v564, v565, v566, v567);
																	'l110: loop {
																		v667 = any(&v657);
																		if v667 {
																			v670 = splat(if ((v658 < v592)) { u32::MAX } else { 0 });
																			v671 = and_r(v657, v670);
																			v672 = any(&v671);
																			if v672 {
																				'b136: {
																					'b135: {
																						v675 = v588.wrapping_add(v658);
																						v680 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v675)) as u64))) as u64)) as *const u32).read_unaligned();
																						v684 = (((v156.wrapping_add(((v680.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v685 = v680.wrapping_add(48u32);
																						v689 = (((v156.wrapping_add(((v680.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v691 = splat(if ((v689 == 0u32)) { u32::MAX } else { 0 });
																						v692 = and_r(v671, v691);
																						v693 = bic_r(v671, v692);
																						v695 = splat(if ((v689 == 2u32)) { u32::MAX } else { 0 });
																						v696 = and_r(v693, v695);
																						v697 = bsl_r(v696, splat(3u32 as u32), splat(0u32 as u32));
																						v698 = orr_r(v692, v696);
																						v699 = bic_r(v693, v698);
																						v703 = (((base_on(&v699, (v156.wrapping_add(((v680.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v705 = splat(if ((v703 == 4294967295u32)) { u32::MAX } else { 0 });
																						v706 = bic_r(v699, v705);
																						v709 = (words2(bsl_r(v699, bsl_r(v706, splat(2u32 as u32), splat(1u32 as u32)), v697))[first(&v671) & 7] as u32);
																						if v643 {
																							if ((v709 == 3u32)) {
																								(v718, v719, v720, v721, v722, v723, v724, v725) = (v659, v660, v661, v662, v663, v664, v665, v666);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v672 {
																						v731 = v156.wrapping_add(((v680.wrapping_add(8u32) as u64)));
																						v732 = (((v731 as u64)) as *const u32).read_unaligned();
																						(v735, v736, v737) = (v671, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v738 = any(&v735);
																								if v738 {
																									'b147: {
																										v766 = (v736 < 8u32);
																										if v766 {
																											v770 = bsl_r(v735, ceq_r(v737, splat(4294967295u32 as u32)), splat(if v766 { u32::MAX } else { 0 }));
																											v773 = v770;
																											break 'b147;
																										} else {
																											v773 = splat(if v766 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v774 = v773;
																									v775 = and_r(v735, v774);
																									v776 = any(&v775);
																									if v776 {
																										'b160: {
																											v778 = (v732 != 0u32);
																											if v778 {
																												v786 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v736))) as u64))) as u64)) as *const u32).read_unaligned();
																												v788 = bsl_r(v775, splat(if ((v786 == v732)) { u32::MAX } else { 0 }), splat(if v778 { u32::MAX } else { 0 }));
																												v791 = v788;
																												break 'b160;
																											} else {
																												v791 = splat(if v778 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v792 = v791;
																										v793 = and_r(v775, v792);
																										v794 = bsl_r(v793, splat(v736 as u32), v737);
																										v795 = bic_r(v775, v143);
																										v796 = any(&v795);
																										if v796 {
																											v798 = v736.wrapping_add(1u32);
																											(v735, v736, v737) = (v795, v798, v794);
																											continue 'l141;
																										} else {
																											v740 = v794;
																											break 'b146;
																										}
																									} else {
																										v740 = v737;
																										break 'b146;
																									}
																								} else {
																									v740 = v737;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v741 = bic_r(v671, v143);
																								if any(&v741) { (((v156.wrapping_add(((v680.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v740)[last(&v741)] as u32)); }
																								v746 = ceq_r(v740, splat(4294967295u32 as u32));
																								v747 = (v709 == 0u32);
																								v749 = and_r(v746, splat(if v747 { u32::MAX } else { 0 }));
																								v750 = and_r(v741, v749);
																								v752 = bsl_r(v750, add_r(v659, splat(1u32 as u32)), v659);
																								v755 = v156.wrapping_add(((v680.wrapping_add(28u32) as u64)));
																								v756 = (((base_on(&v741, (v755 as u64)) as u64)) as *const u32).read_unaligned();
																								v758 = cgt_r(splat(v756 as u32), v660);
																								v759 = and_r(v741, v758);
																								v760 = (((base_on(&v759, (v755 as u64)) as u64)) as *const u32).read_unaligned();
																								v761 = bsl_r(v759, splat(v760 as u32), v660);
																								v762 = i970536bf45044709(cx, fp.wrapping_add(44544), v741, v156, v680);
																								v764 = bsl_r(v741, add_r(v661, splat(v762 as u32)), v661);
																								if v747 {
																									v802 = bsl_r(v741, add_r(v662, splat(1u32 as u32)), v662);
																									v804 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v662));
																									{ let i = words2(v804); stj_u32(v741, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v811, v812, v813, v814, v815) = (v802, v663, v664, v665, v666);
																									break 'b152;
																								} else {
																									if ((v709 == 1u32)) {
																										v818 = bsl_r(v741, add_r(v663, splat(1u32 as u32)), v663);
																										v820 = add_r(v547, mul_r(splat(4u32 as u32), v663));
																										{ let i = words2(v820); stj_u32(v741, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v811, v812, v813, v814, v815) = (v662, v818, v664, v665, v666);
																										break 'b152;
																									} else {
																										'b165: {
																											v825 = (v709 == 2u32);
																											if v825 {
																												'b171: {
																													v830 = (((base_on(&v741, (v156.wrapping_add(((v685.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v831 = (((base_on(&v741, (v731 as u64)) as u64)) as *const u32).read_unaligned();
																													v832 = (v830 == v831);
																													v833 = splat(if v832 { u32::MAX } else { 0 });
																													v834 = bic_r(v741, v833);
																													v835 = any(&v834);
																													if v835 {
																														v844 = iead967f395f65526(cx, fp.wrapping_add(46592), v834, v156, v157, v159, v830, v831);
																														v845 = bsl_r(v834, splat(if v844 { u32::MAX } else { 0 }), splat(if v832 { u32::MAX } else { 0 }));
																														v848 = v845;
																														break 'b171;
																													} else {
																														v848 = splat(if v832 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v849 = bsl_r(v741, v848, splat(if v825 { u32::MAX } else { 0 }));
																												v838 = v849;
																												break 'b165;
																											} else {
																												v838 = splat(if v825 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v839 = v838;
																											v840 = and_r(v741, v839);
																											v841 = bic_r(v741, v839);
																											v842 = any(&v840);
																											if v842 {
																												v852 = bsl_r(v840, add_r(v664, splat(1u32 as u32)), v664);
																												v854 = add_r(v549, mul_r(splat(4u32 as u32), v664));
																												{ let i = words2(v854); stj_u32(v840, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v860 = v852;
																												break 'b178;
																											} else {
																												v860 = v664;
																												break 'b178;
																											}
																										}
																										v861 = any(&v841);
																										if v861 {
																											if v825 {
																												v866 = bsl_r(v841, add_r(v665, splat(1u32 as u32)), v665);
																												v868 = add_r(v549, mul_r(splat(4u32 as u32), v665));
																												{ let i = words2(v868); stj_u32(v841, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v811, v812, v813, v814, v815) = (v662, v663, v860, v866, v666);
																												break 'b152;
																											} else {
																												v874 = bsl_r(v841, add_r(v666, splat(1u32 as u32)), v666);
																												v876 = add_r(v551, mul_r(splat(4u32 as u32), v666));
																												{ let i = words2(v876); stj_u32(v841, splat(v675 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v811, v812, v813, v814, v815) = (v662, v663, v860, v665, v874);
																												break 'b152;
																											}
																										} else {
																											(v811, v812, v813, v814, v815) = (v662, v663, v860, v665, v666);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v881, v882, v883) = (v741, 0u32, splat(v685 as u32));
																							'l157: loop {
																								'b170: {
																									v884 = any(&v881);
																									if v884 {
																										v889 = splat(if ((v882 < v684)) { u32::MAX } else { 0 });
																										v890 = and_r(v881, v889);
																										v891 = any(&v890);
																										if v891 {
																											v894 = add_r(v883, splat(8u32 as u32));
																											v897 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v890, v894), 1);
																											v902 = bsl_r(v890, add_r(v883, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v897)))), v883);
																											v903 = bic_r(v890, v143);
																											v904 = any(&v903);
																											if v904 {
																												v907 = v882.wrapping_add(1u32);
																												(v881, v882, v883) = (v903, v907, v902);
																												continue 'l157;
																											} else {
																												v886 = v902;
																												break 'b170;
																											}
																										} else {
																											v886 = v883;
																											break 'b170;
																										}
																									} else {
																										v886 = v883;
																										break 'b170;
																									}
																								}
																								if v643 {
																									v910 = add_r(v886, splat(12u32 as u32));
																									v912 = add64(splat64(v156 as u64), cat_w(v910, R([vdupq_n_u32(0); 2])));
																									v913 = ld_u32(base_on(&v741, 0u64.wrapping_add((v156 as u64))), ix_on(v741, v910), 1);
																									{ let i = words2(v910); stj_u32(v741, orr_r(v913, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v718, v719, v720, v721, v722, v723, v724, v725) = (v752, v761, v764, v811, v812, v813, v814, v815);
																									break 'b136;
																								} else {
																									(v718, v719, v720, v721, v722, v723, v724, v725) = (v752, v761, v764, v811, v812, v813, v814, v815);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v718, v719, v720, v721, v722, v723, v724, v725) = (v659, v660, v661, v662, v663, v664, v665, v666);
																						break 'b136;
																					}
																				}
																				v726 = bic_r(v671, v143);
																				v727 = any(&v726);
																				if v727 {
																					v918 = v658.wrapping_add(1u32);
																					(v657, v658, v659, v660, v661, v662, v663, v664, v665, v666) = (v726, v918, v718, v719, v720, v721, v722, v723, v724, v725);
																					continue 'l110;
																				} else {
																					(v646, v647, v648, v649, v650, v651, v652, v653) = (v718, v719, v720, v721, v722, v723, v724, v725);
																					break 'b111;
																				}
																			} else {
																				(v646, v647, v648, v649, v650, v651, v652, v653) = (v659, v660, v661, v662, v663, v664, v665, v666);
																				break 'b111;
																			}
																		} else {
																			(v646, v647, v648, v649, v650, v651, v652, v653) = (v659, v660, v661, v662, v663, v664, v665, v666);
																			break 'b111;
																		}
																	}
																} else {
																	(v646, v647, v648, v649, v650, v651, v652, v653) = (v560, v561, v562, v563, v564, v565, v566, v567);
																	break 'b111;
																}
															}
															v654 = bic_r(v580, v143);
															v655 = any(&v654);
															if v655 {
																v921 = v555.wrapping_add(1u32);
																(v554, v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567) = (v654, v921, v635, v636, v637, v638, v646, v647, v648, v649, v650, v651, v652, v653);
																continue 'l76;
															} else {
																(v570, v571, v572, v573, v574, v575, v576) = (v635, v647, v646, v648, v636, v637, v638);
																break 'b87;
															}
														} else {
															(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
															break 'b87;
														}
													} else {
														(v570, v571, v572, v573, v574, v575, v576) = (v556, v561, v560, v562, v557, v558, v559);
														break 'b87;
													}
												}
												if v145 {
													'b105: {
														v924 = v156.wrapping_add(476u64);
														v925 = i39fc7e589ebd9b88(cx, fp.wrapping_add(44544), v144, v156, v157);
														(((v924 as u64)) as *mut u32).write_unaligned(v925);
														(((v156.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v570)[last(&v144)] as u32));
														(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v571)[last(&v144)] as u32));
														(((v156.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v382)[last(&v144)] as u32));
														(((v160 as u64)) as *mut u32).write_unaligned(v161);
														(((v156.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v383)[last(&v144)] as u32));
														(((v156.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v547)[last(&v144)] as u32));
														(((v156.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v384)[last(&v144)] as u32));
														(((v156.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v549)[last(&v144)] as u32));
														(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v386)[last(&v144)] as u32));
														(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v551)[last(&v144)] as u32));
														(((v156.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v572)[last(&v144)] as u32));
														(((v156.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v385)[last(&v144)] as u32));
														(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v573)[last(&v144)] as u32));
														v953 = cne_r(v574, splat(0u32 as u32));
														v954 = and_r(v144, v953);
														v955 = any(&v954);
														if v955 {
															(((v156.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v574)[last(&v954)] as u32));
															(((v156.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v575)[last(&v954)] as i32));
															(((v156.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v576)[last(&v954)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v966 = v113.wrapping_add(412u64);
													v968 = (((v156.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v966 as u64)) as *mut u32).write_unaligned(v968.wrapping_sub(320u32));
													v972 = cne_r(v570, splat(0u32 as u32));
													v973 = and_r(v144, v972);
													v974 = any(&v973);
													if v974 {
														(((v114 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v574))[last(&v973)] as u32));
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
									}
								}
							}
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
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i065356b43f769ea6(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i97a04c4c0860a8e6(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i06aad054c9ff5399(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i37095b1c0b0ad295(cx, fp.wrapping_add(2048), v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(40u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = if759477829c8a117(cx, fp.wrapping_add(1024), v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = i19ee0a855b7e44b9(cx, fp.wrapping_add(0), v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

