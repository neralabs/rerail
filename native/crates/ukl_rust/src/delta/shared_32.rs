//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `text_utf8`, called.
pub(super) unsafe fn i4a61d967f8e49447(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `chains_place_items_inner`, called.
pub(super) unsafe fn i4a92b0e61f0a0575(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v43: bool;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: R<2>;
	v6 = k;
	v37 = 0u32;
	v43 = false;
	v44 = (l64(a3)[first(&v6)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b9: {
				v64 = lda_u32(a3, v59);
				v66 = ceq_r(v64, splat(0u32 as u32));
				v67 = and_r(v59, v66);
				v68 = any(&v67);
				if v68 {
					v71 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v67, 176);
					v73 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v67, v71);
					v75 = ne64(v73, splat64(0u64 as u64));
					v76 = and_r(v67, v75);
					v77 = any(&v76);
					if v77 {
						sta_u32(add64(v73, splat64(0u64 as u64)), v76, splat(0u32 as u32));
						sta_u32(add64(v73, splat64(4u64 as u64)), v76, splat(0u32 as u32));
						sta_u32(add64(v73, splat64(8u64 as u64)), v76, splat(0u32 as u32));
						(v88, v89, v90, v91) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v88, v89, v90, v91) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v88, v89, v90, v91) = (v59, splat(0u32 as u32), splat(if v43 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v92 = any(&v88);
					if v92 {
						v97 = lda_u32(add64(a3, splat64(8u64 as u64)), v88);
						v99 = clt_r(v89, v97);
						v100 = and_r(v88, v99);
						v101 = any(&v100);
						if v101 {
							'b17: {
								v107 = mul_r(v89, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v109 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v110 = add64(splat64(a4 as u64), v109);
								v111 = add64(splat64(a5 as u64), v109);
								v112 = lda_u32(a3, v100);
								v117 = lda_u32(add64(v110, mul64(cat_w(add_r(splat(32u32 as u32), v112), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v100);
								v118 = cne_r(v117, splat(0u32 as u32));
								v119 = v118;
								v120 = and_r(v100, v119);
								v121 = any(&v120);
								if v121 {
									v125 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v120, v107), 4);
									v126 = cne_r(v125, splat(0u32 as u32));
									v127 = v126;
									v128 = bic_r(v120, v127);
									v130 = ld_u32(base_on(&v128, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v128, v107), 4);
									v133 = bsl_r(v120, orr_r(v126, cne_r(v130, splat(0u32 as u32))), v90);
									v135 = bsl_r(v120, ceq_r(v133, R([vdupq_n_u32(0); 2])), v118);
									(v138, v139) = (v135, v133);
									break 'b17;
								} else {
									(v138, v139) = (v118, v90);
									break 'b17;
								}
							}
							'b20: {
								v140 = v138;
								v141 = and_r(v100, v140);
								v142 = any(&v141);
								if v142 {
									v144 = lda_u32(a3, v141);
									v148 = add64(v110, mul64(cat_w(add_r(splat(160u32 as u32), v144), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v149 = lda_u32(v148, v141);
									sta_u32(v148, v141, add_r(v149, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v154 = bic_r(v100, v140);
								if v142 {
									v157 = lda_u32(add64(a3, splat64(16u64 as u64)), v141);
									v160 = add64(splat64(a2 as u64), cat_w(mul_r(v89, v157), R([vdupq_n_u32(0); 2])));
									v161 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v50 as u64); 8], &v141, 176);
									v163 = i8fcaf23dec8b0f7d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v141, v161, v160);
									v164 = bsl_r(v141, v163, v91);
									v167 = v164;
									break 'b23;
								} else {
									v167 = v91;
									break 'b23;
								}
							}
							v168 = bsl_r(v154, splat(0u32 as u32), v167);
							v169 = (l64(v110)[first(&v100)] as u64);
							v170 = (words2(v168)[first(&v100)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v169, a3, v170);
							v172 = bic_r(v100, v58);
							v173 = any(&v172);
							if v173 {
								v176 = bsl_r(v172, add_r(v89, splat(1u32 as u32)), v89);
								(v88, v89, v90, v91) = (v172, v176, v139, v168);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ifb13e855cf103245(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_join_scan_items`'s chunk of every lane.
pub(super) unsafe fn i4aa5677d5c4f77f1(cx: Cx) {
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
	i2d1bf8fce3896e20(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_entry`, called.
pub(super) unsafe fn i4aa7c36e865c152f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i46e7b84bdbbd25cd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_places_inner`, called.
pub(super) unsafe fn i4ab825a110c976a7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v195: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v216: R<4>;
	let mut v220: R<4>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v228: R<4>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v236: R<4>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v247: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v263: R<4>;
	let mut v264: u64;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v278: R<4>;
	let mut v282: R<4>;
	let mut v275: R<4>;
	let mut v288: R<4>;
	let mut v292: R<4>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<4>;
	let mut v308: R<4>;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v320: R<4>;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v331: R<4>;
	let mut v335: R<4>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 144896);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 216);
				v112 = fla(cx.fp as u64 + 26880, 216);
				ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 147968, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 147968), iota(0), 216), &v99, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v99, 216);
				v117 = fla(cx.fp as u64 + 33792, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20180, 216);
				v122 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v123 = fla(cx.fp as u64 + 35840, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 131072, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38144, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 128000, 64);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 41472, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				} else {
					ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 154112, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 38168, 104);
				v172 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 38172, 104);
				v174 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 216);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
				v183 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v182);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 45056, 480);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						} else {
							i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v195, v140);
							v220 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v191, 480);
							break 'b22;
						}
					}
					ifdcdb6b98ce91b16(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					ib254508e8824f7d3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 60416, 216);
				v229 = any(&v157);
				if v229 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v236 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 60416)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 67328, 216);
				if v229 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v247 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 74240, 480);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						} else {
							i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, v264, v140);
							v282 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v260, 480);
							break 'b37;
						}
					}
					i18368f34ca522135(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 89600, 216);
				if v229 {
					i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				} else {
					i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154);
					v292 = fla(cx.fp as u64 + 143872, 216);
					cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 89600)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 96512, 480);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				} else {
					i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v99, v154, v140);
					v308 = fla(cx.fp as u64 + 165376, 480);
					cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v99, 480);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 111872, 480);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					} else {
						i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, v321, v140);
						v335 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v317, 480);
						break 'b48;
					}
				}
				i23add6a4b0c25a36(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_source_write_items`'s chunk of every lane.
pub(super) unsafe fn i4afae249da890cb5(cx: Cx) {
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
	i9bd3c84283519bc1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc_inner`, called.
pub(super) unsafe fn i4b3bc081a68bed12(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v209: R<4>;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73728);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 216);
					v124 = fla(cx.fp as u64 + 26880, 216);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v120, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v120, 216);
					v131 = fla(cx.fp as u64 + 33792, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20180, 216);
					v136 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v137 = fla(cx.fp as u64 + 35840, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59904, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 38144, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56832, 64);
					cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 41472, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 82944, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44800, 360);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i31a07c89d030b6c1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					} else {
						id6fb7d4026ccd2f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v170, v187, v192, v197);
						v209 = fla(cx.fp as u64 + 89088, 360);
						cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v120, 360);
						break 'b18;
					}
				}
				i0dbd153b1545b401(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v120, v186, v91);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i542d38d0be020600(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `consolidate_ranges_inner`, called.
pub(super) unsafe fn i4b3ebe7ff6452ea3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<4>;
	let mut v152: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<4>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v200: R<4>;
	let mut v201: u64;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v213: R<4>;
	let mut v214: bool;
	let mut v227: R<4>;
	let mut v231: R<4>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v242: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v258: R<4>;
	let mut v259: u64;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v272: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	v7 = k;
	v45 = (l64(a3)[first(&v7)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v7, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 100864);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v7, v59);
		v61 = bic_r(v7, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words2(v57)[first(&v61)] as u32);
				v67 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(8u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				'b12: {
					v125 = fla(cx.fp as u64 + 19968, 216);
					v126 = fla(cx.fp as u64 + 26880, 216);
					v127 = (l64(v74)[first(&v122)] as u64);
					v128 = (l64(v80)[first(&v122)] as u64);
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v127, v128, true);
					v130 = fla(cx.fp as u64 + 103936, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v122, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v122, 216);
					v133 = fla(cx.fp as u64 + 33792, 64);
					v134 = add64(v74, splat64(4u64 as u64));
					v135 = lda_u32(v134, v122);
					v136 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v135);
					v137 = fla(cx.fp as u64 + 20180, 216);
					v138 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v139 = fla(cx.fp as u64 + 35840, 64);
					v140 = (l64(v136)[first(&v122)] as u64);
					v142 = eq64(v136, splat64(v140 as u64));
					v143 = bic_r(v122, v142);
					v144 = any(&v143);
					if v144 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v136, v138);
						v148 = fla(cx.fp as u64 + 87040, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v122, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v140, v138);
						v152 = fla(cx.fp as u64 + 87040, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v122, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v122, 64);
					v156 = lda_u32(v134, v122);
					v157 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v156);
					v158 = fla(cx.fp as u64 + 38144, 104);
					v160 = lda_u32(add64(v74, splat64(12u64 as u64)), v122);
					v161 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v51, v160);
					v162 = fla(cx.fp as u64 + 83968, 64);
					cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v122, 64);
					v164 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
					v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v122);
					v167 = fla(cx.fp as u64 + 41472, 104);
					v168 = (l64(v161)[first(&v122)] as u64);
					v170 = eq64(v161, splat64(v168 as u64));
					v171 = bic_r(v122, v170);
					v172 = (l64(v125)[first(&v122)] as u64);
					v174 = eq64(v125, splat64(v172 as u64));
					v175 = bic_r(v122, v174);
					v176 = orr_r(v171, v175);
					v177 = any(&v176);
					if v177 {
						i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v161, v125, v166);
						v180 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v122, 104);
						break 'b15;
					} else {
						ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v168, v172, v166);
						v184 = fla(cx.fp as u64 + 110080, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v122, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v122, 104);
					v188 = fla(cx.fp as u64 + 83968, 216);
					cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v122, 216);
					v190 = fla(cx.fp as u64 + 84152, 216);
					v191 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
					v193 = lda_u32(add64(v191, splat64(0u64 as u64)), v122);
					v196 = clt_r(v93, add_r(v193, splat(8u32 as u32)));
					v197 = and_r(v122, v196);
					v198 = any(&v197);
					if v198 {
						'b21: {
							v200 = fla(cx.fp as u64 + 44800, 288);
							v201 = (l64(v125)[first(&v197)] as u64);
							v203 = eq64(v125, splat64(v201 as u64));
							v204 = bic_r(v197, v203);
							v205 = (l64(v157)[first(&v197)] as u64);
							v207 = eq64(v157, splat64(v205 as u64));
							v208 = bic_r(v197, v207);
							v209 = orr_r(v204, v208);
							v210 = any(&v209);
							if v210 {
								i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v125, v157);
								v217 = fla(cx.fp as u64 + 109056, 288);
								cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v197, 288);
								break 'b21;
							} else {
								i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v201, v205);
								v221 = fla(cx.fp as u64 + 109056, 288);
								cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v197, 288);
								break 'b21;
							}
						}
						ieb1e11fc66adf3dc(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v197, v157, v158, v200, v93);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					v213 = fla(cx.fp as u64 + 54016, 216);
					v214 = any(&v175);
					if v214 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v125);
						v227 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b24;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v172);
						v231 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b24;
					}
				}
				'b27: {
					v234 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
					v235 = fla(cx.fp as u64 + 60928, 216);
					if v214 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v125);
						v238 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b27;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v122, v172);
						v242 = fla(cx.fp as u64 + 99840, 216);
						cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v122, 216);
						break 'b27;
					}
				}
				v246 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v247 = add_r(v234, v246);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v122, 64);
				v249 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v251 = lda_u32(add64(v249, splat64(4u64 as u64)), v122);
				v254 = clt_r(v93, mul_r(v247, v251));
				v255 = and_r(v122, v254);
				v256 = any(&v255);
				if v256 {
					'b32: {
						v258 = fla(cx.fp as u64 + 67840, 480);
						v259 = (l64(v125)[first(&v255)] as u64);
						v261 = eq64(v125, splat64(v259 as u64));
						v262 = bic_r(v255, v261);
						v263 = (l64(v157)[first(&v255)] as u64);
						v265 = eq64(v157, splat64(v263 as u64));
						v266 = bic_r(v255, v265);
						v267 = orr_r(v262, v266);
						v268 = any(&v267);
						if v268 {
							i115eab290ae24c7d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v125, v157);
							v272 = fla(cx.fp as u64 + 121344, 480);
							cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v255, 480);
							break 'b32;
						} else {
							i9df5c39976b94d92(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v259, v263);
							v276 = fla(cx.fp as u64 + 121344, 480);
							cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v255, 480);
							break 'b32;
						}
					}
					v279 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v280 = fla(cx.fp as u64 + 38168, 104);
					v281 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
					v282 = fla(cx.fp as u64 + 38172, 104);
					v283 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
					v285 = lda_u32(add64(v279, splat64(36u64 as u64)), v255);
					v287 = cne_r(v285, splat(0u32 as u32));
					v288 = bic_r(v255, v287);
					i7b54d85177583fa2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v255, v157, v158, v258, bsl_r(v288, v281, v283), v93);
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
		i9a73f2a8f7b4d8a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `runs_get`, called.
pub(super) unsafe fn i4b9a088fde59c692(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `wave_seed_open_items_inner`, called.
pub(super) unsafe fn i4ba46cbd890666e3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v153: R<2>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	v6 = k;
	v37 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(add64(v72, splat64(0u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(4u64 as u64)), v75, splat(0u32 as u32));
						sta_u32(add64(v72, splat64(8u64 as u64)), v75, splat(0u32 as u32));
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v87, v88, v89, v90) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v91 = any(&v87);
					if v91 {
						v96 = lda_u32(add64(a3, splat64(8u64 as u64)), v87);
						v98 = clt_r(v88, v96);
						v99 = and_r(v87, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v106 = mul_r(v88, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v108 = mul64(cat_w(v106, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v109 = add64(splat64(a4 as u64), v108);
								v110 = add64(splat64(a5 as u64), v108);
								v111 = lda_u32(a3, v99);
								v116 = lda_u32(add64(v109, mul64(cat_w(add_r(splat(32u32 as u32), v111), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v99);
								v117 = cne_r(v116, splat(0u32 as u32));
								v118 = v117;
								v119 = and_r(v99, v118);
								v120 = any(&v119);
								if v120 {
									v124 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v119, v106), 4);
									v125 = cne_r(v124, splat(0u32 as u32));
									v126 = v125;
									v127 = bic_r(v119, v126);
									v129 = ld_u32(base_on(&v127, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v127, v106), 4);
									v132 = bsl_r(v119, orr_r(v125, cne_r(v129, splat(0u32 as u32))), v89);
									v134 = bsl_r(v119, ceq_r(v132, R([vdupq_n_u32(0); 2])), v117);
									(v137, v138) = (v134, v132);
									break 'b17;
								} else {
									(v137, v138) = (v117, v89);
									break 'b17;
								}
							}
							'b20: {
								v139 = v137;
								v140 = and_r(v99, v139);
								v141 = any(&v140);
								if v141 {
									v143 = lda_u32(a3, v140);
									v147 = add64(v109, mul64(cat_w(add_r(splat(160u32 as u32), v143), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v148 = lda_u32(v147, v140);
									sta_u32(v147, v140, add_r(v148, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v153 = bic_r(v99, v139);
								if v141 {
									v155 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v140, 176);
									v157 = bsl_r(v140, splat(1u32 as u32), v90);
									v160 = v157;
									break 'b23;
								} else {
									v160 = v90;
									break 'b23;
								}
							}
							v161 = bsl_r(v153, splat(0u32 as u32), v160);
							v162 = (l64(v109)[first(&v99)] as u64);
							v163 = (words2(v161)[first(&v99)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v162, a3, v163);
							v165 = bic_r(v99, v57);
							v166 = any(&v165);
							if v166 {
								v169 = bsl_r(v165, add_r(v88, splat(1u32 as u32)), v88);
								(v87, v88, v89, v90) = (v165, v169, v138, v161);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i7f71a7ef51768aa2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `room_add`, called.
pub(super) unsafe fn i4bbffffb7848817f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	v0 = k;
	v12 = (l64(a2)[first(&v0)] as u64);
	v14 = eq64(a2, splat64(v12 as u64));
	v15 = bic_r(v0, v14);
	v16 = any(&v15);
	if v16 {
		v18 = (cx.fp as u64 + 2560);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 16);
		(((v18 as u64)) as *mut u32).write_unaligned(0u32);
		v21 = (cx.fp as u64 + 2564);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v23 = (cx.fp as u64 + 2568);
		(((v23 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (cx.fp as u64 + 2572);
		(((v25 as u64)) as *mut u32).write_unaligned(0u32);
		v27 = i28bec4f40807090b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v18);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v0, v29);
		v31 = bic_r(v0, v30);
		v32 = any(&v31);
		if v32 {
			v36 = add_r(v27, splat(24u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v36), 1);
			(v42, v43) = (v31, splat(0u32 as u32));
			'l5: loop {
				v44 = any(&v42);
				if v44 {
					v46 = clt_r(v43, v39);
					v49 = and_r(v46, clt_r(v43, splat(9u32 as u32)));
					v50 = and_r(v42, v49);
					v51 = any(&v50);
					if v51 {
						v56 = add64(a2, mul64(cat_w(v43, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v57 = add_r(v27, splat(32u32 as u32));
						v59 = add_r(v57, mul_r(splat(4u32 as u32), v43));
						v62 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v59), 1);
						v63 = lda_u32(v56, v50);
						sta_u32(v56, v50, add_r(v63, v62));
						v66 = bic_r(v50, v30);
						v67 = any(&v66);
						if v67 {
							v71 = bsl_r(v66, add_r(v43, splat(1u32 as u32)), v43);
							(v42, v43) = (v66, v71);
							continue 'l5;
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
		i97dc60d279b27878(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, v12);
		return ;
	}
}

/// `delta_first`, called.
pub(super) unsafe fn i4bd5df363171e283(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4)] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn i4bd6fcee000642b9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	v1 = k;
	v10 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i986bb4d2486b0c8b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `merge_header_items`'s chunk of every lane.
pub(super) unsafe fn i4bea041699d16d3c(cx: Cx) {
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
	iaad33e7c61e7808a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys_items_n`, called.
pub(super) unsafe fn i4bf70fa45fd59302(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			i8e00af3957d9e6cb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ic0b26129d5253967(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
	v72 = cne_r(v70, splat(0u32 as u32));
	v73 = bic_r(v2, v72);
	v74 = fla(cx.fp as u64 + 25676, 104);
	v75 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
	v76 = mul_r(splat(2u32 as u32), v75);
	v77 = fla(cx.fp as u64 + 25692, 104);
	v78 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
	return bsl_r(v73, mul_r(v76, v78), splat(0u32 as u32));
}

/// `order_rank_items_inner`, called.
pub(super) unsafe fn i4c2bb9ec744775ac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 2])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 2])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = iab78d476c5b6826f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words2(v177)[first(&v101)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iacd65d02d89deaa6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_change_clear_inner`, called.
pub(super) unsafe fn i4c35cd4d204df620(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v112: u64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v151: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v168: u32;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v180: u32;
	let mut v182: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = v70.wrapping_add(60u64);
				v113 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v133 = clt_r(v81, splat(v131 as u32));
				v134 = and_r(v100, v133);
				v135 = any(&v134);
				if v135 {
					v137 = v67.wrapping_add(8u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
					v140 = (((v137 as u64)) as *const u32).read_unaligned();
					v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
					v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
					{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v151 = (((v112 as u64)) as *const u32).read_unaligned();
				if ((((v151.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v157 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v157);
					v160 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v161 = 320u32.wrapping_add(v160);
					v163 = (((v158.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_sub(v163).checked_div(4u32).unwrap_or(0);
					v168 = v165;
					break 'b19;
				} else {
					v168 = 0u32;
					break 'b19;
				}
			}
			v170 = clt_r(v81, splat(v168 as u32));
			v171 = and_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = v67.wrapping_add(16u64);
				v175 = (((v174 as u64)) as *const u32).read_unaligned();
				v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v175);
				v177 = (((v174 as u64)) as *const u32).read_unaligned();
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v171, v53, v177);
				v180 = (((v178.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v182); stj_u32(v171, splat(0u32 as u32), |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_ranks_items_n`, called.
pub(super) unsafe fn i4c3e925c8b35d47a(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v59: R<4>;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: u64;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	'b5: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a3)[first(&v3)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					i8b684ae52a7876f5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
					break 'b6;
				} else {
					ib1943b26aa590511(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v3, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v3)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v3, v50);
				v52 = any(&v51);
				if v52 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v44, v46);
					v55 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, v48, v46);
					v59 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v3, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v3, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
			v67 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v3);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v3, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v77 = lda_u32(add64(v75, splat64(20u64 as u64)), v72);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
					v79 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v81 = lda_u32(add64(v79, splat64(0u64 as u64)), v72);
					v83 = cgt_r(v77, v81);
					v84 = bic_r(v72, v83);
					v85 = bsl_r(v84, v81, v77);
					v86 = fla(cx.fp as u64 + 25600, 216);
					v87 = (l64(v24)[first(&v72)] as u64);
					v89 = eq64(v24, splat64(v87 as u64));
					v90 = bic_r(v72, v89);
					v91 = any(&v90);
					if v91 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v95 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v87);
						v99 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v102 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v103 = fla(cx.fp as u64 + 32512, 216);
					if v91 {
						i7470468d9df600cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v106 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						i7f2c843d01f41e2e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v87);
						v110 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v114 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v115 = add_r(v102, v114);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
				v117 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v119 = lda_u32(add64(v117, splat64(4u64 as u64)), v72);
				v120 = mul_r(v115, v119);
				v122 = cgt_r(v85, v120);
				v123 = bic_r(v72, v122);
				v125 = bsl_r(v72, bsl_r(v123, v120, v85), splat(0u32 as u32));
				v30 = v125;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = id4df6ee07ebbfdfa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `po_admitted`, called.
pub(super) unsafe fn i4c5b83a0bd4fdce1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v54: R<2>;
	let mut v61: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v105: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i1c39a3355055effe(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i5e8c2a4e1949c34f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla(cx.fp as u64 + 10240, 368);
			v46 = fla(cx.fp as u64 + 22016, 368);
			id4c4d36638eb6c39(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64 + 66560);
			cpy(at((cx.fp as u64 + 22016), iota(0), 368), [(v48 as u64); 8], &v35, 368);
			cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v35, 368);
			v51 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59, v60) = (v35, v51, v34, splat(v18 as u32), splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v61 = any(&v56);
					if v61 {
						v69 = cne_r(v57, splat(4294967295u32 as u32));
						v70 = and_r(v56, v69);
						v71 = any(&v70);
						if v71 {
							'b17: {
								v74 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v70, a0, v20, v57, 2u32);
								v76 = ne64(v74, v38);
								v77 = and_r(v70, v76);
								v78 = bic_r(v70, v77);
								v79 = bic_r(v78, v58);
								v80 = any(&v79);
								if v80 {
									'b18: {
										v83 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 3u32);
										v84 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, v20, v57, 4u32);
										v85 = eq64(v83, splat64(v41 as u64));
										v86 = eq64(v83, splat64(v44 as u64));
										v87 = v86;
										v88 = and_r(v79, v87);
										v89 = bic_r(v79, v87);
										v90 = any(&v88);
										if v90 {
											v99 = i9c0e891a44823293(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v88, a0, a1, v84, a3);
											v101 = bsl_r(v88, and_r(v99, splat(1)), v59);
											v104 = v101;
											break 'b18;
										} else {
											v104 = v59;
											break 'b18;
										}
									}
									'b23: {
										v105 = any(&v89);
										if v105 {
											v107 = i2e6883f295078a38(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v89, a0, a1, a2, a3, true, v85, v84);
											v109 = bsl_r(v89, and_r(v107, splat(1)), v104);
											v112 = v109;
											break 'b23;
										} else {
											v112 = v104;
											break 'b23;
										}
									}
									v113 = cne_r(v112, R([vdupq_n_u32(0); 2]));
									v114 = i2e6883f295078a38(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v79, a0, a1, a2, a3, false, v85, v84);
									v116 = orr_r(v114, and_r(v86, v113));
									v119 = and_r(ceq_r(v113, R([vdupq_n_u32(0); 2])), v116);
									v120 = and_r(v79, v119);
									v121 = bsl_r(v120, splat(if false { u32::MAX } else { 0 }), v60);
									v122 = orr_r(v58, v120);
									(v93, v94, v95) = (v122, v112, v121);
									break 'b17;
								} else {
									(v93, v94, v95) = (v58, v59, v60);
									break 'b17;
								}
							}
							v96 = bic_r(v70, v93);
							v97 = any(&v96);
							if v97 {
								v124 = i2dcfbd713bfa3230(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v96, v45);
								v125 = bsl_r(v96, v124, v57);
								(v56, v57, v58, v59, v60) = (v96, v125, v93, v94, v95);
								continue 'l6;
							} else {
								(v63, v64) = (v93, v95);
								break 'b12;
							}
						} else {
							(v63, v64) = (v58, v60);
							break 'b12;
						}
					} else {
						(v63, v64) = (v58, v60);
						break 'b12;
					}
				}
				v65 = bic_r(v35, v63);
				v66 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v64);
				v54 = v66;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `merge_count_items_inner`, called.
pub(super) unsafe fn i4c772bc2a6a55e62(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v37: u32;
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<2>;
	let mut v146: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 2])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = ibf855cd9a3af8ec1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words2(v155)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `house_hash_items`'s chunk of every lane.
pub(super) unsafe fn i4c8dac1b823d28e7(cx: Cx) {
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
	i6f18a2d5e96bcb18(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

