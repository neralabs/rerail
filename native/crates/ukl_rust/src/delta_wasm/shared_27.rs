//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68e0e0bfcd609572(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<4>;
	let mut v163: u64;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v180: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 7] as u64);
				v71 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v62, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v62, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v62, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v62, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 8], &v116, 176);
								v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v150 = (l64(v147)[first(&v116) & 7] as u64);
								i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v143, v146, true);
								v152 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v152 as u64); 8], &v116, 216);
								v155 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v156 = bsl_r(v116, v155, v85);
								v157 = v143.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v158);
								v160 = (words2(v156)[first(&v116) & 7] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 8], &v116, 64);
								v166 = ld_u32(((cx.fp as u64).wrapping_add(43776).wrapping_add(12u64)) as *const u8, iota(0), 64);
								v167 = bsl_r(v116, v166, v86);
								v168 = (((v157 as u64)) as *const u32).read_unaligned();
								v169 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v116, v150, v168);
								v170 = (words2(v167)[first(&v116) & 7] as u32);
								(v173, v174, v175) = (v170, v156, v167);
								break 'b25;
							} else {
								(v173, v174, v175) = (v45, v85, v86);
								break 'b25;
							}
						}
						v177 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v62) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v93, a3, v177);
						if v63 {
							v180 = v84.wrapping_add(1u32);
							if v63 {
								if ((v180 < v48)) {
									(v84, v85, v86) = (v180, v174, v175);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68ea6e5d3e405f64(cx: Cx) {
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
	ibb87b8cc30c65a0c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68f35fbfee7c7957(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(14336);
		i45df7419d53e68e4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, v21, v17);
		v24 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `i128_max`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i68fff89bdf0423e8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a1, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = lda_u64(a1, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v7, v23);
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6934324dcb604e5e(cx: Cx) {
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
	i1b4dd5ebbead209d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i69406a8f205adf3f(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words2(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words2(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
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
								v62 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v58, a0, v17, v46, 2u32);
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v65, a0, v17, v46, 3u32);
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
									v79 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v76, a0, v17, v46, 4u32);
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
									v89 = i385239220fe29495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, a0, v17, v46, 5u32);
									v91 = bsl_r(v86, (lo::<2, 4>(v89)), v47);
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
								v100 = ia17054bbfa63e32c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, v21);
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

/// `phase_dscan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i696b48658d0e7cd8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u64) {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v30: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v74: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v93: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	v2 = k;
	v13 = 0u64;
	v16 = lda_u64(a0, v2);
	v18 = lda_u32(add64(v16, splat64(0u64 as u64)), v2);
	v21 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v18, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v38 = clt_r(splat(v24 as u32), v21);
				v39 = and_r(v23, v38);
				v40 = any(&v39);
				if v40 {
					'b11: {
						v43 = add_r(splat(v24 as u32), a2);
						v45 = clt_r(v43, v21);
						v46 = and_r(v39, v45);
						v47 = bic_r(v39, v45);
						v48 = lda_u64(a1, v46);
						v49 = add64(a1, splat64(12u64 as u64));
						v50 = lda_u32(v49, v46);
						v51 = mul_r(splat(8u32 as u32), v43);
						v55 = lda_u64(add64(v48, cat_w(add_r(v50, v51), R([vdupq_n_u32(0); 2]))), v46);
						v56 = bsl_w(v47, splat64(0u64 as u64), v55);
						v57 = fla((cx.fp as u64).wrapping_add(7936), 16);
						ic1833e64f41c2fb8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v39, v56, a2, a3, a4);
						v59 = fla((cx.fp as u64).wrapping_add(12288), 16);
						cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(12288), &v39, 16);
						v62 = ld_u64(((cx.fp as u64).wrapping_add(7936).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v64 = ld_u64(((cx.fp as u64).wrapping_add(7936).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v65 = bsl_w(v39, v62, v25);
						v66 = bsl_w(v39, v64, v26);
						v67 = any(&v46);
						if v67 {
							v70 = lda_u64(a1, v46);
							v71 = lda_u32(v49, v46);
							v74 = add64(v70, cat_w(add_r(v71, v51), R([vdupq_n_u32(0); 2])));
							sta_u64(v74, v46, add64(v27, v65));
							break 'b11;
						} else {
							break 'b11;
						}
					}
					v80 = bsl_w(v39, add64(v27, v66), v27);
					if v40 {
						v82 = v24.wrapping_add(a3);
						(v23, v24, v25, v26, v27) = (v39, v82, v65, v66, v80);
						continue 'l1;
					} else {
						v30 = v80;
						break 'b6;
					}
				} else {
					v30 = v27;
					break 'b6;
				}
			} else {
				v30 = v27;
				break 'b6;
			}
		}
		v32 = cne_r(a2, splat(0u32 as u32));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v85 = lda_u64(a1, v34);
			v87 = lda_u32(add64(a1, splat64(12u64 as u64)), v34);
			sta_u64(add64(v85, cat_w(add_r(v87, mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v34, v30);
			v93 = lda_u64(a0, v34);
			sta_u64(add64(v93, splat64(40u64 as u64)), v34, v30);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i69b4935881b6d772(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = ib6c26d9fd91987c3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = iae51bac1cbc250cc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6a035269a4fed81a(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v24: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: i64;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v194: R<2>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v232: R<4>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v261: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v443: R<2>;
	let mut v444: u32;
	let mut v445: R<4>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v452: bool;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v334: u32;
	let mut v338: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v466: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v388: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v426: u32;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v1338: R<2>;
	let mut v1339: bool;
	let mut v391: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v398: R<2>;
	let mut v410: R<4>;
	let mut v411: R<4>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: bool;
	let mut v1389: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v1395: R<2>;
	let mut v1396: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	let mut v1397: R<2>;
	let mut v1398: bool;
	let mut v505: R<2>;
	let mut v503: R<2>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v1443: R<2>;
	let mut v1444: u32;
	let mut v1445: R<2>;
	let mut v1446: R<2>;
	let mut v1447: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v736: R<2>;
	let mut v1448: bool;
	let mut v512: bool;
	let mut v737: R<4>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v740: R<4>;
	let mut v742: R<2>;
	let mut v743: R<4>;
	let mut v744: R<4>;
	let mut v745: R<4>;
	let mut v746: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1459: bool;
	let mut v1450: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v514: R<2>;
	let mut v752: R<4>;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v768: R<2>;
	let mut v1463: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1468: R<2>;
	let mut v1469: R<2>;
	let mut v1470: bool;
	let mut v1453: R<2>;
	let mut v1454: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v593: R<2>;
	let mut v594: u32;
	let mut v595: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: bool;
	let mut v1473: R<4>;
	let mut v1474: R<4>;
	let mut v1475: R<2>;
	let mut v1476: R<2>;
	let mut v1478: R<2>;
	let mut v1480: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v1483: bool;
	let mut v1486: R<2>;
	let mut v1487: R<2>;
	let mut v1488: R<2>;
	let mut v1571: R<2>;
	let mut v1573: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v543: R<2>;
	let mut v544: bool;
	let mut v547: R<2>;
	let mut v596: bool;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v1492: R<4>;
	let mut v1493: R<2>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: R<2>;
	let mut v1499: R<2>;
	let mut v1500: R<2>;
	let mut v1506: R<2>;
	let mut v1507: R<2>;
	let mut v1510: R<2>;
	let mut v1511: R<2>;
	let mut v1512: R<2>;
	let mut v1513: R<2>;
	let mut v1489: R<2>;
	let mut v1490: bool;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v548: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v598: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v1515: R<2>;
	let mut v1516: R<2>;
	let mut v1517: R<2>;
	let mut v1518: R<2>;
	let mut v1519: R<2>;
	let mut v1521: R<2>;
	let mut v1522: R<2>;
	let mut v1523: R<2>;
	let mut v1524: R<2>;
	let mut v1525: R<2>;
	let mut v1526: bool;
	let mut v1562: u32;
	let mut v557: R<2>;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v600: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: bool;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v804: u32;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v1335: u32;
	let mut v1530: R<2>;
	let mut v1546: R<4>;
	let mut v1547: R<4>;
	let mut v1554: R<4>;
	let mut v1555: R<4>;
	let mut v567: R<2>;
	let mut v576: R<2>;
	let mut v569: R<4>;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v558: R<2>;
	let mut v559: u64;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: bool;
	let mut v626: u32;
	let mut v629: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v639: R<2>;
	let mut v640: bool;
	let mut v810: bool;
	let mut v577: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v647: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v648: R<4>;
	let mut v649: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: bool;
	let mut v826: R<4>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v590: u32;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: u32;
	let mut v663: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v664: bool;
	let mut v848: R<4>;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v666: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v859: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v863: u32;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v670: R<2>;
	let mut v673: R<2>;
	let mut v886: R<2>;
	let mut v887: u32;
	let mut v888: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v889: bool;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v910: bool;
	let mut v891: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v965: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v972: bool;
	let mut v975: R<2>;
	let mut v976: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v703: R<4>;
	let mut v914: R<2>;
	let mut v917: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v984: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v990: bool;
	let mut v980: R<2>;
	let mut v981: R<2>;
	let mut v982: bool;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v726: R<2>;
	let mut v704: R<4>;
	let mut v709: R<2>;
	let mut v711: R<2>;
	let mut v713: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: bool;
	let mut v993: R<2>;
	let mut v994: R<2>;
	let mut v995: bool;
	let mut v998: R<2>;
	let mut v1028: R<2>;
	let mut v1031: R<2>;
	let mut v1032: R<2>;
	let mut v1033: bool;
	let mut v727: R<4>;
	let mut v729: u32;
	let mut v926: R<4>;
	let mut v927: R<2>;
	let mut v929: R<2>;
	let mut v930: R<2>;
	let mut v931: R<2>;
	let mut v932: bool;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1018: R<2>;
	let mut v1001: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v1010: R<2>;
	let mut v1037: R<2>;
	let mut v1038: R<2>;
	let mut v1039: bool;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v941: R<2>;
	let mut v1021: R<2>;
	let mut v1022: R<2>;
	let mut v1025: R<2>;
	let mut v1019: R<2>;
	let mut v1095: R<2>;
	let mut v1096: R<2>;
	let mut v1098: R<2>;
	let mut v1099: R<2>;
	let mut v1101: R<2>;
	let mut v1102: R<2>;
	let mut v1106: R<2>;
	let mut v1109: R<2>;
	let mut v1053: R<4>;
	let mut v1066: R<4>;
	let mut v1068: R<2>;
	let mut v1076: R<4>;
	let mut v1077: R<4>;
	let mut v1084: R<4>;
	let mut v1194: R<2>;
	let mut v1195: u32;
	let mut v1196: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v1026: R<2>;
	let mut v1111: R<2>;
	let mut v1112: R<2>;
	let mut v1113: bool;
	let mut v1197: bool;
	let mut v948: u32;
	let mut v1115: R<4>;
	let mut v1116: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1120: bool;
	let mut v1123: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: bool;
	let mut v1199: R<2>;
	let mut v1130: R<4>;
	let mut v1131: R<2>;
	let mut v1133: R<2>;
	let mut v1134: R<2>;
	let mut v1135: bool;
	let mut v1125: R<2>;
	let mut v1126: R<2>;
	let mut v1127: R<2>;
	let mut v1128: bool;
	let mut v1221: R<4>;
	let mut v1222: R<2>;
	let mut v1223: R<2>;
	let mut v1225: R<2>;
	let mut v1229: R<4>;
	let mut v1232: R<2>;
	let mut v1233: R<2>;
	let mut v1234: bool;
	let mut v1209: R<2>;
	let mut v1211: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1143: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<2>;
	let mut v1147: R<2>;
	let mut v1148: R<2>;
	let mut v1149: bool;
	let mut v1176: R<2>;
	let mut v1179: R<2>;
	let mut v1237: R<4>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1242: R<2>;
	let mut v1243: R<2>;
	let mut v1244: R<2>;
	let mut v1245: R<2>;
	let mut v1250: R<4>;
	let mut v1251: R<2>;
	let mut v1252: R<2>;
	let mut v1253: bool;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1153: R<2>;
	let mut v1155: R<2>;
	let mut v1156: R<2>;
	let mut v1158: R<2>;
	let mut v1159: R<2>;
	let mut v1161: R<2>;
	let mut v1162: R<2>;
	let mut v1167: R<2>;
	let mut v1170: R<2>;
	let mut v1184: R<2>;
	let mut v1185: R<2>;
	let mut v1186: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1189: R<2>;
	let mut v1190: R<2>;
	let mut v1296: R<2>;
	let mut v1297: R<2>;
	let mut v1298: R<2>;
	let mut v1299: R<2>;
	let mut v1300: R<2>;
	let mut v1301: R<2>;
	let mut v1302: bool;
	let mut v1258: R<2>;
	let mut v1260: R<2>;
	let mut v1263: R<2>;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v1279: R<4>;
	let mut v1280: R<4>;
	let mut v1287: R<4>;
	let mut v1288: R<4>;
	let mut v1293: R<2>;
	let mut v1294: bool;
	let mut v1171: R<2>;
	let mut v1172: R<2>;
	let mut v1173: R<2>;
	let mut v1306: R<2>;
	let mut v1309: R<2>;
	let mut v1310: R<2>;
	let mut v1311: R<2>;
	let mut v1312: bool;
	let mut v1332: u32;
	let mut v1315: R<2>;
	let mut v1318: R<2>;
	let mut v1319: bool;
	let mut v1322: R<2>;
	let mut v1323: R<2>;
	let mut v1326: R<2>;
	let mut v1329: R<2>;
	'b5: {
		v24 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v43 = 0i64;
		v59 = (l64(a0)[first(&v24) & 7] as u64);
		v61 = eq64(a0, splat64(v59 as u64));
		v62 = bic_r(v24, v61);
		v63 = (l64(a1)[first(&v24) & 7] as u64);
		v65 = eq64(a1, splat64(v63 as u64));
		v66 = bic_r(v24, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(a5)[first(&v24) & 7] as u64);
		v70 = eq64(a5, splat64(v68 as u64));
		v71 = bic_r(v24, v70);
		v72 = orr_r(v67, v71);
		v73 = any(&v72);
		if v73 {
			v75 = i94958e2e818b194b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
			v77 = ceq_r(v75, splat(4294967295u32 as u32));
			v78 = and_r(v24, v77);
			v79 = bic_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v86 = add64(a0, splat64(176u64 as u64));
				v87 = lda_u32(v86, v79);
				v88 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v87, a2, splat(0u32 as u32));
				v89 = lda_u32(v86, v79);
				v90 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v89, a2, splat(1u32 as u32));
				v91 = lda_u32(v86, v79);
				v92 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v91, a2, splat(2u32 as u32));
				v93 = ib58aabe68a35d2ce(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, a1, v88, v90);
				v95 = lda_u32(add64(a1, splat64(436u64 as u64)), v79);
				v96 = cat_w(v95, R([vdupq_n_u32(0); 2]));
				v98 = lda_u32(add64(a1, splat64(432u64 as u64)), v79);
				v99 = cat_w(v98, R([vdupq_n_u32(0); 2]));
				v101 = lda_u32(add64(a1, splat64(440u64 as u64)), v79);
				v102 = cat_w(v101, R([vdupq_n_u32(0); 2]));
				v103 = fla((cx.fp as u64).wrapping_add(12544), 4);
				v104 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
				{ let i = words2(iota(0)); stj_u32(v79, v104, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				(v108, v109, v110, v111, v112, v113, v114, v115) = (v79, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v116 = any(&v108);
						if v116 {
							v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
							v156 = cne_r(v154, splat(4294967295u32 as u32));
							v157 = and_r(v108, v156);
							v158 = any(&v157);
							if v158 {
								v161 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v162 = add64(a0, splat64(180u64 as u64));
								v163 = lda_u32(v162, v157);
								v164 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v163, v161, splat(2u32 as u32));
								v165 = bsl_w(v157, v164, v109);
								v166 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v167 = lda_u32(v162, v157);
								v168 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v157, a0, v167, v166, splat(3u32 as u32));
								v169 = bsl_w(v157, v168, v110);
								v170 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v111);
								v171 = lda_u32(v162, v157);
								v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v173 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a0, v171, v172, splat(4u32 as u32));
								v174 = if65833995c6fc834(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v157, a1, v173);
								v176 = ceq_r(v174, R([vdupq_n_u32(0); 2]));
								v177 = and_r(v157, v176);
								v179 = bsl_r(v177, add_r(v112, splat(1u32 as u32)), v112);
								v180 = cgt_r(a3, splat(0u32 as u32));
								v183 = and_r(v180, ceq_r(v179, a3));
								v184 = and_r(v177, v183);
								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
								v186 = bsl_r(v184, v185, v113);
								v187 = bsl_r(v184, v114, v115);
								v189 = bsl_r(v157, add_r(v114, splat(1u32 as u32)), v114);
								v190 = bic_r(v157, v78);
								v191 = any(&v190);
								if v191 {
									v194 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v190, a0, v88, v90, v170, v165, v169);
									{ let i = words2(iota(0)); stj_u32(v190, v194, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									(v108, v109, v110, v111, v112, v113, v114, v115) = (v190, v165, v169, v170, v179, v186, v189, v187);
									continue 'l6;
								} else {
									(v118, v119, v120, v121) = (v179, v187, v189, v186);
									break 'b11;
								}
							} else {
								(v118, v119, v120, v121) = (v112, v115, v114, v113);
								break 'b11;
							}
						} else {
							(v118, v119, v120, v121) = (v112, v115, v114, v113);
							break 'b11;
						}
					}
					'b18: {
						v122 = ceq_r(v93, R([vdupq_n_u32(0); 2]));
						v125 = and_r(v122, ceq_r(a3, add_r(v118, splat(1u32 as u32))));
						v126 = ((-1i64 as i32) as i64);
						v127 = i6425cbd36bd29bc5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v79, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64));
						v130 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v130, v79, (lo::<2, 4>(v88)));
						v135 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v135, v79, (lo::<2, 4>(v90)));
						v140 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = lo::<2, 4>(v92);
						sta_u32(v140, v79, v141);
						v145 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v146 = add64(a0, splat64(204u64 as u64));
						v147 = lda_u32(v146, v79);
						v149 = ceq_r(v147, splat(4294967295u32 as u32));
						v150 = and_r(v79, v149);
						v151 = bic_r(v79, v150);
						v152 = any(&v151);
						if v152 {
							'b19: {
								v198 = lda_u32(v146, v151);
								v199 = (words2(v198)[first(&v151) & 7] as u32);
								v200 = i3bb9bfd15b86a7c7(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v151, a0, v199, 0u32, v88);
								v202 = ceq_r(v200, splat(4294967295u32 as u32));
								v203 = bic_r(v151, v202);
								v204 = any(&v203);
								if v204 {
									v254 = lda_u32(v146, v203);
									v255 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v203, a0, v254, v200, splat(1u32 as u32));
									v257 = bsl_r(v203, (lo::<2, 4>(v255)), splat(4294967295u32 as u32));
									v260 = v257;
									break 'b19;
								} else {
									v260 = splat(4294967295u32 as u32);
									break 'b19;
								}
							}
							v261 = bsl_r(v151, v260, splat(4294967295u32 as u32));
							v207 = v261;
							break 'b18;
						} else {
							v207 = splat(4294967295u32 as u32);
							break 'b18;
						}
					}
					'b23: {
						sta_u32(v145, v79, v207);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v119);
						v215 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2])));
						v216 = v93;
						v217 = bic_r(v79, v216);
						v218 = v125;
						v219 = bic_r(v217, v218);
						sta_u32(v215, v79, bsl_r(v217, bsl_r(v219, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
						v225 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v226 = bic_r(v79, v218);
						sta_u32(v225, v79, add_r(v120, bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32))));
						v232 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v232, v79, splat(0u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, v127);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a2);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, a3);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v79, splat(0u32 as u32));
						{ let i = words2(iota(0)); stj_u32(v79, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v251 = and_r(v79, v218);
						v252 = any(&v251);
						if v252 {
							sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(7u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v141);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, v127);
							sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(511u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(4294967295u32 as u32));
							sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v251, splat(0u32 as u32));
							(v300, v301, v302, v303, v304) = (v251, 0u32, splat(0u32 as u32), v78, splat(0u32 as u32));
							'l22: loop {
								'b30: {
									v305 = any(&v300);
									if v305 {
										v314 = clt_r(splat(v301 as u32), v127);
										v315 = and_r(v300, v314);
										v316 = any(&v315);
										if v316 {
											'b40: {
												v320 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v301 as i64)) as u64));
												v322 = ceq_r(v320, splat(4294967295u32 as u32));
												v323 = and_r(v315, v322);
												v324 = bsl_r(v323, splat(8u32 as u32), v302);
												v325 = orr_r(v303, v323);
												v326 = bic_r(v315, v325);
												v327 = any(&v326);
												if v327 {
													'b46: {
														v330 = cat_w(v320, R([vdupq_n_u32(0); 2]));
														v331 = fla((cx.fp as u64).wrapping_add(14080), 8);
														v332 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v326, a0, v88, v330, v331);
														v334 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
														v338 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334) as u32)), R([vdupq_n_u32(0); 2])));
														sta_u32(v338, v326, splat(0u32 as u32));
														v341 = ceq_r(v332, splat(1u32 as u32));
														v342 = and_r(v326, v341);
														v343 = bic_r(v326, v341);
														v344 = any(&v342);
														if v344 {
															v353 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															v354 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v342, a1, a4, splat(v334 as u32), v353);
															v356 = cne_r(v354, splat(4294967295u32 as u32));
															v357 = and_r(v342, v356);
															v358 = bic_r(v342, v356);
															v359 = bsl_r(v357, splat(3u32 as u32), v332);
															v365 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v354, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v357);
															v366 = bsl_r(v357, v365, splat(0u32 as u32));
															v367 = any(&v358);
															if v367 {
																v388 = bsl_r(v358, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v366);
																(v370, v371) = (v359, v388);
																break 'b46;
															} else {
																(v370, v371) = (v359, v366);
																break 'b46;
															}
														} else {
															(v370, v371) = (v332, splat(0u32 as u32));
															break 'b46;
														}
													}
													v373 = ceq_r(v370, splat(6u32 as u32));
													v374 = and_r(v343, v373);
													v375 = bic_r(v343, v373);
													v376 = bsl_r(v374, splat(6u32 as u32), v324);
													v377 = orr_r(v325, v374);
													v379 = ceq_r(v370, splat(0u32 as u32));
													v380 = and_r(v375, v379);
													v381 = bsl_r(v380, splat(8u32 as u32), v376);
													v382 = orr_r(v377, v380);
													v383 = bic_r(v326, v382);
													v384 = any(&v383);
													if v384 {
														v391 = ceq_r(v370, splat(4u32 as u32));
														v394 = orr_r(v391, ceq_r(v370, splat(5u32 as u32)));
														v395 = and_r(v383, v394);
														v398 = bsl_r(v395, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
														sta_u32(v338, v383, v370);
														sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v383, v371);
														v410 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v411 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v410, v383, (lo::<2, 4>(v411)));
														v418 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v334.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
														v419 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														sta_u32(v418, v383, (lo::<2, 4>(shr64(v419, (32u64 as u32) % 64))));
														(v347, v348, v349) = (v382, v381, v398);
														break 'b40;
													} else {
														(v347, v348, v349) = (v382, v381, v304);
														break 'b40;
													}
												} else {
													(v347, v348, v349) = (v325, v324, v304);
													break 'b40;
												}
											}
											v350 = bic_r(v315, v347);
											v351 = any(&v350);
											if v351 {
												v426 = v301.wrapping_add(1u32);
												(v300, v301, v302, v303, v304) = (v350, v426, v348, v347, v349);
												continue 'l22;
											} else {
												(v307, v308, v309) = (v347, v349, v348);
												break 'b30;
											}
										} else {
											(v307, v308, v309) = (v303, v304, v302);
											break 'b30;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b30;
									}
								}
								v310 = bic_r(v251, v307);
								v311 = any(&v310);
								if v311 {
									sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v310, v308);
									v436 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v127))), splat(12u32 as u32));
									{ let i = words2(iota(0)); stj_u32(v310, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v438 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v293, v294, v295, v296) = (v307, v436, v309, v438);
									break 'b23;
								} else {
									(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
									break 'b23;
								}
							}
						} else {
							(v293, v294, v295, v296) = (v78, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b23;
						}
					}
					v297 = bic_r(v79, v293);
					v298 = any(&v297);
					if v298 {
						(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
						'l31: loop {
							'b43: {
								v452 = any(&v443);
								if v452 {
									v461 = clt_r(splat(v444 as u32), v120);
									v462 = and_r(v443, v461);
									v463 = any(&v462);
									if v463 {
										'b55: {
											v466 = (v444 == 0u32);
											if v466 {
												v470 = bsl_r(v462, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
												v473 = v470;
												break 'b55;
											} else {
												v473 = splat(if v466 { u32::MAX } else { 0 });
												break 'b55;
											}
										}
										'b63: {
											v474 = v473;
											v475 = and_r(v462, v474);
											v476 = bic_r(v462, v474);
											v477 = bsl_r(v475, v119, splat(4294967295u32 as u32));
											v478 = any(&v476);
											if v478 {
												'b66: {
													v480 = (v444 > 0u32);
													if v480 {
														v505 = splat(if v480 { u32::MAX } else { 0 });
														break 'b66;
													} else {
														v503 = bsl_r(v476, cne_r(v121, splat(4294967295u32 as u32)), splat(if v480 { u32::MAX } else { 0 }));
														v505 = v503;
														break 'b66;
													}
												}
												v506 = orr_r(v505, v125);
												(v508, v509, v510, v511) = (v476, 0u32, v477, splat(4294967295u32 as u32));
												'l70: loop {
													'b83: {
														v512 = any(&v508);
														if v512 {
															v518 = clt_r(splat(v509 as u32), v120);
															v522 = and_r(and_r(v518, ceq_r(v510, splat(4294967295u32 as u32))), v506);
															v523 = and_r(v508, v522);
															v524 = any(&v523);
															if v524 {
																'b99: {
																	v527 = cne_r(a7, splat(4294967295u32 as u32));
																	v528 = v527;
																	v529 = and_r(v523, v528);
																	v530 = bic_r(v523, v528);
																	v531 = any(&v529);
																	if v531 {
																		v536 = and_r(v527, splat(if ((v509 < 64u32)) { u32::MAX } else { 0 }));
																		v537 = and_r(v529, v536);
																		v538 = bic_r(v529, v536);
																		v543 = lda_u32(add64(a5, cat_w(add_r(a7, splat(4u32.wrapping_mul(v509) as u32)), R([vdupq_n_u32(0); 2]))), v537);
																		v544 = any(&v538);
																		if v544 {
																			v550 = i005094c82ed4f19b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v538, a0, v88, v90, splat(v509 as u32));
																			v551 = bsl_r(v538, v550, v543);
																			v547 = v551;
																			break 'b99;
																		} else {
																			v547 = v543;
																			break 'b99;
																		}
																	} else {
																		v547 = splat(v37 as u32);
																		break 'b99;
																	}
																}
																'b120: {
																	v548 = any(&v530);
																	if v548 {
																		'b126: {
																			if ((v509 == 0u32)) {
																				v567 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
																				v576 = v567;
																				break 'b126;
																			} else {
																				v569 = add64(a0, splat64(180u64 as u64));
																				v570 = lda_u32(v569, v530);
																				v571 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v570, v511, splat(2u32 as u32));
																				v572 = lda_u32(v569, v530);
																				v573 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v530, a0, v572, v511, splat(3u32 as u32));
																				v574 = i787b4e3889e15776(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v530, a0, v88, v90, splat(if false { u32::MAX } else { 0 }), v571, v573);
																				v576 = v574;
																				break 'b126;
																			}
																		}
																		v577 = bsl_r(v530, v576, v547);
																		v557 = v577;
																		break 'b120;
																	} else {
																		v557 = v547;
																		break 'b120;
																	}
																}
																'b133: {
																	v558 = bsl_r(v523, v557, v511);
																	v559 = (v509 as u64);
																	v562 = eq64(and_r(shr64(v445, (v559 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v563 = v562;
																	v564 = and_r(v523, v563);
																	v565 = any(&v564);
																	if v565 {
																		v579 = ifd14852916a551f9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v564, a0, a1, a4, v446, v88, v90, a5, a7, v509, v558, v93, v125, v92);
																		v580 = bsl_r(v564, v579, v562);
																		v583 = v580;
																		break 'b133;
																	} else {
																		v583 = v562;
																		break 'b133;
																	}
																}
																v584 = v583;
																v585 = and_r(v523, v584);
																v586 = bsl_r(v585, splat(v509 as u32), v510);
																v587 = bic_r(v523, v447);
																v588 = any(&v587);
																if v588 {
																	v590 = v509.wrapping_add(1u32);
																	(v508, v509, v510, v511) = (v587, v590, v586, v558);
																	continue 'l70;
																} else {
																	v514 = v586;
																	break 'b83;
																}
															} else {
																v514 = v510;
																break 'b83;
															}
														} else {
															v514 = v510;
															break 'b83;
														}
													}
													v515 = bic_r(v476, v447);
													v516 = cne_r(v514, splat(4294967295u32 as u32));
													(v593, v594, v595) = (v515, 0u32, v514);
													'l91: loop {
														'b112: {
															v596 = any(&v593);
															if v596 {
																v607 = clt_r(splat(v594 as u32), v120);
																v610 = and_r(v607, ceq_r(v595, splat(4294967295u32 as u32)));
																v611 = and_r(v593, v610);
																v612 = any(&v611);
																if v612 {
																	v615 = (v594 as u64);
																	v619 = eq64(and_r(shr64(v445, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v620 = and_r(v611, v619);
																	v621 = bsl_r(v620, splat(v594 as u32), v595);
																	v622 = bic_r(v611, v447);
																	v623 = any(&v622);
																	if v623 {
																		v626 = v594.wrapping_add(1u32);
																		(v593, v594, v595) = (v622, v626, v621);
																		continue 'l91;
																	} else {
																		v598 = v621;
																		break 'b112;
																	}
																} else {
																	v598 = v595;
																	break 'b112;
																}
															} else {
																v598 = v595;
																break 'b112;
															}
														}
														v600 = and_r(cne_r(v598, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
														v603 = and_r(v600, ceq_r(v516, R([vdupq_n_u32(0); 2])));
														v604 = and_r(v515, v603);
														v605 = any(&v604);
														if v605 {
															'b134: {
																v629 = cne_r(a7, splat(4294967295u32 as u32));
																v632 = and_r(v629, clt_r(v598, splat(64u32 as u32)));
																v633 = and_r(v604, v632);
																v634 = bic_r(v604, v632);
																v639 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v598)), R([vdupq_n_u32(0); 2]))), v633);
																v640 = any(&v634);
																if v640 {
																	v643 = i005094c82ed4f19b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v634, a0, v88, v90, v598);
																	v644 = bsl_r(v634, v643, v639);
																	v647 = v644;
																	break 'b134;
																} else {
																	v647 = v639;
																	break 'b134;
																}
															}
															v648 = i4d51d66c4854844f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v604, a0, a5, a7, v598, v647);
															v649 = ne64(v648, v96);
															v651 = and_r(v649, ne64(v648, v99));
															v654 = and_r(v651, ne64(v648, v102));
															v655 = and_r(v604, v654);
															v656 = any(&v655);
															if v656 {
																v658 = bsl_r(v655, splat(4294967295u32 as u32), v598);
																(v661, v662, v663) = (v655, 0u32, v658);
																'l146: loop {
																	v664 = any(&v661);
																	if v664 {
																		'b162: {
																			v666 = (v662 < 64u32);
																			if v666 {
																				v670 = bsl_r(v661, ceq_r(v663, splat(4294967295u32 as u32)), splat(if v666 { u32::MAX } else { 0 }));
																				v673 = v670;
																				break 'b162;
																			} else {
																				v673 = splat(if v666 { u32::MAX } else { 0 });
																				break 'b162;
																			}
																		}
																		v674 = v673;
																		v675 = and_r(v661, v674);
																		v676 = any(&v675);
																		if v676 {
																			'b181: {
																				v681 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v662 as u32)), R([vdupq_n_u32(0); 2]))), v675);
																				v682 = v681;
																				v683 = clt_r(v682, v120);
																				v684 = v683;
																				v685 = and_r(v675, v684);
																				v686 = bic_r(v675, v684);
																				v687 = any(&v685);
																				if v687 {
																					'b187: {
																						v692 = and_r(v629, clt_r(v682, splat(64u32 as u32)));
																						v693 = and_r(v685, v692);
																						v694 = bic_r(v685, v692);
																						v699 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v682)), R([vdupq_n_u32(0); 2]))), v693);
																						v700 = any(&v694);
																						if v700 {
																							v722 = i005094c82ed4f19b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v694, a0, v88, v90, v682);
																							v723 = bsl_r(v694, v722, v699);
																							v726 = v723;
																							break 'b187;
																						} else {
																							v726 = v699;
																							break 'b187;
																						}
																					}
																					v727 = i4d51d66c4854844f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v685, a0, a5, a7, v682, v726);
																					v703 = v727;
																					break 'b181;
																				} else {
																					v703 = splat64(v43 as u64);
																					break 'b181;
																				}
																			}
																			v704 = bsl_w(v686, v96, v703);
																			v709 = and_r(v683, eq64(and_r(shrv64(v445, and_r(lo::<2, 4>(cat_w(v681, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v711 = and_r(v709, ne64(v704, v96));
																			v713 = and_r(v711, ne64(v704, v99));
																			v716 = and_r(v713, ne64(v704, v102));
																			v717 = and_r(v675, v716);
																			v718 = bsl_r(v717, v682, v663);
																			v719 = bic_r(v675, v447);
																			v720 = any(&v719);
																			if v720 {
																				v729 = v662.wrapping_add(1u32);
																				(v661, v662, v663) = (v719, v729, v718);
																				continue 'l146;
																			} else {
																				v483 = v718;
																				break 'b63;
																			}
																		} else {
																			v483 = v663;
																			break 'b63;
																		}
																	} else {
																		v483 = v663;
																		break 'b63;
																	}
																}
															} else {
																v483 = v598;
																break 'b63;
															}
														} else {
															v483 = v598;
															break 'b63;
														}
													}
												}
											} else {
												v483 = v477;
												break 'b63;
											}
										}
										'b71: {
											v487 = bsl_w(v462, orr_r(v445, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v483, R([vdupq_n_u32(0); 2]))), splat(63)))), v445);
											v488 = cne_r(a7, splat(4294967295u32 as u32));
											v491 = and_r(v488, clt_r(v483, splat(64u32 as u32)));
											v492 = and_r(v462, v491);
											v493 = bic_r(v462, v491);
											v498 = lda_u32(add64(a5, cat_w(add_r(a7, mul_r(splat(4u32 as u32), v483)), R([vdupq_n_u32(0); 2]))), v492);
											v499 = any(&v493);
											if v499 {
												v732 = i005094c82ed4f19b(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v493, a0, v88, v90, v483);
												v733 = bsl_r(v493, v732, v498);
												v736 = v733;
												break 'b71;
											} else {
												v736 = v498;
												break 'b71;
											}
										}
										'b84: {
											v737 = fla((cx.fp as u64).wrapping_add(14080), 8);
											v738 = add64(a0, splat64(180u64 as u64));
											v739 = lda_u32(v738, v462);
											v740 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v739, v736, splat(2u32 as u32));
											{ let i = words2(iota(0)); stj_u64(v462, v740, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v742 = lda_u32(v738, v462);
											v743 = i5d83fee86b5c4c99(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v462, a0, v742, v736, splat(3u32 as u32));
											v744 = i4d51d66c4854844f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v745 = i590f73d2776de121(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, a5, a7, v483, v736);
											v746 = i57506e1c019c1a46(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v462, a0, v88, v90, a5, a7, v483, v736);
											v748 = eq64(v744, v102);
											v749 = and_r(v462, v748);
											v750 = any(&v749);
											if v750 {
												v752 = fla((cx.fp as u64).wrapping_add(15360), 4);
												{ let i = words2(iota(0)); stj_u32(v749, v446, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v754 = i801ddabfde7294e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v749, a0, a1, a4, v446, v88, v90, a5, a7, v483, v736, v103, v752);
												v756 = cne_r(v754, splat(0u32 as u32));
												v757 = and_r(v749, v756);
												v758 = bsl_r(v757, v754, v448);
												v759 = orr_r(v447, v757);
												v760 = bic_r(v749, v759);
												v761 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
												v762 = bsl_r(v760, v761, v446);
												(v765, v766, v767, v768) = (v760, v759, v762, v758);
												break 'b84;
											} else {
												(v765, v766, v767, v768) = (v34, v447, v446, v448);
												break 'b84;
											}
										}
										'b104: {
											v769 = bic_r(v462, v765);
											v770 = bic_r(v769, v766);
											v771 = any(&v770);
											if v771 {
												'b113: {
													if v466 {
														v785 = bsl_r(v770, cne_r(v121, splat(4294967295u32 as u32)), splat(if v466 { u32::MAX } else { 0 }));
														v788 = v785;
														break 'b113;
													} else {
														v788 = splat(if v466 { u32::MAX } else { 0 });
														break 'b113;
													}
												}
												v789 = ceq_r(v121, splat(4294967295u32 as u32));
												v790 = eq64(v744, v96);
												v792 = orr_r(v789, v790);
												v793 = bic_r(v770, v792);
												v794 = v788;
												v795 = bic_r(v793, v794);
												v797 = clt_r(v483, v119);
												v798 = bic_r(v795, v797);
												v801 = bsl_r(v793, bsl_r(v795, bsl_r(v798, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v803, v804, v805, v806, v807, v808, v809) = (v770, 0u32, v768, v766, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v450);
												'l125: loop {
													'b137: {
														v810 = any(&v803);
														if v810 {
															v821 = clt_r(splat(v804 as u32), v746);
															v822 = and_r(v803, v821);
															v823 = any(&v822);
															if v823 {
																'b149: {
																	v826 = fla((cx.fp as u64).wrapping_add(16640), 8);
																	v827 = i0d9a7c75ee379ba1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v822, a0, a1, v88, v90, a5, a7, v483, v736, splat(v804 as u32), v826);
																	v828 = ceq_r(v827, splat(0u32 as u32));
																	v831 = orr_r(v828, ceq_r(v827, splat(254u32 as u32)));
																	v832 = and_r(v822, v831);
																	v833 = bsl_r(v832, splat(8u32 as u32), v805);
																	v834 = orr_r(v806, v832);
																	v835 = bic_r(v822, v834);
																	v836 = any(&v835);
																	if v836 {
																		'b154: {
																			v839 = ceq_r(v827, splat(1u32 as u32));
																			v840 = v839;
																			v841 = and_r(v835, v840);
																			v842 = any(&v841);
																			if v842 {
																				v848 = ld64n((cx.fp as u64).wrapping_add(16640) as u64);
																				v849 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v841, a1, a4, v767, v848);
																				v851 = bsl_r(v841, ceq_r(v849, splat(4294967295u32 as u32)), v839);
																				v854 = v851;
																				break 'b154;
																			} else {
																				v854 = v839;
																				break 'b154;
																			}
																		}
																		v855 = v854;
																		v856 = and_r(v835, v855);
																		v857 = bsl_r(v856, splat(if true { u32::MAX } else { 0 }), v807);
																		v859 = ceq_r(v827, splat(6u32 as u32));
																		v860 = and_r(v835, v859);
																		v861 = bsl_r(v860, splat(if true { u32::MAX } else { 0 }), v808);
																		(v845, v846) = (v857, v861);
																		break 'b149;
																	} else {
																		(v845, v846) = (v807, v808);
																		break 'b149;
																	}
																}
																if v836 {
																	v863 = v804.wrapping_add(1u32);
																	(v803, v804, v805, v806, v807, v808, v809) = (v835, v863, v833, v834, v845, v846, v827);
																	continue 'l125;
																} else {
																	(v812, v813, v814, v815, v816) = (v834, v833, v845, v846, v827);
																	break 'b137;
																}
															} else {
																(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
																break 'b137;
															}
														} else {
															(v812, v813, v814, v815, v816) = (v806, v805, v807, v808, v809);
															break 'b137;
														}
													}
													v817 = bic_r(v770, v812);
													v818 = any(&v817);
													if v818 {
														'b157: {
															v866 = v790;
															v867 = bic_r(v817, v866);
															v868 = any(&v867);
															if v868 {
																v871 = iabe8cc8c17c29fb6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v867, a1, v745, v746);
																v872 = bsl_r(v867, v871, splat(4294967295u32 as u32));
																v875 = v872;
																break 'b157;
															} else {
																v875 = splat(4294967295u32 as u32);
																break 'b157;
															}
														}
														'b164: {
															v876 = and_r(v817, v866);
															v877 = any(&v876);
															if v877 {
																(v886, v887, v888) = (v876, 0u32, splat(4294967295u32 as u32));
																'l163: loop {
																	'b175: {
																		v889 = any(&v886);
																		if v889 {
																			'b182: {
																				v910 = (v887 < 6u32);
																				if v910 {
																					v914 = bsl_r(v886, ceq_r(v888, splat(4294967295u32 as u32)), splat(if v910 { u32::MAX } else { 0 }));
																					v917 = v914;
																					break 'b182;
																				} else {
																					v917 = splat(if v910 { u32::MAX } else { 0 });
																					break 'b182;
																				}
																			}
																			v918 = v917;
																			v919 = and_r(v886, v918);
																			v920 = any(&v919);
																			if v920 {
																				'b205: {
																					v926 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v887))) as u64)) as u64));
																					v927 = lda_u32(v926, v919);
																					v929 = ne64(cat_w(v927, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v930 = v929;
																					v931 = and_r(v919, v930);
																					v932 = any(&v931);
																					if v932 {
																						v935 = lda_u32(v926, v931);
																						v938 = bsl_r(v931, eq64(cat_w(v935, R([vdupq_n_u32(0); 2])), v745), v929);
																						v941 = v938;
																						break 'b205;
																					} else {
																						v941 = v929;
																						break 'b205;
																					}
																				}
																				v942 = v941;
																				v943 = and_r(v919, v942);
																				v944 = bsl_r(v943, splat(v887 as u32), v888);
																				v945 = bic_r(v919, v812);
																				v946 = any(&v945);
																				if v946 {
																					v948 = v887.wrapping_add(1u32);
																					(v886, v887, v888) = (v945, v948, v944);
																					continue 'l163;
																				} else {
																					v891 = v944;
																					break 'b175;
																				}
																			} else {
																				v891 = v888;
																				break 'b175;
																			}
																		} else {
																			v891 = v888;
																			break 'b175;
																		}
																	}
																	v892 = bic_r(v876, v812);
																	v894 = ceq_r(v891, splat(4294967295u32 as u32));
																	v895 = and_r(v892, v894);
																	v896 = bsl_r(v895, splat(7u32 as u32), v813);
																	v897 = orr_r(v812, v895);
																	v898 = bic_r(v892, v765);
																	v899 = bic_r(v898, v897);
																	v901 = orr_r(v814, v815);
																	v902 = and_r(v899, v901);
																	v903 = bsl_r(v902, splat(5u32 as u32), v896);
																	v904 = orr_r(v897, v902);
																	v905 = bic_r(v899, v765);
																	v906 = bic_r(v905, v904);
																	v907 = bsl_r(v906, splat(5u32 as u32), v449);
																	v908 = bsl_r(v906, v891, v816);
																	(v881, v882, v883, v884) = (v903, v904, v907, v908);
																	break 'b164;
																}
															} else {
																(v881, v882, v883, v884) = (v813, v812, v449, v816);
																break 'b164;
															}
														}
														'b178: {
															if v868 {
																v952 = eq64(v744, v99);
																v953 = and_r(v867, v952);
																v954 = bic_r(v867, v952);
																v957 = and_r(ceq_r(v788, R([vdupq_n_u32(0); 2])), v814);
																v958 = and_r(v953, v957);
																v959 = bsl_r(v958, splat(4u32 as u32), v881);
																v960 = orr_r(v882, v958);
																v961 = bic_r(v953, v765);
																v962 = bic_r(v961, v960);
																v963 = bic_r(v962, v794);
																v965 = bsl_r(v962, bsl_r(v963, splat(4u32 as u32), splat(1u32 as u32)), v883);
																v967 = ceq_r(v875, splat(4294967295u32 as u32));
																v968 = bic_r(v962, v967);
																v970 = bsl_r(v962, bsl_r(v968, v875, splat(255u32 as u32)), v884);
																v971 = bsl_r(v962, splat(1u32 as u32), splat(0u32 as u32));
																v972 = any(&v954);
																if v972 {
																	'b194: {
																		v984 = and_r(v815, v122);
																		v987 = orr_r(v814, and_r(v984, ceq_r(v125, R([vdupq_n_u32(0); 2]))));
																		v988 = v987;
																		v989 = bic_r(v954, v988);
																		v990 = any(&v989);
																		if v990 {
																			'b201: {
																				v993 = v122;
																				v994 = and_r(v989, v993);
																				v995 = any(&v994);
																				if v995 {
																					'b206: {
																						v1012 = eq64(v745, v92);
																						v1013 = v1012;
																						v1014 = bic_r(v994, v1013);
																						v1015 = any(&v1014);
																						if v1015 {
																							v1021 = ia3227feb338bad9e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1014, a0, a5, a7, v483, v745);
																							v1022 = bsl_r(v1014, v1021, v1012);
																							v1025 = v1022;
																							break 'b206;
																						} else {
																							v1025 = v1012;
																							break 'b206;
																						}
																					}
																					v1026 = bsl_r(v994, v1025, v122);
																					v1018 = v1026;
																					break 'b201;
																				} else {
																					v1018 = v122;
																					break 'b201;
																				}
																			}
																			v1019 = bsl_r(v989, v1018, v987);
																			v998 = v1019;
																			break 'b194;
																		} else {
																			v998 = v987;
																			break 'b194;
																		}
																	}
																	v1001 = orr_r(v788, and_r(v998, v451));
																	v1002 = bic_r(v954, v1001);
																	v1003 = v998;
																	v1004 = bic_r(v1002, v1003);
																	v1007 = bsl_r(v954, bsl_r(v1002, bsl_r(v1004, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v965);
																	v1008 = bic_r(v954, v967);
																	v1010 = bsl_r(v954, bsl_r(v1008, v875, splat(255u32 as u32)), v970);
																	(v975, v976, v977, v978, v979) = (v960, v1007, v1010, v971, v959);
																	break 'b178;
																} else {
																	(v975, v976, v977, v978, v979) = (v960, v965, v970, v971, v959);
																	break 'b178;
																}
															} else {
																(v975, v976, v977, v978, v979) = (v882, v883, v884, splat(0u32 as u32), v881);
																break 'b178;
															}
														}
														v980 = bic_r(v817, v765);
														v981 = bic_r(v980, v975);
														v982 = any(&v981);
														if v982 {
															'b204: {
																v1028 = ceq_r(v976, splat(1u32 as u32));
																v1031 = orr_r(v1028, ceq_r(v976, splat(2u32 as u32)));
																v1032 = and_r(v981, v1031);
																v1033 = any(&v1032);
																if v1033 {
																	'b207: {
																		v1037 = ceq_r(v875, splat(4294967295u32 as u32));
																		v1038 = bic_r(v1032, v1037);
																		v1039 = any(&v1038);
																		if v1039 {
																			v1095 = ceq_r(v875, splat(2u32 as u32));
																			v1096 = bic_r(v1038, v1095);
																			v1098 = ceq_r(v875, splat(3u32 as u32));
																			v1099 = bic_r(v1096, v1098);
																			v1101 = ceq_r(v875, splat(6u32 as u32));
																			v1102 = bic_r(v1099, v1101);
																			v1106 = bsl_r(v1038, bsl_r(v1096, bsl_r(v1099, bsl_r(v1102, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v1109 = v1106;
																			break 'b207;
																		} else {
																			v1109 = splat(4294967295u32 as u32);
																			break 'b207;
																		}
																	}
																	'b217: {
																		v1111 = cne_r(v1109, splat(4294967295u32 as u32));
																		v1112 = and_r(v1032, v1111);
																		v1113 = any(&v1112);
																		if v1113 {
																			v1115 = fla((cx.fp as u64).wrapping_add(18432), 8);
																			v1116 = i0d9a7c75ee379ba1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1112, a0, a1, v88, v90, a5, a7, v483, v736, v1109, v1115);
																			v1118 = ceq_r(v1116, splat(1u32 as u32));
																			v1119 = and_r(v1112, v1118);
																			v1120 = any(&v1119);
																			if v1120 {
																				v1130 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																				v1131 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1119, a1, a4, v767, v1130);
																				v1133 = cne_r(v1131, splat(4294967295u32 as u32));
																				v1134 = and_r(v1119, v1133);
																				v1135 = any(&v1134);
																				if v1135 {
																					'b233: {
																						v1143 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1131, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1134);
																						v1145 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1146 = clt_r(v1145, splat(6u32 as u32));
																						v1147 = v1146;
																						v1148 = and_r(v1134, v1147);
																						v1149 = any(&v1148);
																						if v1149 {
																							v1153 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1143.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																							v1155 = ceq_r(v1145, splat(2u32 as u32));
																							v1156 = bic_r(v1148, v1155);
																							v1158 = ceq_r(v1145, splat(3u32 as u32));
																							v1159 = bic_r(v1156, v1158);
																							v1161 = ceq_r(v1145, splat(6u32 as u32));
																							v1162 = bic_r(v1159, v1161);
																							v1167 = bsl_r(v1148, ceq_r(v1153, bsl_r(v1156, bsl_r(v1159, bsl_r(v1162, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1146);
																							v1170 = v1167;
																							break 'b233;
																						} else {
																							v1170 = v1146;
																							break 'b233;
																						}
																					}
																					v1171 = v1170;
																					v1172 = and_r(v1134, v1171);
																					v1173 = bsl_r(v1172, v1143, splat(4294967295u32 as u32));
																					v1123 = v1173;
																					break 'b217;
																				} else {
																					v1123 = splat(4294967295u32 as u32);
																					break 'b217;
																				}
																			} else {
																				v1123 = splat(4294967295u32 as u32);
																				break 'b217;
																			}
																		} else {
																			v1123 = splat(4294967295u32 as u32);
																			break 'b217;
																		}
																	}
																	'b229: {
																		v1125 = cne_r(v1123, splat(4294967295u32 as u32));
																		v1126 = and_r(v1032, v1125);
																		v1127 = bic_r(v1032, v1125);
																		v1128 = any(&v1126);
																		if v1128 {
																			v1176 = bsl_r(v1126, and_r(v1123, splat(255u32 as u32)), splat(255u32 as u32));
																			v1179 = v1176;
																			break 'b229;
																		} else {
																			v1179 = splat(255u32 as u32);
																			break 'b229;
																		}
																	}
																	v1184 = orr_r(ceq_r(and_r(v93, ceq_r(v875, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v788);
																	v1185 = and_r(v1127, v1184);
																	v1186 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1187 = bsl_r(v1185, v1186, splat(4294967295u32 as u32));
																	v1188 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	v1189 = bsl_r(v1185, v1188, v1179);
																	v1190 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
																	{ let i = words2(iota(0)); stj_u32(v1185, add_r(v1190, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	(v1042, v1043) = (v1187, v1189);
																	break 'b204;
																} else {
																	(v1042, v1043) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b204;
																}
															}
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v767)), R([vdupq_n_u32(0); 2]))), v981, v976);
															v1053 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1053, v981, (lo::<2, 4>(v745)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v981, v746);
															v1066 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1068 = orr_r(v977, R(core::array::from_fn(|r| vshlq_u32(v801.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															sta_u32(v1066, v981, orr_r(v1068, R(core::array::from_fn(|r| vshlq_u32(v978.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
															v1076 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1077 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															sta_u32(v1076, v981, (lo::<2, 4>(v1077)));
															v1084 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1084, v981, (lo::<2, 4>(v743)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v981, v1042);
															(v1194, v1195, v1196) = (v981, 0u32, splat(0u32 as u32));
															'l208: loop {
																'b220: {
																	v1197 = any(&v1194);
																	if v1197 {
																		v1216 = clt_r(splat(v1195 as u32), v746);
																		v1217 = and_r(v1194, v1216);
																		v1218 = any(&v1217);
																		if v1218 {
																			'b232: {
																				v1221 = fla((cx.fp as u64).wrapping_add(18432), 8);
																				v1222 = i0d9a7c75ee379ba1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1217, a0, a1, v88, v90, a5, a7, v483, v736, splat(v1195 as u32), v1221);
																				v1223 = add_r(v767, splat(8u32 as u32));
																				v1225 = add_r(v1223, splat(4u32.wrapping_mul(v1195) as u32));
																				v1229 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1225)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1229, v1217, splat(0u32 as u32));
																				v1232 = ceq_r(v1222, splat(1u32 as u32));
																				v1233 = and_r(v1217, v1232);
																				v1234 = any(&v1233);
																				if v1234 {
																					v1237 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																					v1238 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1233, a1, a4, v1225, v1237);
																					v1239 = cne_r(v1238, splat(4294967295u32 as u32));
																					v1242 = and_r(v1239, cge_r(v1238, v767));
																					v1243 = and_r(v1233, v1242);
																					v1244 = bic_r(v1233, v1242);
																					v1245 = bsl_r(v1243, splat(3u32 as u32), v1222);
																					v1250 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1238, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1251 = lda_u32(v1250, v1243);
																					v1252 = bsl_r(v1243, v1251, splat(0u32 as u32));
																					v1253 = any(&v1244);
																					if v1253 {
																						v1296 = v1239;
																						v1297 = and_r(v1244, v1296);
																						v1298 = bic_r(v1244, v1296);
																						v1299 = bsl_r(v1297, splat(2u32 as u32), v1245);
																						v1300 = lda_u32(v1250, v1297);
																						v1301 = bsl_r(v1297, v1300, v1252);
																						v1302 = any(&v1298);
																						if v1302 {
																							'b240: {
																								v1306 = and_r(v93, cne_r(v875, splat(4294967295u32 as u32)));
																								v1309 = and_r(v1306, splat(if ((v1195 == 0u32)) { u32::MAX } else { 0 }));
																								v1310 = and_r(v1298, v1309);
																								v1311 = bic_r(v1298, v1309);
																								v1312 = any(&v1310);
																								if v1312 {
																									v1315 = bsl_r(v1310, splat(65535u32 as u32), v1301);
																									v1318 = v1315;
																									break 'b240;
																								} else {
																									v1318 = v1301;
																									break 'b240;
																								}
																							}
																							v1319 = any(&v1311);
																							if v1319 {
																								v1322 = ceq_r(v875, splat(4294967295u32 as u32));
																								v1323 = bic_r(v1311, v1322);
																								v1326 = orr_r(v1043, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1323, v875, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																								v1329 = bsl_r(v1311, orr_r(v1326, splat(v1195.wrapping_shl(16u32 as u32) as u32)), v1318);
																								(v1256, v1257) = (v1299, v1329);
																								break 'b232;
																							} else {
																								(v1256, v1257) = (v1299, v1318);
																								break 'b232;
																							}
																						} else {
																							(v1256, v1257) = (v1299, v1301);
																							break 'b232;
																						}
																					} else {
																						(v1256, v1257) = (v1245, v1252);
																						break 'b232;
																					}
																				} else {
																					(v1256, v1257) = (v1222, splat(0u32 as u32));
																					break 'b232;
																				}
																			}
																			v1258 = ceq_r(v1256, splat(2u32 as u32));
																			v1260 = orr_r(v1258, ceq_r(v1256, splat(4u32 as u32)));
																			v1263 = orr_r(v1260, ceq_r(v1256, splat(5u32 as u32)));
																			v1264 = and_r(v1217, v1263);
																			v1267 = bsl_r(v1264, orr_r(v1196, splat(1u32.wrapping_shl(v1195 as u32) as u32)), v1196);
																			sta_u32(v1229, v1217, v1256);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1217, v1257);
																			v1279 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1280 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1279, v1217, (lo::<2, 4>(v1280)));
																			v1287 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1225, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1288 = ld64n((cx.fp as u64).wrapping_add(18432) as u64);
																			sta_u32(v1287, v1217, (lo::<2, 4>(shr64(v1288, (32u64 as u32) % 64))));
																			v1293 = bic_r(v1217, v975);
																			v1294 = any(&v1293);
																			if v1294 {
																				v1332 = v1195.wrapping_add(1u32);
																				(v1194, v1195, v1196) = (v1293, v1332, v1267);
																				continue 'l208;
																			} else {
																				v1199 = v1267;
																				break 'b220;
																			}
																		} else {
																			v1199 = v1196;
																			break 'b220;
																		}
																	} else {
																		v1199 = v1196;
																		break 'b220;
																	}
																}
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v767, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v981, v1199);
																v1209 = bsl_r(v981, add_r(v767, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v746))), v767);
																v1211 = ne64(v744, v96);
																v1212 = and_r(v981, v1211);
																v1213 = bsl_r(v1212, splat(if false { u32::MAX } else { 0 }), v451);
																(v775, v776, v777, v778, v779, v780) = (v975, v1209, v979, v976, v977, v1213);
																break 'b104;
															}
														} else {
															(v775, v776, v777, v778, v779, v780) = (v975, v767, v979, v976, v977, v451);
															break 'b104;
														}
													} else {
														(v775, v776, v777, v778, v779, v780) = (v812, v767, v813, v449, v816, v451);
														break 'b104;
													}
												}
											} else {
												(v775, v776, v777, v778, v779, v780) = (v766, v767, v768, v449, v450, v451);
												break 'b104;
											}
										}
										v781 = bic_r(v462, v775);
										v782 = any(&v781);
										if v782 {
											v1335 = v444.wrapping_add(1u32);
											(v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v781, v1335, v487, v776, v775, v777, v778, v779, v780);
											continue 'l31;
										} else {
											(v454, v455, v456) = (v775, v776, v777);
											break 'b43;
										}
									} else {
										(v454, v455, v456) = (v447, v446, v448);
										break 'b43;
									}
								} else {
									(v454, v455, v456) = (v447, v446, v448);
									break 'b43;
								}
							}
							v457 = bic_r(v297, v454);
							v458 = any(&v457);
							if v458 {
								'b60: {
									v1338 = and_r(v457, v218);
									v1339 = any(&v1338);
									if v1339 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1338, splat(8u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, v141);
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(0u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(255u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(4294967295u32 as u32));
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1338, splat(0u32 as u32));
										v1389 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
										sta_u32(v232, v1338, v1389);
										v1391 = bsl_r(v1338, splat(0u32 as u32), v456);
										v1392 = orr_r(v454, v1338);
										(v1395, v1396) = (v1392, v1391);
										break 'b60;
									} else {
										(v1395, v1396) = (v454, v456);
										break 'b60;
									}
								}
								v1397 = bic_r(v457, v1395);
								v1398 = any(&v1397);
								if v1398 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v455)), R([vdupq_n_u32(0); 2]))), v1397, splat(6u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, v141);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, v127);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1397, splat(4294967295u32 as u32));
									(v1443, v1444, v1445, v1446, v1447) = (v1397, 0u32, v1396, v1395, splat(0u32 as u32));
									'l69: loop {
										'b80: {
											v1448 = any(&v1443);
											if v1448 {
												v1457 = clt_r(splat(v1444 as u32), v127);
												v1458 = and_r(v1443, v1457);
												v1459 = any(&v1458);
												if v1459 {
													'b96: {
														v1463 = i44d1ee691d2131c2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1458, a0, v88, v90, splat64(v126 as u64), splat64(v126 as u64), splat64(((v1444 as i64)) as u64));
														v1465 = ceq_r(v1463, splat(4294967295u32 as u32));
														v1466 = and_r(v1458, v1465);
														v1467 = bsl_r(v1466, splat(8u32 as u32), v1445);
														v1468 = orr_r(v1446, v1466);
														v1469 = bic_r(v1458, v1468);
														v1470 = any(&v1469);
														if v1470 {
															'b105: {
																v1473 = cat_w(v1463, R([vdupq_n_u32(0); 2]));
																v1474 = fla((cx.fp as u64).wrapping_add(14080), 8);
																v1475 = icd9069b3b1809b11(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1469, a0, v88, v1473, v1474);
																v1476 = add_r(v455, splat(8u32 as u32));
																v1478 = add_r(v1476, splat(4u32.wrapping_mul(v1444) as u32));
																v1480 = ceq_r(v1475, splat(1u32 as u32));
																v1481 = and_r(v1469, v1480);
																v1482 = bic_r(v1469, v1480);
																v1483 = any(&v1481);
																if v1483 {
																	v1492 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																	v1493 = id867a7affe1def07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1481, a1, a4, v455, v1492);
																	v1495 = ceq_r(v1493, splat(4294967295u32 as u32));
																	v1496 = and_r(v1481, v1495);
																	v1497 = bsl_r(v1496, splat(6u32 as u32), v1467);
																	v1498 = orr_r(v1468, v1496);
																	v1499 = bic_r(v1481, v1498);
																	v1500 = bsl_r(v1499, splat(2u32 as u32), v1475);
																	v1506 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1493, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1499);
																	v1507 = bsl_r(v1499, v1506, splat(0u32 as u32));
																	(v1510, v1511, v1512, v1513) = (v1500, v1497, v1498, v1507);
																	break 'b105;
																} else {
																	(v1510, v1511, v1512, v1513) = (v1475, v1467, v1468, splat(0u32 as u32));
																	break 'b105;
																}
															}
															v1515 = ceq_r(v1510, splat(6u32 as u32));
															v1516 = and_r(v1482, v1515);
															v1517 = bic_r(v1482, v1515);
															v1518 = bsl_r(v1516, splat(6u32 as u32), v1511);
															v1519 = orr_r(v1512, v1516);
															v1521 = ceq_r(v1510, splat(0u32 as u32));
															v1522 = and_r(v1517, v1521);
															v1523 = bsl_r(v1522, splat(8u32 as u32), v1518);
															v1524 = orr_r(v1519, v1522);
															v1525 = bic_r(v1469, v1524);
															v1526 = any(&v1525);
															if v1526 {
																v1530 = bsl_r(v1525, orr_r(v1447, splat(1u32.wrapping_shl(v1444 as u32) as u32)), v1447);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1478)), R([vdupq_n_u32(0); 2]))), v1525, v1510);
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1525, v1513);
																v1546 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1547 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1546, v1525, (lo::<2, 4>(v1547)));
																v1554 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1478, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1555 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																sta_u32(v1554, v1525, (lo::<2, 4>(shr64(v1555, (32u64 as u32) % 64))));
																(v1486, v1487, v1488) = (v1524, v1523, v1530);
																break 'b96;
															} else {
																(v1486, v1487, v1488) = (v1524, v1523, v1447);
																break 'b96;
															}
														} else {
															(v1486, v1487, v1488) = (v1468, v1467, v1447);
															break 'b96;
														}
													}
													v1489 = bic_r(v1458, v1486);
													v1490 = any(&v1489);
													if v1490 {
														v1562 = v1444.wrapping_add(1u32);
														(v1443, v1444, v1445, v1446, v1447) = (v1489, v1562, v1487, v1486, v1488);
														continue 'l69;
													} else {
														(v1450, v1451, v1452) = (v1486, v1488, v1487);
														break 'b80;
													}
												} else {
													(v1450, v1451, v1452) = (v1446, v1447, v1445);
													break 'b80;
												}
											} else {
												(v1450, v1451, v1452) = (v1446, v1447, v1445);
												break 'b80;
											}
										}
										v1453 = bic_r(v1397, v1450);
										v1454 = any(&v1453);
										if v1454 {
											sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v455, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1453, v1451);
											v1571 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
											sta_u32(v232, v1453, v1571);
											v1573 = bsl_r(v1453, splat(0u32 as u32), v1452);
											v84 = v1573;
											break 'b5;
										} else {
											v84 = v1452;
											break 'b5;
										}
									}
								} else {
									v84 = v1396;
									break 'b5;
								}
							} else {
								v84 = v456;
								break 'b5;
							}
						}
					} else {
						v84 = v295;
						break 'b5;
					}
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v82 = i7da8531a8f3cf6fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, v59, v63, a2, a3, a4, v68, a6, a7, a8);
			v84 = v82;
			break 'b5;
		}
	}
	return v84;
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i6a0f5c0f82cd93f0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))));
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-7))));
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((cx.fp as u64).wrapping_add(5120), 32);
	{ let i = words2(iota(0)); stj_u32(v2, v48, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v57, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v63, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v72, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, v79, |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	return ;
}

