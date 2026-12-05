//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `house_probe_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e6a41477073e2e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v110: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 2])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words2(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ea25626893a34a0(cx: Cx) {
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
	i12be68c59d6a3ede(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ea2fbdfd8efe751(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v113: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	let mut v129: u64;
	let mut v150: u32;
	let mut v132: u32;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v156: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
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
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v113 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				'b17: {
					v119 = v67.wrapping_add(8u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v123);
					v126 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v129 = v124.wrapping_add(((((v126 as u32)) as u64)));
					if v101 {
						v150 = 128u32.checked_div(4u32).unwrap_or(0);
						if ((0u32 < v150)) {
							v132 = 0u32;
							'l18: loop {
								v135 = (344u32.wrapping_add(4u32.wrapping_mul(v132)) as u64);
								v136 = v121.wrapping_add(v135);
								v138 = (((v129.wrapping_add(v135) as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v138);
								if v101 {
									v156 = v132.wrapping_add(1u32);
									if v101 {
										if ((v156 < v150)) {
											v132 = v156;
											continue 'l18;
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
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v141 = (((v119 as u64)) as *const u32).read_unaligned();
				v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v141);
				v143 = (((v53 as u64)) as *const u64).read_unaligned();
				v144 = (((v119 as u64)) as *const u32).read_unaligned();
				v145 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v143, v144);
				v147 = (((v145.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v142, v147);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7eec6d1cd06195ec(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v201: u32;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: u32;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(204u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 2]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((cx.fp as u64).wrapping_add(11520), 8);
			i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v75, a4, a5, a6);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v81 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((cx.fp as u64).wrapping_add(12032), 8);
			i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v85, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 2]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 2]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 2])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 2]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, 0u32);
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(splat(v180 as u32), v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<2, 4>(v190);
									v192 = ifb1a623c2e865a7e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, a0, v112, splat(v180 as u32));
									v193 = add_r(v191, splat(40u32 as u32));
									v195 = id8e2f51787260abc(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v185, a2, v193, v96, v180, v192);
									if v186 {
										v198 = v180.wrapping_add(1u32);
										(v179, v180) = (v185, v198);
										continue 'l18;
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
		v150 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v151 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v154 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v201 = v45.wrapping_add(a5);
			if v156 {
				if ((v201 < 64u32)) {
					(v45, v46, v47) = (v201, v152, v155);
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

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ef3dcb02425a720(cx: Cx) {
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
	i529b2f236b78c089(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7efce79ee6df0477(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla((cx.fp as u64).wrapping_add(4116), 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v100 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `semi_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f1239b9c257e525(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v20: u32;
	let mut v28: i32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v75: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v72: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v84: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: i32;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v172: bool;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v190: u32;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v165: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v229: u64;
	let mut v209: u32;
	let mut v240: u32;
	let mut v243: u32;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v237: u32;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v226: R<2>;
	let mut v245: u64;
	let mut v257: bool;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v247: u32;
	let mut v250: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v265: R<2>;
	let mut v266: R<4>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v400: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v402: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v413: R<4>;
	let mut v415: R<4>;
	let mut v417: u32;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v425: bool;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v286: R<2>;
	let mut v289: R<2>;
	let mut v445: u32;
	let mut v447: u32;
	let mut v448: R<4>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v290: R<2>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v298: R<4>;
	let mut v301: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v458: R<2>;
	let mut v460: R<2>;
	let mut v463: R<2>;
	let mut v349: u64;
	let mut v350: u32;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v469: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<4>;
	let mut v323: u32;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v340: u64;
	let mut v341: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v377: R<2>;
	let mut v490: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v331: R<4>;
	let mut v333: R<4>;
	let mut v383: R<4>;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: bool;
	let mut v356: u32;
	let mut v392: u32;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: u64;
	let mut v518: R<2>;
	let mut v359: u32;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v533: u32;
	let mut v535: u32;
	let mut v536: R<4>;
	let mut v555: u64;
	let mut v540: R<4>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v548: R<4>;
	let mut v549: R<2>;
	let mut v551: R<2>;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v563: u32;
	'b5: {
		v3 = k;
		v20 = 0u32;
		v28 = 0i32;
		v34 = (cx.fp as u64).wrapping_add(7936);
		v35 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (cx.fp as u64).wrapping_add(19204);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v47 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v45 as u64) as *const u8, (v47 as u64) as *mut u8, 8);
		core::ptr::copy((v47 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v53 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v57 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v57 as u32)));
		core::ptr::copy((v35 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		v61 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v45 as u64) as *const u8, (v61 as u64) as *mut u8, 8);
		core::ptr::copy((v61 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(7940);
		v65 = (((v64 as u64)) as *const u32).read_unaligned();
		v66 = (v65 != 4294967295u32);
		if v66 {
			v68 = (!a2);
			if v68 {
				v71 = v68;
				break 'b5;
			} else {
				v75 = (cx.fp as u64).wrapping_add(8452);
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				v77 = (v76 != 4294967295u32);
				v71 = v77;
				break 'b5;
			}
		} else {
			v71 = v66;
			break 'b5;
		}
	}
	'b8: {
		v72 = (a5 != 0u64);
		if v72 {
			v79 = (cx.fp as u64).wrapping_add(8452);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 4294967295u32);
			v84 = v81;
			break 'b8;
		} else {
			v84 = v72;
			break 'b8;
		}
	}
	'b11: {
		v85 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v86 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i21c79bfbeadd06b7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v34);
		v88 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v91 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v92 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i21c79bfbeadd06b7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v50);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		if v71 {
			v97 = fla((cx.fp as u64).wrapping_add(9488), 24);
			v98 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
			v101 = v98;
			break 'b11;
		} else {
			v101 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v84 {
				v105 = splat(if v84 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v71 {
					v115 = fla((cx.fp as u64).wrapping_add(9492), 24);
					v116 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v117 = ceq_r(v116, R([vdupq_n_u32(0); 2]));
					v105 = v117;
					break 'b16;
				} else {
					v105 = splat(if v71 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v105 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v106 = v105;
		v107 = and_r(v3, v106);
		v108 = bic_r(v3, v106);
		v109 = fla((cx.fp as u64).wrapping_add(11024), 24);
		v110 = ld_u32(((cx.fp as u64).wrapping_add(11024)) as *const u8, iota(0), 24);
		v111 = bsl_r(v108, splat(0u32 as u32), v110);
		if v71 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v71;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = fla((cx.fp as u64).wrapping_add(9492), 24);
			v125 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v126 = ceq_r(v125, R([vdupq_n_u32(0); 2]));
			v129 = v126;
			break 'b24;
		} else {
			v129 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v131 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v132 = (v131 as u32);
	(v134, v135, v136) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v137 = any(&v134);
			if v137 {
				v140 = clt_r(v135, v101);
				v141 = and_r(v134, v140);
				v142 = any(&v141);
				if v142 {
					'b35: {
						v145 = ia3ac78f4dd926cfc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, splat64(a0 as u64), v85, v135);
						v146 = cne_r(v145, splat(4294967295u32 as u32));
						v147 = v146;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v152 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v153 = i75c249c55aa3474b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v148, splat64(a0 as u64), a1, a2, v145, v152);
							v155 = bsl_r(v148, cne_r(v153, splat((0i64 as i32) as u32)), v146);
							v158 = v155;
							break 'b35;
						} else {
							v158 = v146;
							break 'b35;
						}
					}
					v159 = v158;
					v160 = bic_r(v141, v159);
					v163 = bsl_r(v141, add_r(v136, bsl_r(v160, splat(0u32 as u32), splat(1u32 as u32))), v136);
					if v142 {
						v165 = add_r(v135, splat(a7 as u32));
						(v134, v135, v136) = (v141, v165, v163);
						continue 'l25;
					} else {
						(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v163);
						break 'b30;
					}
				} else {
					(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v136);
					break 'b30;
				}
			} else {
				(v168, v169, v170, v171) = (v3, a6, splat(0u32 as u32), v136);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v172 = any(&v168);
				if v172 {
					v184 = clt_r(v169, v111);
					v185 = and_r(v168, v184);
					v186 = any(&v185);
					if v186 {
						'b47: {
							v190 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v191 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v192 = i0e8452dd14010265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, splat64(a0 as u64), v91, splat64(v50 as u64), v190, v169, v191);
							v196 = ceq_r(v192, splat((0i64 as i32) as u32));
							v197 = and_r(v185, v196);
							v198 = bic_r(v185, v197);
							v199 = any(&v198);
							if v199 {
								'b51: {
									if v84 {
										v209 = 1u32;
										break 'b51;
									} else {
										v209 = 0u32;
										break 'b51;
									}
								}
								v211 = bsl_r(v198, add_r(v170, splat(v209 as u32)), v170);
								v212 = v129;
								v213 = and_r(v198, v212);
								v214 = any(&v213);
								if v214 {
									v217 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v219 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v220 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v221 = ide4cbea5cb2fe08d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v213, a0, v34, v217, v219, v220, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v132);
									v223 = bsl_r(v213, add_r(v171, v221), v171);
									(v204, v205) = (v211, v223);
									break 'b47;
								} else {
									(v204, v205) = (v211, v171);
									break 'b47;
								}
							} else {
								(v204, v205) = (v170, v171);
								break 'b47;
							}
						}
						if v186 {
							v226 = add_r(v169, splat(a7 as u32));
							(v168, v169, v170, v171) = (v185, v226, v204, v205);
							continue 'l30;
						} else {
							(v174, v175) = (v205, v204);
							break 'b38;
						}
					} else {
						(v174, v175) = (v171, v170);
						break 'b38;
					}
				} else {
					(v174, v175) = (v171, v170);
					break 'b38;
				}
			}
			'b50: {
				v176 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v174, a6, a7, a8);
				v177 = i2090ef6c64a291f0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v175, a6, a7, a8);
				v179 = ceq_r(a6, splat(0u32 as u32));
				v180 = and_r(v3, v179);
				v181 = any(&v180);
				if v181 {
					'b54: {
						v229 = a9.wrapping_add(0u64);
						if v71 {
							v240 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v180, a3, v176);
							v243 = v240;
							break 'b54;
						} else {
							v243 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v229 as u64)) as *mut u32).write_unaligned(v243);
						v245 = a9.wrapping_add(4u64);
						if v84 {
							v247 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v180, a5, v177);
							v250 = v247;
							break 'b62;
						} else {
							v250 = 4294967295u32;
							break 'b62;
						}
					}
					(((v245 as u64)) as *mut u32).write_unaligned(v250);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v234 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v235 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v237 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v3, splat(v237 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v253, v254, v255, v256) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v257 = any(&v253);
					if v257 {
						v260 = clt_r(splat(v254 as u32), v101);
						v261 = and_r(v253, v260);
						v262 = any(&v261);
						if v262 {
							'b70: {
								v265 = add_r(splat(v254 as u32), a6);
								v266 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words2(iota(0)); stj_u32(v261, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v269 = clt_r(v265, v101);
								v270 = and_r(v261, v269);
								v271 = bic_r(v261, v269);
								v272 = any(&v270);
								if v272 {
									v275 = ia3ac78f4dd926cfc(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v270, splat64(a0 as u64), v85, v265);
									v278 = v275;
									break 'b70;
								} else {
									v278 = splat(v20 as u32);
									break 'b70;
								}
							}
							'b78: {
								v279 = bsl_r(v271, splat(4294967295u32 as u32), v278);
								v281 = cne_r(v279, splat(4294967295u32 as u32));
								v282 = and_r(v261, v281);
								v283 = bic_r(v261, v281);
								v284 = any(&v282);
								if v284 {
									v286 = i75c249c55aa3474b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v282, splat64(a0 as u64), a1, a2, v279, v266);
									v289 = v286;
									break 'b78;
								} else {
									v289 = splat(v28 as u32);
									break 'b78;
								}
							}
							'b86: {
								v290 = bsl_r(v283, splat((0i64 as i32) as u32), v289);
								v291 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v292 = cne_r(v290, splat((0i64 as i32) as u32));
								v293 = v292;
								v294 = bic_r(v261, v293);
								v295 = bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32));
								v296 = fla((cx.fp as u64).wrapping_add(16896), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v261, v295, a6, a7, a8);
								v298 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v261, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v261, 8);
								v301 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v305 = and_r(v292, ceq_r(v290, splat(v132 as u32)));
								v306 = bic_r(v261, v305);
								v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
								v308 = fla((cx.fp as u64).wrapping_add(17408), 8);
								i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v261, v307, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v261, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v261, 8);
								v314 = and_r(v292, splat(if ((v234 != 4294967295u32)) { u32::MAX } else { 0 }));
								v315 = and_r(v261, v314);
								v316 = any(&v315);
								if v316 {
									'b90: {
										if v316 {
											v349 = a1.wrapping_add(32u64);
											v350 = (((v349 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v350)) {
												v323 = 0u32;
												'l95: loop {
													v324 = add_r(splat(v234 as u32), v255);
													v325 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v326 = add_r(v324, v325);
													v327 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
													v328 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, a0, v327, v279);
													v329 = fla((cx.fp as u64).wrapping_add(25344), 80);
													i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, a0, v328);
													v331 = fla((cx.fp as u64).wrapping_add(37376), 80);
													cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v315, 80);
													v333 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v315, v329, v279, splat(v323 as u32));
													id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v315, a3, v326, v323, v333);
													if v316 {
														v356 = v323.wrapping_add(1u32);
														if v316 {
															v359 = (((v349 as u64)) as *const u32).read_unaligned();
															if ((v356 < v359)) {
																v323 = v356;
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
									v336 = add_r(splat(v234 as u32), v255);
									v337 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v338 = add_r(v336, v337);
									v340 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v341 = mul_r(splat(4u32 as u32), v338);
									{ let i = words2(v341); stj_u32(v315, v290, |j| ((0u64.wrapping_add((v340 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if9db1a02b881bcf8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v315, a3, v338, v290);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v320 = and_r(v261, v305);
								v321 = any(&v320);
								if v321 {
									v365 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v366 = add_r(v256, v365);
									v367 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v369 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v370 = ife0a62c1d4be3cfc(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, a0, v367, v279);
									v371 = fla((cx.fp as u64).wrapping_add(25344), 80);
									i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, a0, v370);
									v373 = fla((cx.fp as u64).wrapping_add(37376), 80);
									cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v320, 80);
									v375 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v320, v371, v279, splat(v369 as u32));
									v377 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v366));
									{ let i = words2(v377); stj_u64(v320, v375, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v383 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v384 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v386 = bsl_r(v261, add_r(v255, v384), v255);
							v387 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v388 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v390 = bsl_r(v261, add_r(v256, v388), v256);
							if v262 {
								v392 = v254.wrapping_add(a7);
								(v253, v254, v255, v256) = (v261, v392, v386, v390);
								continue 'l55;
							} else {
								(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v386, v390);
								break 'b65;
							}
						} else {
							(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v255, v256);
							break 'b65;
						}
					} else {
						(v395, v396, v397, v398, v399) = (v3, 0u32, splat(0u32 as u32), v255, v256);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v400 = any(&v395);
						if v400 {
							v408 = clt_r(splat(v396 as u32), v111);
							v409 = and_r(v395, v408);
							v410 = any(&v409);
							if v410 {
								'b79: {
									v413 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words2(iota(0)); stj_u64(v409, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v415 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v417 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v419 = i0e8452dd14010265(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, splat64(a0 as u64), v91, splat64(v50 as u64), v417, add_r(splat(v396 as u32), a6), v413);
									{ let i = words2(iota(0)); stj_u32(v409, v419, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v421 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v422 = ceq_r(v421, splat((1i64 as i32) as u32));
									v424 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v425 = (v424 != 0u32);
									v426 = and_r(v422, splat(1));
									v429 = cne_r(v426, splat(((v425 as i32)) as u32));
									v430 = bic_r(v409, v429);
									v432 = bsl_r(v430, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v433 = v129;
									v434 = and_r(v409, v433);
									v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
									v438 = and_r(v129, cne_r(v435, splat((0i64 as i32) as u32)));
									v439 = and_r(v409, v438);
									v440 = bic_r(v409, v438);
									v441 = any(&v439);
									if v441 {
										v445 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v447 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v448 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v450 = if3e0663f6e34807c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v439, a0, v34, v445, v447, v448, v432, 0u64, 0u32, 0u64, 0u32, v132);
										v453 = v450;
										break 'b79;
									} else {
										v453 = splat(v20 as u32);
										break 'b79;
									}
								}
								'b87: {
									v455 = bsl_r(v440, splat(0u32 as u32), v453);
									v456 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v84 {
										v458 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v460 = bsl_r(v409, cne_r(v458, splat((0i64 as i32) as u32)), splat(if v84 { u32::MAX } else { 0 }));
										v463 = v460;
										break 'b87;
									} else {
										v463 = splat(if v84 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v464 = v463;
									v465 = bic_r(v409, v464);
									v466 = bsl_r(v465, splat(0u32 as u32), splat(1u32 as u32));
									v467 = fla((cx.fp as u64).wrapping_add(16896), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v466, a6, a7, a8);
									v469 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v409, 8);
									v472 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v473 = v455;
									v474 = fla((cx.fp as u64).wrapping_add(17408), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v473, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v409, 8);
									v478 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v479 = v432;
									v482 = ceq_r(v479, splat(v132 as u32));
									v483 = bic_r(v409, v482);
									v484 = bsl_r(v483, splat(0u32 as u32), v473);
									v485 = fla((cx.fp as u64).wrapping_add(17920), 8);
									i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v409, v484, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v409, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v409, 8);
									if v84 {
										v490 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v492 = bsl_r(v409, cne_r(v490, splat((0i64 as i32) as u32)), splat(if v84 { u32::MAX } else { 0 }));
										v495 = v492;
										break 'b97;
									} else {
										v495 = splat(if v84 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v496 = v495;
									v497 = and_r(v409, v496);
									v498 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
									v501 = and_r(v495, cne_r(v498, splat(4294967295u32 as u32)));
									v502 = and_r(v409, v501);
									v503 = any(&v502);
									if v503 {
										v505 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v506 = add_r(v505, v397);
										v507 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v508 = add_r(v506, v507);
										v509 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v502, a5, v508, 0u32, v509);
										v511 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
										v512 = add_r(v511, v397);
										v513 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v514 = add_r(v512, v513);
										v515 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
										v517 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v518 = mul_r(splat(4u32 as u32), v514);
										{ let i = words2(v518); stj_u32(v502, v515, |j| ((0u64.wrapping_add((v517 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if9db1a02b881bcf8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v502, a5, v514, v515);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v528 = cne_r(v473, splat(0u32 as u32));
									v529 = and_r(v409, v528);
									v530 = any(&v529);
									if v530 {
										'b114: {
											v533 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v535 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v536 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v234 != 4294967295u32)) {
												v555 = a3;
												break 'b114;
											} else {
												v555 = 0u64;
												break 'b114;
											}
										}
										v556 = add_r(splat(v234 as u32), v398);
										v557 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v558 = add_r(v556, v557);
										v559 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v561 = i476eb8cecfa813ff(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v529, a0, v34, v533, v535, v536, v479, v555, v558, a4, add_r(v399, v559), v132);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v540 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v541 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v543 = bsl_r(v409, add_r(v397, v541), v397);
								v544 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v545 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v547 = bsl_r(v409, add_r(v398, v545), v398);
								v548 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v549 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v551 = bsl_r(v409, add_r(v399, v549), v399);
								if v410 {
									v563 = v396.wrapping_add(a7);
									(v395, v396, v397, v398, v399) = (v409, v563, v543, v547, v551);
									continue 'l65;
								} else {
									v402 = v551;
									break 'b73;
								}
							} else {
								v402 = v399;
								break 'b73;
							}
						} else {
							v402 = v399;
							break 'b73;
						}
					}
					v404 = (words2(v402)[first(&v3) & 7] as u32);
					v405 = i01738252fb3ecaaf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v404, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f1670fdb06ed6c9(cx: Cx) {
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
	i841dfc74ce1da88c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f44813f1a50178f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v133: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68 as u64)) as *mut u32).write_unaligned(0u32);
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v60, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v60, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v60, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v60, v105);
							if v107 {
								v133 = a1.wrapping_add((((v76.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = i5c071cf8b7fece2c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v43;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v140 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v83, a3, v142);
						if v61 {
							v145 = v76.wrapping_add(1u32);
							if v61 {
								if ((v145 < v46)) {
									v76 = v145;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atom_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f66167e42aee73b(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = i98946b3d38ded017(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = i528cbaef325574fc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f941c1837496b7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v56: u32;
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
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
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
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v447: u32;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: u64;
	let mut v460: u32;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v340: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v363: R<2>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v317: u32;
	let mut v320: R<4>;
	let mut v371: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v478: u32;
	let mut v479: u64;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v489: R<4>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v513: R<2>;
	let mut v519: R<2>;
	let mut v521: R<4>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v527: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v408: R<2>;
	let mut v409: u32;
	let mut v531: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<4>;
	let mut v543: R<4>;
	let mut v545: R<4>;
	let mut v546: R<2>;
	let mut v549: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v395: R<4>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v373: R<2>;
	let mut v375: u32;
	let mut v377: R<4>;
	let mut v382: R<4>;
	let mut v383: i32;
	let mut v387: R<2>;
	let mut v410: bool;
	let mut v406: R<2>;
	let mut v554: R<2>;
	let mut v556: R<4>;
	let mut v561: R<2>;
	let mut v567: R<2>;
	let mut v584: R<2>;
	let mut v588: R<2>;
	let mut v589: R<4>;
	let mut v592: R<2>;
	let mut v593: u32;
	let mut v401: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v572: u32;
	let mut v573: u64;
	let mut v574: R<4>;
	let mut v576: R<2>;
	let mut v594: bool;
	let mut v430: R<4>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v412: R<2>;
	let mut v415: R<4>;
	let mut v582: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: bool;
	let mut v436: u32;
	let mut v606: R<4>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v612: u32;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v625: R<2>;
	let mut v628: R<2>;
	let mut v634: R<2>;
	let mut v636: R<4>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v648: u32;
	let mut v649: u64;
	let mut v650: R<4>;
	let mut v651: R<4>;
	let mut v653: R<4>;
	let mut v658: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v676: u32;
	let mut v677: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v681: u32;
	v13 = k;
	v56 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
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
			v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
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
				v174 = i0c14940c01a64901(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = i429dc1c074671160(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = iab4edc08fc7c7173(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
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
									v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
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
										v278 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, 0u32);
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(splat(v297 as u32), v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = i2f24203850672243(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v297);
														i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, splat(v297 as u32), v311);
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
													v320 = ibb0f5693403ff9d2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v320);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v325 = eq64(v255, splat64((0i64 as i64) as u64));
											v326 = bic_r(v300, v325);
											v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v330 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v336 = v328;
											sta_u32(v335, v300, v336);
											i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v336);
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
										v340 = id4ecb20dffc7f138(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v293, v137, v146, v149, v104, v171);
										v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v340), splat(4u32 as u32))));
										v347 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v293, v344), 1);
										v349 = add_r(splat(5u32 as u32), and_r(v347, splat(7)));
										v353 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v349), 4);
										v354 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v353);
										v356 = lt64s(splat64((0i64 as i64) as u64), v255);
										v357 = and_r(v293, v356);
										v358 = any(&v357);
										if v358 {
											(v369, v370) = (v357, 0u32);
											'l44: loop {
												'b58: {
													v371 = any(&v369);
													if v371 {
														v390 = clt_r(splat(v370 as u32), v204);
														v391 = and_r(v369, v390);
														v392 = any(&v391);
														if v392 {
															v395 = i2f24203850672243(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v391, v76, v137, v140, v143, v146, v205, v149, v104, v199, v370);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v391, v354, v286, splat(v370 as u32), v395);
															v397 = bic_r(v391, v292);
															v398 = any(&v397);
															if v398 {
																v401 = v370.wrapping_add(1u32);
																(v369, v370) = (v397, v401);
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
												v373 = bic_r(v357, v292);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v373, v354, v286, v204, v255);
												v375 = ((-1i64 as i32) as u32);
												v377 = lda_u64(add64(v354, splat64(600u64 as u64)), v373);
												v382 = add64(v354, add64(v377, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
												v383 = (v375 as i32);
												sta_u32(v382, v373, splat(v383 as u32));
												i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v373, v354, v286, splat(v383 as u32));
												v387 = bsl_r(v373, add_r(v286, splat(1u32 as u32)), v286);
												v363 = v387;
												break 'b45;
											}
										} else {
											v363 = v286;
											break 'b45;
										}
									}
									'b60: {
										v365 = lt64s(splat64((0i64 as i64) as u64), v264);
										v366 = and_r(v293, v365);
										v367 = any(&v366);
										if v367 {
											(v408, v409) = (v366, 0u32);
											'l59: loop {
												'b73: {
													v410 = any(&v408);
													if v410 {
														v425 = clt_r(splat(v409 as u32), v204);
														v426 = and_r(v408, v425);
														v427 = any(&v426);
														if v427 {
															v430 = i2f24203850672243(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v426, v76, v137, v140, v143, v146, v205, v149, v104, v199, v409);
															i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v426, v354, v363, splat(v409 as u32), v430);
															v432 = bic_r(v426, v292);
															v433 = any(&v432);
															if v433 {
																v436 = v409.wrapping_add(1u32);
																(v408, v409) = (v432, v436);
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
												v412 = bic_r(v366, v292);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v412, v354, v363, v204, v264);
												v415 = lda_u64(add64(v354, splat64(600u64 as u64)), v412);
												sta_u32(add64(v354, add64(v415, cat_w(mul_r(splat(4u32 as u32), v363), R([vdupq_n_u32(0); 2])))), v412, splat((1i64 as i32) as u32));
												i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v412, v354, v363, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v406 = orr_r(v292, v293);
									v244 = v406;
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
						v440 = ceq_r(v200, splat(268435455u32 as u32));
						v441 = and_r(v245, v440);
						v442 = orr_r(v244, v441);
						v443 = bic_r(v245, v442);
						v444 = any(&v443);
						if v444 {
							'b39: {
								v447 = (((v153 as u64)) as *const u32).read_unaligned();
								v451 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v447 as u32), v104), splat(2u32 as u32))));
								v454 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v443, v451), 1);
								v456 = v454;
								v457 = v227;
								v458 = and_r(v443, v457);
								v459 = (cx.fp as u64).wrapping_add(23584);
								v460 = (((base_on(&v458, (v459 as u64)) as u64)) as *const u32).read_unaligned();
								v462 = and_r(v227, splat(if ((v460 != 0u32)) { u32::MAX } else { 0 }));
								v463 = v462;
								v464 = and_r(v443, v463);
								v465 = any(&v464);
								if v465 {
									v468 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v469 = i7cd0bd6fdbca68c2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v205 as u64), splat64(v149 as u64), v104, v199, v468);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v472 = v456;
								v474 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v475 = and_r(v443, v474);
								v476 = any(&v475);
								if v476 {
									'b61: {
										v478 = (((v206 as u64)) as *const u32).read_unaligned();
										v479 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v475, v76, v478);
										v480 = fla((cx.fp as u64).wrapping_add(32768), 176);
										cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v475, 176);
										v482 = fla((cx.fp as u64).wrapping_add(39424), 48);
										cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 48), [(v205 as u64); 8], &v475, 48);
										v484 = mul_r(splat(8u32 as u32), v174);
										v487 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(2u32 as u32))));
										v489 = add64(splat64(v146 as u64), cat_w(v487, R([vdupq_n_u32(0); 2])));
										v490 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v475, v487), 1);
										v491 = i4d348d17b8557e6b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v475, v480, splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v482, splat64(v149 as u64), v104, v199, v490);
										v492 = mul_r(splat(8u32 as u32), v200);
										v495 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(0u32 as u32))));
										{ let i = words2(v495); stj_u32(v475, v174, |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v501 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(1u32 as u32))));
										{ let i = words2(v501); stj_u32(v475, v491, |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v507 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(2u32 as u32))));
										{ let i = words2(v507); stj_u32(v475, splat(0u32 as u32), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v513 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(3u32 as u32))));
										{ let i = words2(v513); stj_u32(v475, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v519 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(4u32 as u32))));
										v521 = add64(splat64(v479 as u64), cat_w(v519, R([vdupq_n_u32(0); 2])));
										v522 = and_r(v475, v463);
										v523 = bic_r(v475, v463);
										v524 = any(&v522);
										if v524 {
											v531 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v522, v487), 1);
											v534 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v484, splat(1u32 as u32))));
											v537 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v522, v534), 1);
											v538 = sub_r(v537, splat(1u32 as u32));
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v522, 176);
											v540 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v522, v480, v531, v491);
											v541 = fla((cx.fp as u64).wrapping_add(39168), 80);
											idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v522, v480, v540);
											v543 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v522, 80);
											v545 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v522, v541, v491, v538);
											v546 = lo::<2, 4>(v545);
											v549 = v546;
											break 'b61;
										} else {
											v549 = splat(v56 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v519); stj_u32(v475, bsl_r(v523, splat(0u32 as u32), v549), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v554 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(5u32 as u32))));
										v556 = add64(splat64(v479 as u64), cat_w(v554, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v554); stj_u32(v475, bsl_r(v523, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v561 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(6u32 as u32))));
										{ let i = words2(v561); stj_u32(v475, splat(0u32 as u32), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v567 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v492, splat(7u32 as u32))));
										{ let i = words2(v567); stj_u32(v475, splat(0u32 as u32), |j| ((0u64.wrapping_add((v479 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v524 {
											v572 = (((v209 as u64)) as *const u32).read_unaligned();
											v573 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v522, v76, v572);
											v574 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v576 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ifa85ff47ba8023d2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v522, splat64(v76 as u64), splat64(v146 as u64), splat64(v205 as u64), splat64(v573 as u64), v175, v574, v204, splat(if false { u32::MAX } else { 0 }), orr_r(v576, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v582 = orr_r(v442, v475);
									v527 = v582;
									break 'b55;
								} else {
									v527 = v442;
									break 'b55;
								}
							}
							v528 = bic_r(v443, v527);
							v529 = any(&v528);
							if v529 {
								v584 = add_r(splat(5u32 as u32), v175);
								v588 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v528, v584), 4);
								v589 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v528, v76, v588);
								(v592, v593) = (v528, 0u32);
								'l70: loop {
									'b81: {
										v594 = any(&v592);
										if v594 {
											v601 = clt_r(splat(v593 as u32), v204);
											v602 = and_r(v592, v601);
											v603 = any(&v602);
											if v603 {
												v606 = i2f24203850672243(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v602, v76, v137, v140, v143, v146, v205, v149, v104, v199, v593);
												i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v602, v589, v200, splat(v593 as u32), v606);
												v608 = bic_r(v602, v527);
												v609 = any(&v608);
												if v609 {
													v612 = v593.wrapping_add(1u32);
													(v592, v593) = (v608, v612);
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
										v596 = and_r(v528, v457);
										v597 = bic_r(v528, v457);
										v598 = any(&v596);
										if v598 {
											v615 = ieab9781089b6e6bb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v137, v146, v149, v104, v171, v173);
											v616 = i675402ab7c3ee649(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v615, v171, v173);
											v619 = v616;
											break 'b86;
										} else {
											v619 = splat(v56 as u32);
											break 'b86;
										}
									}
									'b89: {
										v620 = bsl_r(v597, splat(4294967295u32 as u32), v619);
										if v598 {
											v625 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v620), splat(2u32 as u32))));
											v628 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v596, v625), 1);
											i81a209ee110aa96a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v589, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v628), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v634 = v472;
										v636 = lda_u64(add64(v589, splat64(600u64 as u64)), v528);
										v641 = add64(v589, add64(v636, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v642 = v634;
										sta_u32(v641, v528, v642);
										i194cbf3e66a2fbce(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v528, v589, v200, v642);
										v645 = and_r(v528, v463);
										v646 = any(&v645);
										if v646 {
											v648 = (((v209 as u64)) as *const u32).read_unaligned();
											v649 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v645, v76, v648);
											v650 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v651 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v645, 176);
											v653 = fla((cx.fp as u64).wrapping_add(39424), 48);
											cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 48), [(v205 as u64); 8], &v645, 48);
											v658 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v661 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v645, v658), 1);
											v662 = i4d348d17b8557e6b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v645, v651, splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), v653, splat64(v149 as u64), v104, v199, v661);
											v663 = cne_r(v662, splat(4294967295u32 as u32));
											v664 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ifa85ff47ba8023d2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v645, splat64(v76 as u64), splat64(v146 as u64), splat64(v205 as u64), splat64(v649 as u64), v175, v650, v204, v663, orr_r(v664, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v672 = and_r(v462, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v673 = and_r(v528, v672);
									v674 = any(&v673);
									if v674 {
										v676 = (((v209 as u64)) as *const u32).read_unaligned();
										v677 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v673, v76, v676);
										v678 = (((v206 as u64)) as *const u32).read_unaligned();
										v679 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v673, v76, v678);
										v681 = (((v679.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i6dfcf4b363c99f27(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v673, splat64(v677 as u64), splat(v681 as u32), v175, v589, v200);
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

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7fc611deb5101892(cx: Cx) {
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
	i1baf0e9d151f5b40(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i802477b4cda94e39(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8033b2ea833f4286(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

