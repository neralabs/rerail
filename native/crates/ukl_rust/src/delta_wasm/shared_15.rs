//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2e7b66f246fa9e3e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v6: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u64;
	let mut v146: u32;
	let mut v129: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v152: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7936), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = (((v54.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v63 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v52) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				v110 = (((v74.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v116 = v71.wrapping_add(8u64);
						v117 = (((v116 as u64)) as *const u32).read_unaligned();
						v118 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v106, v54, v117);
						v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v121 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v106, v54, v120);
						v123 = (((v74.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v126 = v121.wrapping_add(((((v123 as u32)) as u64)));
						if v107 {
							v146 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v146)) {
								v129 = 0u32;
								'l17: loop {
									v132 = (344u32.wrapping_add(4u32.wrapping_mul(v129)) as u64);
									v133 = v118.wrapping_add(v132);
									v135 = (((v126.wrapping_add(v132) as u64)) as *const u32).read_unaligned();
									(((v133 as u64)) as *mut u32).write_unaligned(v135);
									if v107 {
										v152 = v129.wrapping_add(1u32);
										if v107 {
											if ((v152 < v146)) {
												v129 = v152;
												continue 'l17;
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
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v138 = (((v116 as u64)) as *const u32).read_unaligned();
					v139 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v106, v54, v138);
					v140 = (((v116 as u64)) as *const u32).read_unaligned();
					v141 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v106, v62, v140);
					v143 = (((v141.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v106, v139, v143);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ea9649e69c1f63c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `rx_class`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ec2d6f72db21a56(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v70: bool;
	v3 = k;
	v13 = (l64(a0)[first(&v3) & 7] as u64);
	v15 = eq64(a0, splat64(v13 as u64));
	v16 = bic_r(v3, v15);
	v17 = any(&v16);
	if v17 {
		'b5: {
			v20 = ceq_r(a1, splat(92u32 as u32));
			v21 = and_r(v3, v20);
			v22 = bic_r(v3, v20);
			v23 = any(&v21);
			if v23 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v21, splat(10u32 as u32));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v31 = any(&v22);
		if v31 {
			'b10: {
				v34 = ceq_r(a1, splat(91u32 as u32));
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v40 = add64(a0, splat64(44u64 as u64));
					v41 = lda_u32(v40, v35);
					sta_u32(v40, v35, add_r(v41, splat(1u32 as u32)));
					sta_u32(add64(a0, splat64(40u64 as u64)), v35, splat(7u32 as u32));
					break 'b10;
				} else {
					break 'b10;
				}
			}
			v48 = any(&v36);
			if v48 {
				'b15: {
					v51 = ceq_r(a1, splat(93u32 as u32));
					v52 = and_r(v36, v51);
					v53 = bic_r(v36, v51);
					v54 = any(&v52);
					if v54 {
						v57 = add64(a0, splat64(44u64 as u64));
						v58 = lda_u32(v57, v52);
						sta_u32(v57, v52, sub_r(v58, splat(1u32 as u32)));
						v61 = add64(a0, splat64(40u64 as u64));
						v62 = lda_u32(v57, v52);
						v64 = ceq_r(v62, splat(0u32 as u32));
						v65 = bic_r(v52, v64);
						sta_u32(v61, v52, bsl_r(v65, splat(9u32 as u32), splat(0u32 as u32)));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v70 = any(&v53);
				if v70 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v53, splat(9u32 as u32));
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
		i614113b8f0499154(cx, fp.wrapping_add(0), v3, v13, a1);
		return ;
	}
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ee3c7441e89042a(cx: Cx) {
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
	i047e9c87a3081d99(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f340acc7ed39655(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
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
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	ifda0216f638d56dc(cx, fp.wrapping_add(38912), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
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
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				i611b8821592718e6(cx, fp.wrapping_add(38912), v100, v50, v65, v68, false, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4efe24dd03617c6(cx, fp.wrapping_add(38912), v100, v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				i4f9879bb9be50fdf(cx, fp.wrapping_add(38912), v100, v112, v109, v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = if4efe24dd03617c6(cx, fp.wrapping_add(38912), v100, v50, v122);
				v124 = i37d72ddece81514c(cx, fp.wrapping_add(38912), v100, v103, v109, v91);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f5ee68825417fac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v165: R<2>;
	let mut v168: u64;
	let mut v175: u64;
	let mut v173: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v125, a0, v29, bsl_r(v132, v42, v129), 8u32);
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v165 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v165, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = i8352ca5f03c55503(cx, fp.wrapping_add(9216), v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
			if ((v103 >= 8u32)) {
				v168 = (!0u64);
				v175 = v168;
				break 'b14;
			} else {
				v173 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v175 = v173;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v175 as u64));
	}
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2f8f1d3e72e18f02(cx: Cx) {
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
	i4a587c1549ca1664(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2fbb51f8fea01d70(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v9: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v114: R<2>;
	let mut v111: u32;
	let mut v112: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: u32;
	let mut v127: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v128: R<2>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v164: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v171: R<2>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v172: u32;
	let mut v190: R<2>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v241: u32;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v290: R<2>;
	let mut v292: R<4>;
	let mut v293: R<2>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(47104);
	ifda0216f638d56dc(cx, fp.wrapping_add(30208), v9, v61.wrapping_sub(v62));
	v65 = fla((fp as u64).wrapping_add(8704), 176);
	v66 = (l64(v65)[first(&v9) & 7] as u64);
	core::ptr::copy((v66 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v68 = ic2c17aa8155b9af3(cx, fp.wrapping_add(30208), v9, a29);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ib9bd12cf59c960a7(cx, fp.wrapping_add(30208), v9, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v59) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v88 = a29.wrapping_sub(v72);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = and_r(v9, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v94 = a27.wrapping_add(0u64);
					v99 = (((v86.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v88 >= v99);
					if v100 {
						v114 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v111 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v112 = (v111 != 0u32);
							if v112 {
								v127 = splat(if v112 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v123 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v125 = bsl_r(v91, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
								v127 = v125;
								break 'b13;
							}
						}
						v128 = bsl_r(v91, v127, splat(if v100 { u32::MAX } else { 0 }));
						v114 = v128;
						break 'b8;
					}
				}
				v115 = v114;
				v116 = bic_r(v91, v115);
				v118 = (words2(bsl_r(v116, splat(0u32 as u32), splat(1u32 as u32)))[first(&v91) & 7] as u32);
				(((v94 as u64)) as *mut u32).write_unaligned(v118);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v105 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v106 = (v105 != 0u32);
		if v106 {
			return ;
		} else {
			'b16: {
				v131 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v79 as u64) as *const u8, (v131 as u64) as *mut u8, 144);
				v133 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v133 as u64) as *mut u8, 176);
				v136 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = if4efe24dd03617c6(cx, fp.wrapping_add(36864), v9, v133, v136);
				v138 = (((v79 as u64)) as *const u64).read_unaligned();
				v140 = v137.wrapping_add(((v138 as u64)));
				v142 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = if4efe24dd03617c6(cx, fp.wrapping_add(30208), v9, v61, v142);
				v145 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = if4efe24dd03617c6(cx, fp.wrapping_add(30208), v9, v61, v145);
				v148 = (((v140.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v150 = (((v140.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v148 < v150)) {
					v155 = v148;
					break 'b16;
				} else {
					v155 = v150;
					break 'b16;
				}
			}
			'b19: {
				v157 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v159 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v157 < v159)) {
					v164 = v157;
					break 'b19;
				} else {
					v164 = v159;
					break 'b19;
				}
			}
			(v166, v167, v168) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v169 = any(&v166);
					if v169 {
						v175 = clt_r(v167, splat(v155 as u32));
						v176 = and_r(v166, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = ib6008c00ebf4e68e(cx, fp.wrapping_add(30208), v176, v61, v143, v146, splat(v164 as u32), v181, v167);
							v183 = v182;
							v184 = bic_r(v176, v183);
							v187 = bsl_r(v176, add_r(v168, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))), v168);
							if v177 {
								v190 = add_r(v167, splat(a31 as u32));
								(v166, v167, v168) = (v176, v190, v187);
								continue 'l20;
							} else {
								v171 = v187;
								break 'b25;
							}
						} else {
							v171 = v168;
							break 'b25;
						}
					} else {
						v171 = v168;
						break 'b25;
					}
				}
				'b30: {
					v172 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(30208), v9, v171, a30, a31, a27);
					if v92 {
						v193 = a28.wrapping_add(0u64);
						v194 = i03f1f8cd0ca41f1c(cx, fp.wrapping_add(30208), v91, v146, v172);
						(((v193 as u64)) as *mut u32).write_unaligned(v194);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v200 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v155)) {
					(v203, v204) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v205 = add_r(splat(v203 as u32), a30);
							v206 = clt_r(v205, splat(v155 as u32));
							v207 = v206;
							v208 = and_r(v9, v207);
							v209 = any(&v208);
							if v209 {
								v213 = (fp as u64).wrapping_add(21000);
								v214 = (((v213 as u64)) as *const u32).read_unaligned();
								v215 = i589f51f9ebfabdf8(cx, fp.wrapping_add(30208), v208, v61, v143, v146, v164, v214, v205);
								v216 = bsl_r(v208, v215, v206);
								v219 = v216;
								break 'b36;
							} else {
								v219 = v206;
								break 'b36;
							}
						}
						'b41: {
							v220 = v219;
							v221 = bic_r(v9, v220);
							v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
							v223 = (fp as u64).wrapping_add(28416);
							v224 = (fp as u64).wrapping_add(33280);
							iffac975b450d753c(cx, fp.wrapping_add(30208), v9, v222, a30, a31, a27, v223.wrapping_sub(v224));
							v227 = cne_r(v222, splat(0u32 as u32));
							v230 = and_r(v227, splat(if ((v200 != 4294967295u32)) { u32::MAX } else { 0 }));
							v231 = and_r(v9, v230);
							v232 = any(&v231);
							if v232 {
								'b43: {
									v234 = add_r(splat(v200 as u32), v204);
									v235 = fla((fp as u64).wrapping_add(28416), 8);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v234, v236);
									if v232 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v231, v245), 1);
											icba0895d6a00802d(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v241 as u32), v248);
											if v232 {
												v255 = v241.wrapping_add(1u32);
												if v232 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v232 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = iedd7398fd8dc28ae(cx, fp.wrapping_add(30208), v231, v140, v205, v263);
											icba0895d6a00802d(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v264 as u32), v265);
											if v232 {
												v280 = v263.wrapping_add(1u32);
												if v232 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words2(v270); stj_u32(v231, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								ia670c5e0693b20f1(cx, fp.wrapping_add(31744), v231, v146, v237, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v209 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205)), splat(32u32 as u32));
								v292 = add64(splat64(v143 as u64), cat_w(v290, R([vdupq_n_u32(0); 2])));
								v293 = bic_r(v208, v230);
								{ let i = words2(v290); stj_u32(v208, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v204, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v203.wrapping_add(a31);
							if v301 {
								if ((v303 < v155)) {
									(v203, v204) = (v303, v300);
									continue 'l33;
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
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2fd2de50d34f0acd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `src_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3007c534346f6b64(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v97: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1))));
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 2]))), v72);
											v83 = i8a7fbb0fe790aa01(cx, fp.wrapping_add(19456), v72, a0, v82, v21);
											v84 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `wv_port`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3011ee57407fea58(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = i7216aefa5d9c3c6c(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i4baba3bf9fe63f83(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `named_blocks_named_blocks_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i302760f31e447447(cx: Cx) {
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
	i691249832d837907(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i305b94b27be193b2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i8b769dbf24f53514(cx, fp.wrapping_add(3584), v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = id27ea51dbe20bbb0(cx, fp.wrapping_add(3584), v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i308631ac078b794e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v110: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v124: i32;
	let mut v125: u64;
	let mut v157: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v141: u64;
	let mut v145: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v155: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v170: u64;
	let mut v160: u64;
	let mut v181: u64;
	let mut v279: u32;
	let mut v280: u64;
	let mut v284: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v297: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v195: u32;
	let mut v197: u64;
	let mut v198: u64;
	let mut v304: u64;
	let mut v366: u64;
	let mut v199: u64;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v314: u64;
	let mut v318: u64;
	let mut v321: u64;
	let mut v322: u64;
	let mut v328: u64;
	let mut v329: u32;
	let mut v332: u32;
	let mut v334: u32;
	let mut v335: u32;
	let mut v337: u32;
	let mut v338: u64;
	let mut v340: u32;
	let mut v342: u32;
	let mut v344: u32;
	let mut v347: u64;
	let mut v351: u64;
	let mut v354: u64;
	let mut v355: u64;
	let mut v362: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v380: u32;
	let mut v385: u64;
	let mut v386: u64;
	let mut v387: u64;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u64;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v416: u32;
	let mut v418: u32;
	let mut v421: u64;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v445: u64;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u32;
	let mut v215: u32;
	let mut v218: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v235: bool;
	let mut v204: u64;
	let mut v452: u64;
	let mut v240: u64;
	let mut v205: bool;
	let mut v454: u32;
	let mut v456: u32;
	let mut v458: u32;
	let mut v461: u64;
	let mut v465: u64;
	let mut v468: u64;
	let mut v469: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v249: u64;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v258: u64;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: u64;
	let mut v273: u64;
	let mut v244: u64;
	let mut v245: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			v61 = a1.wrapping_add(48u32);
			v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
			v66 = (((v64 as i32)) as u32);
			v67 = (18446744073709551608u64 as u32);
			v68 = (v61 & v67);
			v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
			if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
				v77 = v32.wrapping_mul(v40);
				v79 = (v77.wrapping_shr(6u64 as u32) as u32);
				v81 = (((v77 as u32)) & 63u32);
				v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
				v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
				v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
				v94 = v90.wrapping_shl(1u64 as u32);
				v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
				v75 = v101;
				break 'b6;
			} else {
				if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
					'b15: {
						v110 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
						v114 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
						v117 = ((((v110 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
						v118 = (v110 & 65535u64);
						v119 = v32.wrapping_mul(v117);
						v122 = v119.wrapping_add(v32.wrapping_mul(v118).wrapping_shr(16u64 as u32));
						v124 = (((v40 == 0u64)) as i32);
						v125 = v32.wrapping_mul(v40);
						if ((v124 != (0i64 as i32))) {
							v157 = 0u64;
							break 'b15;
						} else {
							v134 = (v125.wrapping_shr(6u64 as u32) as u32);
							v136 = (((v125 as u32)) & 63u32);
							v138 = v70.wrapping_add(v134.wrapping_shl(3u32 as u32));
							v141 = (((a0.wrapping_add(((v138 as u64))) as u64)) as *const u64).read_unaligned();
							v145 = (((a0.wrapping_add(((v138.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v148 = v141.wrapping_shr(((((v136 & 63u32)) as u64)) as u32);
							v149 = v145.wrapping_shl(1u64 as u32);
							v155 = (((v148 | v149.wrapping_shl(((((63u32.wrapping_sub(v136) & 63u32)) as u64)) as u32))) & v55);
							v157 = v155;
							break 'b15;
						}
					}
					v160 = v44.wrapping_add(v122).wrapping_add(v114).wrapping_add(v157);
					v75 = v160;
					break 'b6;
				} else {
					if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
						'b20: {
							v165 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as u64);
							v170 = 1u64.wrapping_shl(((((v165 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
							if ((((((v166 >= 64u64)) as i32)) != (0i64 as i32))) {
								v181 = 18446744073709551615u64;
								break 'b20;
							} else {
								v181 = v170;
								break 'b20;
							}
						}
						v185 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
						v186 = (v185 as u64);
						v187 = a1.wrapping_add(56u32);
						v190 = (((a0.wrapping_add(((v187 as u64))) as u64)) as *const u32).read_unaligned();
						v192 = (((v190 as i32)) as u32);
						v193 = (v187 & v67);
						v195 = v193.wrapping_add(v192.wrapping_mul(8u32));
						(v197, v198) = (v186, 0u64);
						'l25: loop {
							'b34: {
								v199 = v197.wrapping_sub(v198);
								if ((((((v199 > 1u64)) as i32)) != (0i64 as i32))) {
									'b36: {
										v208 = v198.wrapping_add(v199.wrapping_shr(1u64 as u32));
										v209 = v208.wrapping_mul(v166);
										v211 = (v209.wrapping_shr(6u64 as u32) as u32);
										v213 = (((v209 as u32)) & 63u32);
										v215 = v195.wrapping_add(v211.wrapping_shl(3u32 as u32));
										v218 = (((a0.wrapping_add(((v215 as u64))) as u64)) as *const u64).read_unaligned();
										v222 = (((a0.wrapping_add(((v215.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v225 = v218.wrapping_shr(((((v213 & 63u32)) as u64)) as u32);
										v226 = v222.wrapping_shl(1u64 as u32);
										v235 = (((((((((v225 | v226.wrapping_shl(((((63u32.wrapping_sub(v213) & 63u32)) as u64)) as u32))) & v181)) <= v32)) as i32)) != (0i64 as i32));
										if v235 {
											v240 = v208;
											break 'b36;
										} else {
											v240 = v198;
											break 'b36;
										}
									}
									'b41: {
										if v235 {
											v244 = v197;
											break 'b41;
										} else {
											v244 = v208;
											break 'b41;
										}
									}
									v245 = any(&v8);
									if v245 {
										(v197, v198) = (v244, v240);
										continue 'l25;
									} else {
										v204 = 0u64;
										break 'b34;
									}
								} else {
									v204 = v198;
									break 'b34;
								}
							}
							v205 = any(&v8);
							if v205 {
								v249 = v204.wrapping_mul(v40);
								v251 = (v249.wrapping_shr(6u64 as u32) as u32);
								v253 = (((v249 as u32)) & 63u32);
								v255 = v70.wrapping_add(v251.wrapping_shl(3u32 as u32));
								v258 = (((a0.wrapping_add(((v255 as u64))) as u64)) as *const u64).read_unaligned();
								v262 = (((a0.wrapping_add(((v255.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v265 = v258.wrapping_shr(((((v253 & 63u32)) as u64)) as u32);
								v266 = v262.wrapping_shl(1u64 as u32);
								v273 = v44.wrapping_add(((((v265 | v266.wrapping_shl(((((63u32.wrapping_sub(v253) & 63u32)) as u64)) as u32))) & v55)));
								v75 = v273;
								break 'b6;
							} else {
								v75 = 0u64;
								break 'b6;
							}
						}
					} else {
						if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
							'b26: {
								v279 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v280 = (v279 as u64);
								v284 = 1u64.wrapping_shl(((((v279 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v280 >= 64u64)) as i32)) != (0i64 as i32))) {
									v304 = 18446744073709551615u64;
									break 'b26;
								} else {
									v304 = v284;
									break 'b26;
								}
							}
							v305 = v32.wrapping_mul(v280);
							v307 = (v305.wrapping_shr(6u64 as u32) as u32);
							v309 = (((v305 as u32)) & 63u32);
							v311 = v70.wrapping_add(v307.wrapping_shl(3u32 as u32));
							v314 = (((a0.wrapping_add(((v311 as u64))) as u64)) as *const u64).read_unaligned();
							v318 = (((a0.wrapping_add(((v311.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v321 = v314.wrapping_shr(((((v309 & 63u32)) as u64)) as u32);
							v322 = v318.wrapping_shl(1u64 as u32);
							v328 = (((v321 | v322.wrapping_shl(((((63u32.wrapping_sub(v309) & 63u32)) as u64)) as u32))) & v304);
							v329 = a1.wrapping_add(56u32);
							v332 = (((a0.wrapping_add(((v329 as u64))) as u64)) as *const u32).read_unaligned();
							v334 = (((v332 as i32)) as u32);
							v335 = (v329 & v67);
							v337 = v335.wrapping_add(v334.wrapping_mul(8u32));
							v338 = v328.wrapping_mul(v40);
							v340 = (v338.wrapping_shr(6u64 as u32) as u32);
							v342 = (((v338 as u32)) & 63u32);
							v344 = v337.wrapping_add(v340.wrapping_shl(3u32 as u32));
							v347 = (((a0.wrapping_add(((v344 as u64))) as u64)) as *const u64).read_unaligned();
							v351 = (((a0.wrapping_add(((v344.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v354 = v347.wrapping_shr(((((v342 & 63u32)) as u64)) as u32);
							v355 = v351.wrapping_shl(1u64 as u32);
							v362 = v44.wrapping_add(((((v354 | v355.wrapping_shl(((((63u32.wrapping_sub(v342) & 63u32)) as u64)) as u32))) & v55)));
							v75 = v362;
							break 'b6;
						} else {
							'b27: {
								v292 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
								v293 = (v292 as u64);
								v297 = 1u64.wrapping_shl(((((v292 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v293 >= 64u64)) as i32)) != (0i64 as i32))) {
									v366 = 18446744073709551615u64;
									break 'b27;
								} else {
									v366 = v297;
									break 'b27;
								}
							}
							'b35: {
								v370 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								v371 = (v370 as u64);
								v372 = a1.wrapping_add(56u32);
								v375 = (((a0.wrapping_add(((v372 as u64))) as u64)) as *const u32).read_unaligned();
								v377 = (((v375 as i32)) as u32);
								v378 = (v372 & v67);
								v380 = v378.wrapping_add(v377.wrapping_mul(8u32));
								v385 = v371.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
								v386 = v32.wrapping_shr(7u64 as u32);
								v387 = v386.wrapping_mul(v40);
								v389 = (v387.wrapping_shr(6u64 as u32) as u32);
								v391 = (((v387 as u32)) & 63u32);
								v393 = v380.wrapping_add(v389.wrapping_shl(3u32 as u32));
								v396 = (((a0.wrapping_add(((v393 as u64))) as u64)) as *const u64).read_unaligned();
								v400 = (((a0.wrapping_add(((v393.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v403 = v396.wrapping_shr(((((v391 & 63u32)) as u64)) as u32);
								v404 = v400.wrapping_shl(1u64 as u32);
								v410 = (((v403 | v404.wrapping_shl(((((63u32.wrapping_sub(v391) & 63u32)) as u64)) as u32))) & v55);
								v412 = v385.wrapping_add(v386.wrapping_mul(v293));
								v414 = (v412.wrapping_shr(6u64 as u32) as u32);
								v416 = (((v412 as u32)) & 63u32);
								v418 = v380.wrapping_add(v414.wrapping_shl(3u32 as u32));
								v421 = (((a0.wrapping_add(((v418 as u64))) as u64)) as *const u64).read_unaligned();
								v425 = (((a0.wrapping_add(((v418.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v428 = v421.wrapping_shr(((((v416 & 63u32)) as u64)) as u32);
								v429 = v425.wrapping_shl(1u64 as u32);
								v435 = (((v428 | v429.wrapping_shl(((((63u32.wrapping_sub(v416) & 63u32)) as u64)) as u32))) & v366);
								v436 = (v435 & 127u64);
								v437 = v435.wrapping_shr(7u64 as u32);
								v440 = v437.wrapping_add((((v32 & 127u64)).wrapping_mul(v436)));
								v445 = 1u64.wrapping_shl(((((((v436 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
								if ((((((v436 >= 64u64)) as i32)) != (0i64 as i32))) {
									v452 = 18446744073709551615u64;
									break 'b35;
								} else {
									v452 = v445;
									break 'b35;
								}
							}
							v454 = (v440.wrapping_shr(6u64 as u32) as u32);
							v456 = (((v440 as u32)) & 63u32);
							v458 = v70.wrapping_add(v454.wrapping_shl(3u32 as u32));
							v461 = (((a0.wrapping_add(((v458 as u64))) as u64)) as *const u64).read_unaligned();
							v465 = (((a0.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v468 = v461.wrapping_shr(((((v456 & 63u32)) as u64)) as u32);
							v469 = v465.wrapping_shl(1u64 as u32);
							v475 = (((v468 | v469.wrapping_shl(((((63u32.wrapping_sub(v456) & 63u32)) as u64)) as u32))) & v452);
							v477 = v44.wrapping_add(v410).wrapping_add(v475);
							v75 = v477;
							break 'b6;
						}
					}
				}
			}
		}
	}
	return v75;
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3099fea16e80bad4(cx: Cx) {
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
	i02ed37756c330c34(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i30acae7284972ffd(cx: Cx) {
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
	i3771d04984892d50(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31063fbd8756310d(cx: Cx) {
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
	i98c0d231bc2f7274(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3122488b2179f5ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = i6bc3f9aa411e0cec(cx, fp.wrapping_add(2048), v51, a0, v37, splat(a4 as u32));
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v63 = i8096fd2ab1584026(cx, fp.wrapping_add(2048), v51, a1, v62);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3, a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `text_utf8`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i312b9ade619d582a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31c9a46c69e35649(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<4>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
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
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v150: u32;
	let mut v154: u32;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v163: u32;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v192: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v187: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v196: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: u64;
	let mut v210: bool;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v291: R<2>;
	let mut v292: u32;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u32;
	let mut v250: u32;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v293: bool;
	let mut v258: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v272: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v328: u32;
	let mut v285: u32;
	let mut v288: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(42496);
	ifda0216f638d56dc(cx, fp.wrapping_add(25600), v13, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v13) & 7] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25600), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25600), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					v125 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v126 = if4efe24dd03617c6(cx, fp.wrapping_add(25600), v120, v63, v125);
					v127 = i87b0855cf99d6315(cx, fp.wrapping_add(25600), v120, v63, v81);
					(v130, v131, v132, v133, v134, v135) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v136 = any(&v130);
							if v136 {
								v144 = splat(if ((v131 < v127)) { u32::MAX } else { 0 });
								v145 = and_r(v130, v144);
								v146 = any(&v145);
								if v146 {
									'b21: {
										v150 = 2784u32.wrapping_add(16u32.wrapping_mul(v131));
										v154 = (((v126.wrapping_add(((v150.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v158 = (((v126.wrapping_add(((v150.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v160 = bsl_r(v145, add_r(v132, splat(v154 as u32)), v132);
										v163 = (((v126.wrapping_add(((v150 as u64))) as u64)) as *const u32).read_unaligned();
										v166 = bsl_r(v145, add_r(v133, splat(v154.wrapping_mul(v163) as u32)), v133);
										v167 = (v154 > 0u32);
										if v167 {
											v172 = bsl_r(v145, cgt_r(splat(((v158 & 65535u32)) as u32), v134), splat(if v167 { u32::MAX } else { 0 }));
											v175 = v172;
											break 'b21;
										} else {
											v175 = splat(if v167 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v176 = v175;
									v177 = and_r(v145, v176);
									v179 = bsl_r(v177, splat(((v158 & 65535u32)) as u32), v134);
									v183 = bsl_r(v145, add_r(v135, splat(v154.wrapping_mul(v158.wrapping_shr(16u32 as u32)) as u32)), v135);
									v184 = bic_r(v145, v119);
									v185 = any(&v184);
									if v185 {
										v187 = v131.wrapping_add(1u32);
										(v130, v131, v132, v133, v134, v135) = (v184, v187, v160, v166, v179, v183);
										continue 'l12;
									} else {
										(v138, v139, v140, v141) = (v183, v160, v166, v179);
										break 'b17;
									}
								} else {
									(v138, v139, v140, v141) = (v135, v132, v133, v134);
									break 'b17;
								}
							} else {
								(v138, v139, v140, v141) = (v135, v132, v133, v134);
								break 'b17;
							}
						}
						(v190, v191) = (v120, splat(16u32 as u32));
						'l20: loop {
							'b28: {
								v192 = any(&v190);
								if v192 {
									v216 = clt_r(v191, mul_r(splat(2u32 as u32), add_r(v138, v139)));
									v217 = and_r(v190, v216);
									v218 = any(&v217);
									if v218 {
										v222 = bsl_r(v217, mul_r(v191, splat(2u32 as u32)), v191);
										v223 = bic_r(v217, v119);
										(v190, v191) = (v223, v222);
										continue 'l20;
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
							v196 = 2784u32.wrapping_add(16u32.wrapping_mul(v127)).wrapping_add(7u32);
							v197 = (!7u32);
							v198 = (v196 & v197);
							v200 = add_r(splat(v198 as u32), mul_r(splat(8u32 as u32), v191));
							v201 = mul_r(splat(4u32 as u32), v139);
							v202 = add_r(v200, v201);
							v205 = and_r(add_r(add_r(v202, v201), splat(7u32 as u32)), splat(v197 as u32));
							v207 = add_r(v205, mul_r(splat(4u32 as u32), v140));
							v209 = (l64(cat_w(v207, R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
							v210 = i65f176a58fd6c97a(cx, fp.wrapping_add(25600), v120, v89, 11u32, v209);
							if ((!v210)) {
								return ;
							} else {
								if v121 {
									(v230, v231, v232, v233) = (v120, 0u32, splat(0u32 as u32), v205);
									'l33: loop {
										'b38: {
											v234 = any(&v230);
											if v234 {
												v237 = splat(if ((v231 < v127)) { u32::MAX } else { 0 });
												v238 = and_r(v230, v237);
												v239 = any(&v238);
												if v239 {
													v243 = 2784u32.wrapping_add(16u32.wrapping_mul(v231));
													v245 = v126.wrapping_add(((v243 as u64)));
													v246 = (((v245 as u64)) as *const u32).read_unaligned();
													v250 = (((v126.wrapping_add(((v243.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													(((v245 as u64)) as *mut u32).write_unaligned((words2(v232)[last(&v238)] as u32));
													(v254, v255, v256, v257) = (v238, 0u32, v232, v233);
													'l39: loop {
														'b49: {
															v258 = any(&v254);
															if v258 {
																v266 = splat(if ((v255 < v250)) { u32::MAX } else { 0 });
																v267 = and_r(v254, v266);
																v268 = any(&v267);
																if v268 {
																	v272 = add_r(v200, mul_r(splat(4u32 as u32), v256));
																	{ let i = words2(v272); stj_u32(v267, v257, |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v277 = bsl_r(v267, add_r(v256, splat(1u32 as u32)), v256);
																	v280 = bsl_r(v267, add_r(v257, splat(4u32.wrapping_mul(v246) as u32)), v257);
																	v281 = bic_r(v267, v119);
																	v282 = any(&v281);
																	if v282 {
																		v285 = v255.wrapping_add(1u32);
																		(v254, v255, v256, v257) = (v281, v285, v277, v280);
																		continue 'l39;
																	} else {
																		(v260, v261) = (v277, v280);
																		break 'b49;
																	}
																} else {
																	(v260, v261) = (v256, v257);
																	break 'b49;
																}
															} else {
																(v260, v261) = (v256, v257);
																break 'b49;
															}
														}
														v262 = bic_r(v238, v119);
														v263 = any(&v262);
														if v263 {
															v288 = v231.wrapping_add(1u32);
															(v230, v231, v232, v233) = (v262, v288, v260, v261);
															continue 'l33;
														} else {
															(v291, v292) = (v120, 0u32);
															break 'b38;
														}
													}
												} else {
													(v291, v292) = (v120, 0u32);
													break 'b38;
												}
											} else {
												(v291, v292) = (v120, 0u32);
												break 'b38;
											}
										}
										'l38: loop {
											'b46: {
												v293 = any(&v291);
												if v293 {
													v314 = clt_r(splat(v292 as u32), mul_r(splat(2u32 as u32), v191));
													v315 = and_r(v291, v314);
													v316 = any(&v315);
													if v316 {
														(((v126.wrapping_add(((v198.wrapping_add(4u32.wrapping_mul(v292)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
														v324 = bic_r(v315, v119);
														v325 = any(&v324);
														if v325 {
															v328 = v292.wrapping_add(1u32);
															(v291, v292) = (v324, v328);
															continue 'l38;
														} else {
															break 'b46;
														}
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											}
											(((v126.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v127);
											(((v126.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words2(v139)[last(&v120)] as u32));
											(((v126.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words2(v141)[last(&v120)] as u32));
											(((v126.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words2(v191)[last(&v120)] as u32));
											(((v126.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v198);
											(((v126.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words2(v200)[last(&v120)] as u32));
											(((v126.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v202)[last(&v120)] as u32));
											(((v126.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v207)[last(&v120)] as u32));
											return ;
										}
									}
								} else {
									return ;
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

/// `wv_own_set_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31ce579125007323(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(488u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v54 = i6bc3f9aa411e0cec(cx, fp.wrapping_add(10752), v3, v40, v38, v53);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 2]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
					v91 = i8096fd2ab1584026(cx, fp.wrapping_add(10752), v81, v85, v90);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = ib9efb548a77ec18c(cx, fp.wrapping_add(10752), v94, v98, add64(a0, splat64(200u64 as u64)), v91);
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = iad0407cd213d8566(cx, fp.wrapping_add(0), v3, v21, a1);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31dee4a7cbad7f0d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = icc069cf089abea8c(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = i63daedeb70e1daea(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = i3dc966733ac5d69b(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

