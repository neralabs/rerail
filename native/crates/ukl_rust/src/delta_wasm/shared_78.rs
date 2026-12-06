//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `enc_raw`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8a0a70e005a3a51(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: u32;
	let mut v44: i64;
	let mut v48: i64;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: i64;
	let mut v71: u32;
	let mut v73: i64;
	let mut v83: i64;
	let mut v92: u32;
	let mut v93: i64;
	'b3: {
		v0 = k;
		v20 = (((a1 as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		if ((v20 == 0u32)) {
			v44 = i9d72827efc90fbcd(cx, fp.wrapping_add(13312), v0, a0, v22.wrapping_add(a2), v24);
			v48 = v44;
			break 'b3;
		} else {
			if ((v20 == 1u32)) {
				v57 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
				v58 = v57.checked_rem(v34).unwrap_or(0);
				v59 = i5d62608699e14b66(cx, fp.wrapping_add(13312), v0, v36, v26);
				v60 = i9d72827efc90fbcd(cx, fp.wrapping_add(13312), v0, a0, v58, v59);
				v48 = v60;
				break 'b3;
			} else {
				if ((v20 == 2u32)) {
					v71 = (((v28.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v32.wrapping_add(v26).wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
					v73 = (v71.checked_rem(v34).unwrap_or(0) as i64);
					v48 = v73;
					break 'b3;
				} else {
					if ((v20 == 3u32)) {
						v83 = (((v28.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v26.wrapping_mul(v34).wrapping_add(a2))) as u64))) as u64)) as *const i64).read_unaligned();
						v48 = v83;
						break 'b3;
					} else {
						v92 = (((v28.wrapping_add(((v40.wrapping_add(4u32.wrapping_mul(v26.wrapping_mul(v34.wrapping_add(1u32)).wrapping_add(a2))) as u64))) as u64)) as *const u32).read_unaligned();
						v93 = (v92 as i64);
						v48 = v93;
						break 'b3;
					}
				}
			}
		}
	}
	return v48;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if8b310d4afe91572(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ib9b06af93854cedb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_proposer`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if96e4e2a3f7254a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v20: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v97: R<4>;
	let mut v101: R<4>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v115: bool;
	let mut v112: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v173: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: u32;
	'b3: {
		v0 = k;
		v20 = i6e218d24d6e029fe(cx, fp.wrapping_add(30208), v0, a0, a1);
		sta_u32(a2, v0, v20);
		sta_u32(a3, v0, splat(0u32 as u32));
		v23 = add64(a0, splat64(176u64 as u64));
		v24 = lda_u64(v23, v0);
		v28 = lda_u32_o(add64(v24, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v30 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v28, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v31 = lda_u64(v23, v0);
		v34 = lda_u32_o(add64(v31, cat_w(a1, R([vdupq_n_u32(0); 2]))), v0);
		v35 = cne_r(v34, splat(2u32 as u32));
		v37 = orr_r(v35, ceq_r(v30, splat(0u32 as u32)));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = if1e98e1b7f0a03d9(cx, fp.wrapping_add(30208), v39, a0, a1);
			v43 = bsl_r(v39, v42, v37);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v37;
			break 'b3;
		}
	}
	'b8: {
		v47 = v46;
		v48 = and_r(v0, v47);
		v49 = bic_r(v0, v48);
		v50 = any(&v49);
		if v50 {
			'b9: {
				v52 = fla((fp as u64).wrapping_add(10752), 288);
				v53 = lda_u64(v23, v49);
				v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v49);
				v57 = lda_u64(add64(a0, splat64(192u64 as u64)), v49);
				v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v49);
				v60 = add64(a0, splat64(208u64 as u64));
				v61 = lda_u64(v23, v49);
				v65 = lda_u32_o(add64(v61, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v49);
				v66 = fla((fp as u64).wrapping_add(19968), 288);
				v67 = (l64(a0)[first(&v49) & 7] as u64);
				v69 = eq64(a0, splat64(v67 as u64));
				v70 = bic_r(v49, v69);
				v71 = (l64(v53)[first(&v49) & 7] as u64);
				v73 = eq64(v53, splat64(v71 as u64));
				v74 = bic_r(v49, v73);
				v75 = orr_r(v70, v74);
				v76 = (l64(v55)[first(&v49) & 7] as u64);
				v78 = eq64(v55, splat64(v76 as u64));
				v79 = bic_r(v49, v78);
				v80 = orr_r(v75, v79);
				v81 = (l64(v57)[first(&v49) & 7] as u64);
				v83 = eq64(v57, splat64(v81 as u64));
				v84 = bic_r(v49, v83);
				v85 = orr_r(v80, v84);
				v86 = (l64(v60)[first(&v49) & 7] as u64);
				v88 = eq64(v60, splat64(v86 as u64));
				v89 = bic_r(v49, v88);
				v90 = orr_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					i83db1e52153053ba(cx, fp.wrapping_add(30208), v49, a0, v53, v55, v57, v59, v60, v65, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
					v97 = fla((fp as u64).wrapping_add(49664), 288);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				} else {
					i7e28033b19fc941f(cx, fp.wrapping_add(30208), v49, v67, v71, v76, v81, v59, v86, v65, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
					v101 = fla((fp as u64).wrapping_add(49664), 288);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(49664), &v49, 288);
					break 'b9;
				}
			}
			cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(19968), &v49, 288);
			(v106, v107, v108, v109) = (v49, 0u32, a1, splat(4294967295u32 as u32));
			'l10: loop {
				'b15: {
					v110 = any(&v106);
					if v110 {
						'b16: {
							v115 = (v107 < 8u32);
							if v115 {
								v120 = bsl_r(v106, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32)), splat(if v115 { u32::MAX } else { 0 }));
								v123 = v120;
								break 'b16;
							} else {
								v123 = splat(if v115 { u32::MAX } else { 0 });
								break 'b16;
							}
						}
						v124 = v123;
						v125 = and_r(v106, v124);
						v126 = any(&v125);
						if v126 {
							'b21: {
								v128 = lda_u64(v23, v125);
								v132 = lda_u32(add64(v128, cat_w(add_r(v108, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v125);
								v137 = bsl_r(v125, add_r(v108, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v132)))), v108);
								v140 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v30.0[r], vdupq_n_s32(-(((v107 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v141 = v140;
								v142 = bic_r(v125, v141);
								v143 = any(&v142);
								if v143 {
									v146 = if1e98e1b7f0a03d9(cx, fp.wrapping_add(30208), v142, a0, v137);
									v147 = bsl_r(v142, v146, v140);
									v150 = v147;
									break 'b21;
								} else {
									v150 = v140;
									break 'b21;
								}
							}
							'b26: {
								v151 = v150;
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v152);
								v154 = bic_r(v153, v48);
								v155 = any(&v154);
								if v155 {
									v157 = lda_u32(a3, v154);
									sta_u32(a3, v154, add_r(v157, splat(1u32 as u32)));
									v160 = i6e218d24d6e029fe(cx, fp.wrapping_add(30208), v154, v52, v137);
									v161 = lda_u32(a2, v154);
									v163 = clt_r(v160, v161);
									v164 = and_r(v154, v163);
									v165 = any(&v164);
									if v165 {
										sta_u32(a2, v164, v160);
										v173 = bsl_r(v164, v137, v109);
										v168 = v173;
										break 'b26;
									} else {
										v168 = v109;
										break 'b26;
									}
								} else {
									v168 = v109;
									break 'b26;
								}
							}
							v169 = bic_r(v125, v48);
							v170 = any(&v169);
							if v170 {
								v176 = v107.wrapping_add(1u32);
								(v106, v107, v108, v109) = (v169, v176, v137, v168);
								continue 'l10;
							} else {
								v112 = v168;
								break 'b15;
							}
						} else {
							v112 = v109;
							break 'b15;
						}
					} else {
						v112 = v109;
						break 'b15;
					}
				}
				v113 = bsl_r(v49, v112, splat(4294967295u32 as u32));
				v94 = v113;
				break 'b8;
			}
		} else {
			v94 = splat(4294967295u32 as u32);
			break 'b8;
		}
	}
	return v94;
}

/// `phase_scan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if97c431dc7b5d998(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v2: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 7] as u64);
	v19 = (words2(v15)[first(&v2) & 7] as u32);
	v20 = (words2(v17)[first(&v2) & 7] as u32);
	v21 = i2c408950074180ea(cx, fp.wrapping_add(4096), v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 7] as u64);
	v27 = (words2(v24)[first(&v2) & 7] as u32);
	v28 = (words2(v25)[first(&v2) & 7] as u32);
	v29 = i2c408950074180ea(cx, fp.wrapping_add(4096), v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32_o(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32_o(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 2]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32_o(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32_o(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32_o(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if985aa11d024d0cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = ied7e667f6e9e49b2(cx, fp.wrapping_add(2048), v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = ied7e667f6e9e49b2(cx, fp.wrapping_add(2048), v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i04d5f14b6405c7ad(cx, fp.wrapping_add(0), v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9dc616e7b8ed4bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i52170a55a77f4aac(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i24b56964a1d6c966(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9e5aedbe9f67625(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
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
		v12 = i8a47f6294bee93ed(cx, fp.wrapping_add(2048), v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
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

/// `clif_f17_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9e66ee0f6b9c7a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = ice07057a28c3e1de(cx, fp.wrapping_add(2048), v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = i26812921695202d3(cx, fp.wrapping_add(2048), v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if9ff0ac0cbf12b7e(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i317d5f8258996035(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa6571dbf67a89d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `semi_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa6b0f1ffd9d2762(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<4>;
	let mut v564: u64;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v188: u32;
	let mut v189: R<4>;
	let mut v565: u64;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v163: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<4>;
	let mut v235: u32;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v224: R<2>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v393: R<2>;
	let mut v394: u32;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v566: u64;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v398: bool;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v400: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v411: R<4>;
	let mut v567: u64;
	let mut v413: R<4>;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: u32;
	let mut v423: bool;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v402: u32;
	let mut v403: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v443: u32;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<4>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v347: u64;
	let mut v348: u32;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<4>;
	let mut v467: R<4>;
	let mut v470: R<4>;
	let mut v471: R<2>;
	let mut v472: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v321: u32;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v338: u64;
	let mut v339: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v369: R<4>;
	let mut v371: R<4>;
	let mut v373: R<4>;
	let mut v375: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<4>;
	let mut v329: R<4>;
	let mut v331: R<4>;
	let mut v381: R<4>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<4>;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: bool;
	let mut v354: u32;
	let mut v390: u32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v515: u64;
	let mut v516: R<2>;
	let mut v357: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: u32;
	let mut v533: u32;
	let mut v534: R<4>;
	let mut v553: u64;
	let mut v538: R<4>;
	let mut v539: R<2>;
	let mut v541: R<2>;
	let mut v542: R<4>;
	let mut v543: R<2>;
	let mut v545: R<2>;
	let mut v546: R<4>;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v559: R<2>;
	let mut v561: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		v36 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((fp as u64).wrapping_add(9472), 24);
		v87 = fla((fp as u64).wrapping_add(10240), 24);
		ide6075d097d24275(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v35);
		v89 = fla((fp as u64).wrapping_add(31232), 24);
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(10240), &v3, 24);
		v93 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v95 = cne_r(ld_u8(((fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
		v96 = fla((fp as u64).wrapping_add(11008), 24);
		v97 = fla((fp as u64).wrapping_add(11776), 24);
		ide6075d097d24275(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), v51);
		cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(11776), &v3, 24);
		v102 = ld_u32(((fp as u64).wrapping_add(11776).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 2]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 2]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = i70b25c2a6b279728(cx, fp.wrapping_add(18944), v139, splat64(a0 as u64), v86, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((fp as u64).wrapping_add(14336), 4);
							v564 = (fp as u64).wrapping_add(14336);
							v151 = i6e533a5bddf57d8c(cx, fp.wrapping_add(18944), v146, splat64(a0 as u64), a1, a2, v143, v564);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((fp as u64).wrapping_add(14336), 4);
							v565 = (fp as u64).wrapping_add(14336);
							v190 = i0053c2568dc42a85(cx, fp.wrapping_add(18944), v183, splat64(a0 as u64), v96, splat64(v51 as u64), v188, v167, v565);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v219 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v211, a0, v35, v215, v217, v218, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v172, a6, a7, a8);
				v175 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = i2e1f70c4a9369532(cx, fp.wrapping_add(18944), v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = i2e1f70c4a9369532(cx, fp.wrapping_add(18944), v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let v = splat(v235 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((fp as u64).wrapping_add(15872), 4);
								v566 = (fp as u64).wrapping_add(15872);
								{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v259, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = i70b25c2a6b279728(cx, fp.wrapping_add(18944), v268, splat64(a0 as u64), v86, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = i6e533a5bddf57d8c(cx, fp.wrapping_add(18944), v280, splat64(a0 as u64), a1, a2, v277, v566);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((fp as u64).wrapping_add(16896), 8);
								ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v259, v293, a6, a7, a8);
								v296 = fla((fp as u64).wrapping_add(22016), 8);
								cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v259, 8);
								v299 = fla((fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((fp as u64).wrapping_add(17408), 8);
								ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v259, v305, a6, a7, a8);
								cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v347 = a1.wrapping_add(32u64);
											v348 = (((v347 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v348)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
													v326 = i682bb0f122bca55e(cx, fp.wrapping_add(28672), v313, a0, v325, v277);
													v327 = fla((fp as u64).wrapping_add(25344), 80);
													id9d54fb3f9a63d3e(cx, fp.wrapping_add(28672), v313, a0, v326);
													v329 = fla((fp as u64).wrapping_add(37376), 80);
													cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v313, 80);
													v331 = i09973015d4c5aecc(cx, fp.wrapping_add(28672), v313, v327, v277, splat(v321 as u32));
													icba0895d6a00802d(cx, fp.wrapping_add(18944), v313, a3, v324, splat(v321 as u32), v331);
													if v314 {
														v354 = v321.wrapping_add(1u32);
														if v314 {
															v357 = (((v347 as u64)) as *const u32).read_unaligned();
															if ((v354 < v357)) {
																v321 = v354;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v334 = add_r(splat(v232 as u32), v253);
									v335 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v336 = add_r(v334, v335);
									v338 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v339 = mul_r(splat(4u32 as u32), v336);
									{ let i = words2(v339); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v338 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ia8b57153808a9988(cx, fp.wrapping_add(20480), v313, a3, v336, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v363 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v364 = add_r(v254, v363);
									v365 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v367 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v368 = i682bb0f122bca55e(cx, fp.wrapping_add(28672), v318, a0, v365, v277);
									v369 = fla((fp as u64).wrapping_add(25344), 80);
									id9d54fb3f9a63d3e(cx, fp.wrapping_add(28672), v318, a0, v368);
									v371 = fla((fp as u64).wrapping_add(37376), 80);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v318, 80);
									v373 = i09973015d4c5aecc(cx, fp.wrapping_add(28672), v318, v369, v277, splat(v367 as u32));
									v375 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v364));
									{ let i = words2(v375); stj_u64(v318, v373, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v381 = fla((fp as u64).wrapping_add(16644), 8);
							v382 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v384 = bsl_r(v259, add_r(v253, v382), v253);
							v385 = fla((fp as u64).wrapping_add(17156), 8);
							v386 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v388 = bsl_r(v259, add_r(v254, v386), v254);
							if v260 {
								v390 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v390, v384, v388);
								continue 'l55;
							} else {
								(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v384, v388);
								break 'b65;
							}
						} else {
							(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v393, v394, v395, v396, v397) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v398 = any(&v393);
						if v398 {
							v406 = clt_r(splat(v394 as u32), v113);
							v407 = and_r(v393, v406);
							v408 = any(&v407);
							if v408 {
								'b79: {
									v411 = fla((fp as u64).wrapping_add(15616), 4);
									v567 = (fp as u64).wrapping_add(15616);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v407, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v407, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v413 = fla((fp as u64).wrapping_add(15872), 4);
									v415 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v417 = i0053c2568dc42a85(cx, fp.wrapping_add(18944), v407, splat64(a0 as u64), v96, splat64(v51 as u64), v415, add_r(splat(v394 as u32), a6), v567);
									{ let v = v417; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v407, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v419 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v420 = ceq_r(v419, splat((1i64 as i32) as u32));
									v422 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v423 = (v422 != 0u32);
									v424 = and_r(v420, splat(1));
									v427 = cne_r(v424, splat(((v423 as i32)) as u32));
									v428 = bic_r(v407, v427);
									v430 = bsl_r(v428, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v431 = v127;
									v432 = and_r(v407, v431);
									v433 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v436 = and_r(v127, cne_r(v433, splat((0i64 as i32) as u32)));
									v437 = and_r(v407, v436);
									v438 = bic_r(v407, v436);
									v439 = any(&v437);
									if v439 {
										v443 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v445 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v446 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v448 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v437, a0, v35, v443, v445, v446, v430, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v130);
										v451 = v448;
										break 'b79;
									} else {
										v451 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v453 = bsl_r(v438, splat(0u32 as u32), v451);
									v454 = fla((fp as u64).wrapping_add(16640), 8);
									if v85 {
										v456 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v458 = bsl_r(v407, cne_r(v456, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v461 = v458;
										break 'b87;
									} else {
										v461 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v462 = v461;
									v463 = bic_r(v407, v462);
									v464 = bsl_r(v463, splat(0u32 as u32), splat(1u32 as u32));
									v465 = fla((fp as u64).wrapping_add(16896), 8);
									ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v407, v464, a6, a7, a8);
									v467 = fla((fp as u64).wrapping_add(22016), 8);
									cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v407, 8);
									v470 = fla((fp as u64).wrapping_add(17152), 8);
									v471 = v453;
									v472 = fla((fp as u64).wrapping_add(17408), 8);
									ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v407, v471, a6, a7, a8);
									cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v407, 8);
									v476 = fla((fp as u64).wrapping_add(17920), 8);
									v477 = v430;
									v480 = ceq_r(v477, splat(v130 as u32));
									v481 = bic_r(v407, v480);
									v482 = bsl_r(v481, splat(0u32 as u32), v471);
									v483 = fla((fp as u64).wrapping_add(18176), 8);
									ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v407, v482, a6, a7, a8);
									cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(22016), &v407, 8);
									cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(18176), &v407, 8);
									if v85 {
										v488 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v490 = bsl_r(v407, cne_r(v488, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v493 = v490;
										break 'b97;
									} else {
										v493 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v494 = v493;
									v495 = and_r(v407, v494);
									v496 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v499 = and_r(v493, cne_r(v496, splat(4294967295u32 as u32)));
									v500 = and_r(v407, v499);
									v501 = any(&v500);
									if v501 {
										v503 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v504 = add_r(v503, v395);
										v505 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										icba0895d6a00802d(cx, fp.wrapping_add(18944), v500, a5, v506, splat(0u32 as u32), v507);
										v509 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v510 = add_r(v509, v395);
										v511 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v512 = add_r(v510, v511);
										v513 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v515 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v516 = mul_r(splat(4u32 as u32), v512);
										{ let i = words2(v516); stj_u32(v500, v513, |j| ((0u64.wrapping_add((v515 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ia8b57153808a9988(cx, fp.wrapping_add(20480), v500, a5, v512, v513);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v526 = cne_r(v471, splat(0u32 as u32));
									v527 = and_r(v407, v526);
									v528 = any(&v527);
									if v528 {
										'b114: {
											v531 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v533 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v534 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											if ((v232 != 4294967295u32)) {
												v553 = a3;
												break 'b114;
											} else {
												v553 = 0u64;
												break 'b114;
											}
										}
										v554 = add_r(splat(v232 as u32), v396);
										v555 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v556 = add_r(v554, v555);
										v557 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
										v559 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v527, a0, v35, v531, v533, v534, v477, v553, v556, a4, add_r(v397, v557), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v538 = fla((fp as u64).wrapping_add(16644), 8);
								v539 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v541 = bsl_r(v407, add_r(v395, v539), v395);
								v542 = fla((fp as u64).wrapping_add(17156), 8);
								v543 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v545 = bsl_r(v407, add_r(v396, v543), v396);
								v546 = fla((fp as u64).wrapping_add(17924), 8);
								v547 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
								v549 = bsl_r(v407, add_r(v397, v547), v397);
								if v408 {
									v561 = v394.wrapping_add(a7);
									(v393, v394, v395, v396, v397) = (v407, v561, v541, v545, v549);
									continue 'l65;
								} else {
									v400 = v549;
									break 'b73;
								}
							} else {
								v400 = v397;
								break 'b73;
							}
						} else {
							v400 = v397;
							break 'b73;
						}
					}
					v402 = (words2(v400)[first(&v3) & 7] as u32);
					v403 = i6e405eb096d24fd7(cx, fp.wrapping_add(18944), v3, a4, v402, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `enc_form`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifa796398bd7cc14a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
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

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifad0b776ba2559da(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = (*cx.argv.add(1) as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i9310d6be97734609(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifae02ffc4c7721d2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v83: u64;
	let mut v34: u64;
	let mut v82: u64;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: R<4>;
	let mut v44: bool;
	let mut v61: u32;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v84: u64;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	'b3: {
		v1 = k;
		v18 = i920ed6b2c97e4ebe(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = ifcbdd89a670eaaa4(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
			v22 = (fp as u64).wrapping_add(15616);
			i5b162e18c64da9ee(cx, fp.wrapping_add(18944), v1, a0, v21);
			v24 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 80);
			v26 = if6a18ae84cea9c93(cx, fp.wrapping_add(18944), v1, v22, a4, v18);
			v29 = v26;
			break 'b3;
		} else {
			v31 = 0u32;
			'l4: loop {
				'b9: {
					v32 = fla((fp as u64).wrapping_add(7168), 4);
					v83 = (fp as u64).wrapping_add(7168);
					v34 = ((v31 as u64)).wrapping_mul(8u64);
					v82 = v34.wrapping_shl(5u64 as u32);
					v35 = add64(v32, splat64(v82 as u64));
					v36 = 11u32.wrapping_add(v31);
					v37 = ifcbdd89a670eaaa4(cx, fp.wrapping_add(18944), v1, a0, a3, a4);
					v38 = (fp as u64).wrapping_add(15616);
					i5b162e18c64da9ee(cx, fp.wrapping_add(18944), v1, a0, v37);
					v40 = (fp as u64).wrapping_add(27648);
					core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 80);
					v42 = if6a18ae84cea9c93(cx, fp.wrapping_add(18944), v1, v38, a4, v36);
					{ let v: R<4> = v42; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v82 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v44 = any(&v1);
					if v44 {
						v61 = v31.wrapping_add(1u32);
						if v44 {
							if ((v61 < 4u32)) {
								v31 = v61;
								continue 'l4;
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
				v52 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = fla((fp as u64).wrapping_add(8192), 4);
				v84 = (fp as u64).wrapping_add(8192);
				v54 = i083926c72ee6b213(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v52 as u32), v83, v84);
				v56 = ceq_r(v54, R([vdupq_n_u32(0); 2]));
				v57 = and_r(v1, v56);
				v58 = bic_r(v1, v57);
				v59 = any(&v58);
				if v59 {
					v69 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v70 = i33ec8acad3790d84(cx, fp.wrapping_add(9216), v58, a0, v69);
					v71 = fla((fp as u64).wrapping_add(8320), 4);
					v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v76 = lda_u32_o(add64(v70, cat_w(add_r(v72, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v58);
					v78 = bsl_w(v58, cat_w(v76, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v29 = v78;
					break 'b3;
				} else {
					v29 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifaedb28c53bb84c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<2>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `runs_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifafef1a836e17171(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i19616cc6d4046ee6(cx, fp.wrapping_add(0), v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb2df0d1ea2f23ec(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i78eecf5362c5ce7c(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i658f86c8e68d155d(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		core::ptr::copy((v30 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i658f86c8e68d155d(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				ifb929bde3b3be0aa(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = iec0140816193778f(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb7b7906bdcc58a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: u64;
	let mut v72: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v107: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: i64;
	let mut v88: R<4>;
	let mut v89: i64;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<4>;
	v11 = k;
	v28 = i54b83b1546fc88d9(cx, fp.wrapping_add(3072), v11, 0u64, 0u32, a1);
	v30 = lo::<2, 4>(shr64(v28, (56u64 as u32) % 64));
	v32 = orr_r(shl64(v28, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v34, v35, v36) = (v11, v32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v37 = any(&v34);
			if v37 {
				v61 = eq64(and_r(v35, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v62 = and_r(v34, v61);
				v63 = any(&v62);
				if v63 {
					v67 = bsl_w(v62, shl64(v35, (1u64 as u32) % 64), v35);
					v69 = bsl_r(v62, add_r(v36, splat(1u32 as u32)), v36);
					(v34, v35, v36) = (v62, v67, v69);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v39 = add_r(v36, splat(1u32 as u32));
			i6c8ff82c3713bf30(cx, fp.wrapping_add(2048), v11, a0, v30, v39);
			v41 = a0.wrapping_add(336u64);
			v44 = lo::<2, 4>(and_r(shr64(v28, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v47 = add64(splat64(v41 as u64), mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v50 = eq64(and_r(v28, splat64(1u64 as u64)), splat64(0u64 as u64));
			v51 = bic_r(v11, v50);
			{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v44); let _ab: u64 = 0u64.wrapping_add((v41 as u64)); let xs = words2(bsl_r(v51, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			v56 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v56 == 3u64)) {
				v72 = a0.wrapping_add(51536u64);
				v73 = mul_r(v30, splat(32u32 as u32));
				v75 = clt_r(v39, splat(32u32 as u32));
				v76 = bic_r(v11, v75);
				v79 = sub_r(add_r(v73, bsl_r(v76, splat(32u32 as u32), v39)), splat(1u32 as u32));
				{ let mut b = bits(&v11); if b != 0 { let _ix = words2(v79); let _ab: u64 = 0u64.wrapping_add((v72 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				v107 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v85 = a0.wrapping_add(2384u64);
				v86 = a0.wrapping_add(24u64);
				v87 = (((v86 as u64)) as *const i64).read_unaligned();
				v88 = sub64(a1, splat64(v87 as u64));
				v89 = (((v86 as u64)) as *const i64).read_unaligned();
				v90 = ge64s(a1, splat64(v89 as u64));
				v92 = and_r(v90, ge64s(v88, splat64((0i64 as i64) as u64)));
				v95 = and_r(v92, lt64s(v88, splat64((4096i64 as i64) as u64)));
				v96 = bic_r(v11, v95);
				v98 = bsl_r(v96, splat(4294967295u32 as u32), (lo::<2, 4>(v88)));
				v102 = { let mut b = bits(&v11); let mut o = [0; 8]; if b != 0 { let _ix = words2(v98); let _ab: u64 = 0u64.wrapping_add((v85 as u64)); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v105 = add64(mul64(splat64(2u64 as u64), cat_w(v102, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v107 = v105;
				break 'b9;
			}
		}
		return v107;
	}
}

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb929bde3b3be0aa(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: bool;
	let mut v44: bool;
	let mut v72: bool;
	let mut v106: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v56: u32;
	let mut v68: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: bool;
	let mut v126: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v165: u32;
	let mut v76: u32;
	let mut v90: bool;
	let mut v127: u64;
	let mut v128: u32;
	let mut v131: u64;
	let mut v170: u32;
	let mut v213: u64;
	let mut v79: bool;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v157: u32;
	let mut v84: bool;
	let mut v182: u64;
	let mut v183: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v225: u32;
	let mut v205: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v259: u32;
	let mut v236: u32;
	let mut v237: bool;
	let mut v240: bool;
	let mut v262: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v249: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						'b16: {
							v47 = v21.wrapping_add(56u64);
							v48 = (((v21 as u64)) as *const u32).read_unaligned();
							v52 = iaaee4b2bbfd1d9a2(cx, fp.wrapping_add(23040), v4, v20, v29, v47.wrapping_add((((v48 as u64)).wrapping_mul(32u64))));
							v53 = (v52 == v24);
							v54 = (0u32 < v52);
							if v54 {
								v72 = v53;
								break 'b16;
							} else {
								v72 = v54;
								break 'b16;
							}
						}
						'b31: {
							if v72 {
								v56 = 0u32;
								'l30: loop {
									v57 = (((v21 as u64)) as *const u32).read_unaligned();
									v60 = v47.wrapping_add((((v57 as u64)).wrapping_mul(32u64)));
									v64 = (((v60.wrapping_add((((v56 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v65 = (v64 == v56);
									v66 = any(&v4);
									if v66 {
										v76 = v56.wrapping_add(1u32);
										if v66 {
											'b65: {
												v79 = (v76 < v52);
												if v79 {
													v84 = v65;
													break 'b65;
												} else {
													v84 = v79;
													break 'b65;
												}
											}
											if v84 {
												v56 = v76;
												continue 'l30;
											} else {
												v68 = v65;
												break 'b31;
											}
										} else {
											v68 = v65;
											break 'b31;
										}
									} else {
										v68 = v65;
										break 'b31;
									}
								}
							} else {
								v68 = v53;
								break 'b31;
							}
						}
						'b48: {
							if v30 {
								v90 = v30;
								break 'b48;
							} else {
								v90 = v68;
								break 'b48;
							}
						}
						v91 = v21.wrapping_add(36u64);
						v92 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v91.wrapping_add((((v92 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v97 = v21.wrapping_add(16u64);
						v98 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v21 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(1u32));
						(((v97.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v52);
						v43 = v90;
						break 'b9;
					}
				}
				v44 = any(&v4);
				if v44 {
					v106 = v29.wrapping_add(1u32);
					if v44 {
						if ((v106 < v26)) {
							(v29, v30) = (v106, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b19: {
			if ((v24 <= 8u32)) {
				if ((!v38)) {
					'b34: {
						if v39 {
							if ((0u32 < v24)) {
								v126 = 0u32;
								'l42: loop {
									v127 = v21.wrapping_add(56u64);
									v128 = (((v21 as u64)) as *const u32).read_unaligned();
									v131 = v127.wrapping_add((((v128 as u64)).wrapping_mul(32u64)));
									(((v131.wrapping_add((((v126 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v126);
									if v39 {
										v157 = v126.wrapping_add(1u32);
										if v39 {
											if ((v157 < v24)) {
												v126 = v157;
												continue 'l42;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v137 = v21.wrapping_add(36u64);
					v138 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v21.wrapping_add(16u64);
					v144 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v21 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v122 = (fp as u64).wrapping_add(6916);
			v123 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v122 as u64)) as *mut u32).write_unaligned(v123);
			if v39 {
				if v27 {
					v165 = 0u32;
					'l43: loop {
						'b59: {
							v170 = (((v20.wrapping_add(((64u32.wrapping_add(v165.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v170 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v39 {
									v182 = v21.wrapping_add(36u64);
									v183 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v182.wrapping_add((((v183 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v170);
									v188 = v21.wrapping_add(16u64);
									v189 = (((v21 as u64)) as *const u32).read_unaligned();
									v192 = v188.wrapping_add((((v189 as u64)).wrapping_mul(4u64)));
									v193 = v21.wrapping_add(56u64);
									v194 = (((v21 as u64)) as *const u32).read_unaligned();
									v198 = iaaee4b2bbfd1d9a2(cx, fp.wrapping_add(23040), v4, v20, v165, v193.wrapping_add((((v194 as u64)).wrapping_mul(32u64))));
									(((v192 as u64)) as *mut u32).write_unaligned(v198);
									v200 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v200.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v39 {
							v205 = v165.wrapping_add(1u32);
							if v39 {
								if ((v205 < v26)) {
									v165 = v205;
									continue 'l43;
								} else {
									break 'b37;
								}
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
				} else {
					break 'b37;
				}
			} else {
				break 'b37;
			}
		}
		if v39 {
			'b64: {
				v213 = (fp as u64).wrapping_add(6924);
				(((v213 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v217 = 0u32;
						'l70: loop {
							'b82: {
								v219 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 != 0u32);
								if v220 {
									v236 = (((v20.wrapping_add(((64u32.wrapping_add(v217.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v237 = (v236 == 32u32);
									v240 = v237;
									break 'b82;
								} else {
									v240 = v220;
									break 'b82;
								}
							}
							'b85: {
								if v240 {
									v244 = 1u32;
									break 'b85;
								} else {
									v244 = 0u32;
									break 'b85;
								}
							}
							v245 = (((v213 as u64)) as *const u32).read_unaligned();
							(((v213 as u64)) as *mut u32).write_unaligned(v245.wrapping_add(v244));
							if v39 {
								v249 = v217.wrapping_add(1u32);
								if v39 {
									if ((v249 < v26)) {
										v217 = v249;
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v222 = (fp as u64).wrapping_add(6920);
				v223 = (((v213 as u64)) as *const u32).read_unaligned();
				v225 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v225 == 3u32)) {
					v259 = v24;
					break 'b79;
				} else {
					v259 = 0u32;
					break 'b79;
				}
			}
			(((v222 as u64)) as *mut u32).write_unaligned(v223.wrapping_add(v259));
			v262 = (fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v262 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifb9ecf484693d244(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: bool;
	let mut v17: bool;
	'b3: {
		v0 = k;
		v7 = i19442801eb76b750(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = (!((((v7 & 2147483648u32)) != 0u32)));
		if v10 {
			v12 = i19442801eb76b750(cx, fp.wrapping_add(2048), v0, a0, a1);
			v14 = (((v12 & 65535u32)) < 51u32);
			v17 = v14;
			break 'b3;
		} else {
			v17 = v10;
			break 'b3;
		}
	}
	return v17;
}

/// `merge_open_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc44cbfbcca9b969(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i80a6313f64b99bbd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc640953d4f6a80a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v12: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v137: R<2>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v187: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v200: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v214: R<2>;
	v12 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(26112), v12);
	v67 = (fp as u64).wrapping_add(43008);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ic2c17aa8155b9af3(cx, fp.wrapping_add(26112), v12, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ib9bd12cf59c960a7(cx, fp.wrapping_add(26112), v12, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v90 = v89.wrapping_add(360u64);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v12, v111);
			v113 = bic_r(v12, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v118 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v113, v64, v117);
					v120 = (((v78.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v121 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v113, v64, v120);
					v123 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v113, v64, v123);
					v126 = (((v78.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v127 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v113, v64, v126);
					v129 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v130 = (((v81 as u64)) as *const u32).read_unaligned();
					v131 = icb2deb2c43198994(cx, fp.wrapping_add(26112), v113, v124, v127, v118, v104, v130, v129);
					v132 = v118.wrapping_add(324u64);
					v133 = (((v132 as u64)) as *const u32).read_unaligned();
					v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v104), splat(3u32 as u32))));
					v139 = add64(splat64(v118 as u64), cat_w(v137, R([vdupq_n_u32(0); 2])));
					v140 = cne_r(v131, splat(4294967295u32 as u32));
					v142 = and_r(v140, cne_r(v131, splat(4294967294u32 as u32)));
					v144 = and_r(v142, cne_r(v131, splat(4294967293u32 as u32)));
					v147 = and_r(v144, cne_r(v131, splat(4294967292u32 as u32)));
					v148 = bic_r(v113, v147);
					stg_u32_o((0u64.wrapping_add((v118 as u64))) as *mut u8, v137, 1, v113, bsl_r(v148, splat(0u32 as u32), splat(1610612737u32 as u32)));
					v152 = ceq_r(v131, splat(4294967294u32 as u32));
					v153 = and_r(v113, v152);
					v154 = bic_r(v113, v152);
					v155 = any(&v153);
					if v155 {
						v158 = (fp as u64).wrapping_add(21504);
						v160 = (((v78.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v161 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v153, v64, v160);
						v163 = (((v78.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v153, v64, v163);
						v165 = (fp as u64).wrapping_add(23296);
						ib4e65cb38e3db20f(cx, fp.wrapping_add(26112), v153, v78, v121, v161, 5u32, v129, 2u32, v164);
						v167 = (fp as u64).wrapping_add(29696);
						core::ptr::copy((v167 as u64) as *const u8, (v165 as u64) as *mut u8, 56);
						core::ptr::copy((v165 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v170 = v121.wrapping_add(480u64);
						v171 = (((v132 as u64)) as *const u32).read_unaligned();
						v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v171 as u32), v104), splat(1u32 as u32))));
						v178 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v153, v175), 1);
						v181 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(2u32 as u32)));
						v183 = add64(splat64(v170 as u64), cat_w(v181, R([vdupq_n_u32(0); 2])));
						v184 = i19a02ada3fe82671(cx, fp.wrapping_add(26112), v153, v64, v124, v127, v158, v118, v104);
						{ let mut b = bits(&v153); if b != 0 { let _ix = words2(v181); let _ab: u64 = 0u64.wrapping_add((v170 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v184))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v190 = any(&v154);
				if v190 {
					'b17: {
						v193 = ceq_r(v131, splat(4294967293u32 as u32));
						v194 = and_r(v154, v193);
						v195 = bic_r(v154, v193);
						v196 = any(&v194);
						if v196 {
							{ let mut b = bits(&v194); if b != 0 { let a = [(v121.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v90 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 1u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					v205 = any(&v195);
					if v205 {
						v208 = ceq_r(v131, splat(4294967292u32 as u32));
						v209 = and_r(v195, v208);
						v210 = any(&v209);
						if v210 {
							{ let mut b = bits(&v209); if b != 0 { let a = [(v121.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							(((v90 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 4u32)));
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
		}
	}
}

/// `wv_xfits`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifc9876e0b6677c1f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i08444f4f81d80138(cx, fp.wrapping_add(11264), v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = ie822e2ed8aee3c1f(cx, fp.wrapping_add(11264), v54, a0, v22, a2, a3, a4, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = i95a4369cae894e01(cx, fp.wrapping_add(11264), v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i08444f4f81d80138(cx, fp.wrapping_add(11264), v80, a0, v22, a2, a3, a4, v25);
									v90 = i8f33be07a19429b8(cx, fp.wrapping_add(11264), v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ifca6589ee46b14f7(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i8580a710d81cfe77(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

