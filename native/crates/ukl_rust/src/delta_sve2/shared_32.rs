//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `house_header_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i640699de38c89a69(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `po_admitted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64192e1ab25fa140(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v17: i32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	'b5: {
		v5 = k;
		v17 = 0i32;
		v18 = ifcffe10db694214a(cx, fp.wrapping_add(38400), v5, a0, a1, a2, a3);
		v19 = v18;
		v20 = and_r(v5, v19);
		v21 = bic_r(v5, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = add64(a0, splat64(208u64 as u64));
				v25 = lda_u32(v24, v21);
				v26 = ceq_r(v25, splat(4294967295u32 as u32));
				v27 = v26;
				v28 = bic_r(v21, v27);
				v29 = any(&v28);
				if v29 {
					v34 = ia7b3561e9545638d(cx, fp.wrapping_add(38400), v28, a0, a1, a2);
					v36 = bsl_r(v28, ceq_r(v34, R([vdupq_n_u32(0); 2])), v26);
					v39 = v36;
					break 'b6;
				} else {
					v39 = v26;
					break 'b6;
				}
			}
			v40 = v39;
			v41 = and_r(v21, v40);
			v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v43 = orr_r(v20, v41);
			v44 = bic_r(v21, v43);
			v45 = any(&v44);
			if v45 {
				'b11: {
					v47 = ifaaeeccb9b853e96(cx, fp.wrapping_add(38400), v44, a0, a1, a2);
					v48 = lda_u64(a1, v44);
					v50 = lda_u32_o(add64(v48, splat64(408u64 as u64)), v44);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
					v52 = lda_u64(a1, v44);
					v54 = lda_u32_o(add64(v52, splat64(412u64 as u64)), v44);
					v55 = cat_w(v54, R([vdupq_n_u32(0); 2]));
					v56 = fla((fp as u64).wrapping_add(12288), 376);
					v57 = lda_u32(v24, v44);
					v59 = lda_u64(add64(a1, splat64(24u64 as u64)), v44);
					v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v44);
					v62 = fla((fp as u64).wrapping_add(45312), 376);
					v63 = fla((fp as u64).wrapping_add(57344), 376);
					v64 = (l64(a0)[first(&v44) & 7] as u64);
					v66 = eq64(a0, splat64(v64 as u64));
					v67 = bic_r(v44, v66);
					v68 = any(&v67);
					if v68 {
						ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(81920), v44, a0, v57);
						v72 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					} else {
						i7888dccf5d0f6cd9(cx, fp.wrapping_add(81920), v44, v64, v57);
						v76 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					}
				}
				cpyb((fp as u64).wrapping_add(45312), (fp as u64).wrapping_add(57344), &v44, 376);
				v80 = fla((fp as u64).wrapping_add(45616), 376);
				stj_u32(v44, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(45616)).wrapping_add(j as u64 * 376)) as *mut u8);
				v82 = fla((fp as u64).wrapping_add(45592), 376);
				stj_u64(v44, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(45592)).wrapping_add(j as u64 * 376)) as *mut u8);
				v84 = fla((fp as u64).wrapping_add(45576), 376);
				stj_u64(v44, v59, |j| (((fp as u64).wrapping_add(45576)).wrapping_add(j as u64 * 376)) as *mut u8);
				v86 = fla((fp as u64).wrapping_add(45584), 376);
				stj_u64(v44, v61, |j| (((fp as u64).wrapping_add(45584)).wrapping_add(j as u64 * 376)) as *mut u8);
				v88 = fla((fp as u64).wrapping_add(69632), 376);
				cpyb((fp as u64).wrapping_add(69632), (fp as u64).wrapping_add(45312), &v44, 376);
				v90 = fla((fp as u64).wrapping_add(24320), 376);
				cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(69632), &v44, 376);
				cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24320), &v44, 376);
				v93 = ifff6daba2cbe9df9(cx, fp.wrapping_add(38400), v44, v56);
				(v95, v96, v97, v98) = (v44, v93, v43, v42);
				'l12: loop {
					'b17: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								'b22: {
									v112 = lda_u32(v24, v108);
									v113 = i577f513c44605e6f(cx, fp.wrapping_add(38400), v108, a0, v112, v96, splat(2u32 as u32));
									v115 = ne64(v113, v47);
									v116 = and_r(v108, v115);
									v117 = bic_r(v108, v116);
									v118 = bic_r(v117, v97);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v122 = lda_u32(v24, v118);
											v123 = i577f513c44605e6f(cx, fp.wrapping_add(38400), v118, a0, v122, v96, splat(3u32 as u32));
											v124 = lda_u32(v24, v118);
											v125 = i577f513c44605e6f(cx, fp.wrapping_add(38400), v118, a0, v124, v96, splat(4u32 as u32));
											v126 = eq64(v123, v51);
											v127 = eq64(v123, v55);
											v128 = v127;
											v129 = and_r(v118, v128);
											v130 = bic_r(v118, v128);
											v131 = any(&v129);
											if v131 {
												v139 = i0f5b2cd568039d91(cx, fp.wrapping_add(38400), v129, a0, a1, v125, a3);
												v140 = and_r(v139, splat(1));
												v143 = v140;
												break 'b23;
											} else {
												v143 = splat(v17 as u32);
												break 'b23;
											}
										}
										'b28: {
											v144 = any(&v130);
											if v144 {
												v146 = i92fd6692f56ddd95(cx, fp.wrapping_add(38400), v130, a0, a1, a2, a3, true, v126, v125);
												v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
												v151 = v148;
												break 'b28;
											} else {
												v151 = v143;
												break 'b28;
											}
										}
										v152 = cne_r(v151, R([vdupq_n_u32(0); 2]));
										v153 = i92fd6692f56ddd95(cx, fp.wrapping_add(38400), v118, a0, a1, a2, a3, false, v126, v125);
										v155 = orr_r(v153, and_r(v127, v152));
										v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 2])), v155);
										v159 = and_r(v118, v158);
										v160 = bsl_r(v159, splat(if false { u32::MAX } else { 0 }), v98);
										v161 = orr_r(v97, v159);
										(v134, v135) = (v161, v160);
										break 'b22;
									} else {
										(v134, v135) = (v97, v98);
										break 'b22;
									}
								}
								v136 = bic_r(v108, v134);
								v137 = any(&v136);
								if v137 {
									v163 = ifff6daba2cbe9df9(cx, fp.wrapping_add(38400), v136, v56);
									(v95, v96, v97, v98) = (v136, v163, v134, v135);
									continue 'l12;
								} else {
									(v101, v102) = (v134, v135);
									break 'b17;
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b17;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b17;
						}
					}
					v103 = bic_r(v44, v101);
					v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v102);
					v32 = v104;
					break 'b5;
				}
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `src_item`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64309cc78d7aea7b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<4>) {
	let mut v2: R<2>;
	let mut v140: R<4>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	'b3: {
		v2 = k;
		v140 = fla((fp as u64).wrapping_add(0), 4);
		v141 = (fp as u64).wrapping_add(0);
		v142 = a2.wrapping_sub(v141);
		v143 = add64(v140, splat64(v142 as u64));
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v17 = fla((fp as u64).wrapping_add(7680), 80);
		v19 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v20 = fla((fp as u64).wrapping_add(10240), 80);
		v21 = (l64(a0)[first(&v2) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i076be9ed149cb9ff(cx, fp.wrapping_add(18944), v2, a0, v19);
			v28 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		} else {
			ib456cca0e4dcbdbf(cx, fp.wrapping_add(18944), v2, v21, v19);
			v32 = fla((fp as u64).wrapping_add(27648), 80);
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(27648), &v2, 80);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v2, 80);
	v37 = ld_u64(((fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 80);
	v39 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
	v41 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(48u64)) as *const u8, iota(0), 80);
	v43 = ld_u32(((fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
	(v45, v46, v47, v48, v49, v50, v51, v52) = (v2, v41, v39, a1, 0u32, v37, v8, v43);
	'l4: loop {
		'b9: {
			v53 = sub_r(v46, v47);
			v54 = i84abe53036b4510b(cx, fp.wrapping_add(18944), v45, v17);
			v55 = add_r(v53, v54);
			v56 = clt_r(v48, v55);
			v57 = v56;
			v58 = bic_r(v45, v57);
			v59 = v49.wrapping_add(1u32);
			v61 = lda_u32(add64(a0, splat64(204u64 as u64)), v58);
			v64 = orr_r(v56, ceq_r(splat(v59 as u32), v61));
			v65 = and_r(v45, v64);
			v66 = any(&v65);
			if v66 {
				'b10: {
					sta_u8(a3, v65, and_r(cge_r(v48, v53), splat(1)));
					v70 = cne_r(lda_u8(a3, v65), R([vdupq_n_u32(0); 2]));
					v71 = v70;
					v72 = and_r(v65, v71);
					v73 = bic_r(v65, v71);
					v74 = any(&v72);
					if v74 {
						v82 = lda_u32(add64(v50, splat64(8u64 as u64)), v72);
						v85 = ifba5b53509c3280e(cx, fp.wrapping_add(20480), v72, v50, 0u32, sub_r(add_r(v82, v48), v53), splat(1u32 as u32), 0u64);
						v87 = lo::<2, 4>(v85);
						v90 = v87;
						break 'b10;
					} else {
						v90 = splat(v16 as u32);
						break 'b10;
					}
				}
				{ let v = bsl_r(v73, add_r(v47, v48), v90); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v65, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v142 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v94 = fla((fp as u64).wrapping_add(16384), 80);
				cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(7680), &v65, 80);
				v96 = orr_r(v51, v65);
				v77 = v96;
				break 'b9;
			} else {
				v77 = v51;
				break 'b9;
			}
		}
		'b15: {
			v78 = bic_r(v45, v77);
			v79 = any(&v78);
			if v79 {
				'b16: {
					v99 = bsl_r(v78, sub_r(v48, v55), v48);
					v100 = fla((fp as u64).wrapping_add(13568), 80);
					v101 = (l64(a0)[first(&v78) & 7] as u64);
					v103 = eq64(a0, splat64(v101 as u64));
					v104 = bic_r(v78, v103);
					v105 = any(&v104);
					if v105 {
						i076be9ed149cb9ff(cx, fp.wrapping_add(18944), v78, a0, v52);
						v115 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					} else {
						ib456cca0e4dcbdbf(cx, fp.wrapping_add(18944), v78, v101, v52);
						v119 = fla((fp as u64).wrapping_add(27648), 80);
						cpyb((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(27648), &v78, 80);
						break 'b16;
					}
				}
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(13568), &v78, 80);
				v124 = ld_u64(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 80);
				v126 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v128 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v130 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v131 = bsl_w(v78, v124, v50);
				v132 = bsl_r(v78, v126, v47);
				v133 = bsl_r(v78, v128, v46);
				v134 = bsl_r(v78, v130, v52);
				(v108, v109, v110, v111, v112) = (v133, v132, v99, v131, v134);
				break 'b15;
			} else {
				(v108, v109, v110, v111, v112) = (v46, v47, v48, v50, v52);
				break 'b15;
			}
		}
		if v79 {
			if v79 {
				(v45, v46, v47, v48, v49, v50, v51, v52) = (v78, v108, v109, v110, v59, v111, v77, v112);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64618baa36f00cb9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = i08a94cfcba561213(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i649f75c5163d99cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		ie53d3025947d15ff(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i056812388f808bfe(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44).wrapping_mul(v46);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `wv_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i64dc2a3326df3776(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: i64;
	let mut v37: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(((a5 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((a0.wrapping_add(((a5.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = if40b32d5ee926f2a(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a5.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((a0.wrapping_add(((a5.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `delta_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6506bd37c82c5674(cx: &Cx, fp: *mut u8, k: R<2>, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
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

/// `po_free`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i656a2e2dce729972(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v17: R<2>;
	let mut v26: R<4>;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v10 = i83c73b4413236a68(cx, fp.wrapping_add(12800), v1, a0, a1, a2);
	(v12, v13, v14) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v21 = clt_r(splat(v13 as u32), v10);
				v22 = and_r(v12, v21);
				v23 = any(&v22);
				if v23 {
					v26 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v22, splat64((0i64 as i64) as u64), o)); }
					v28 = a1.wrapping_add(72u64);
					v29 = iaeb3cc5c5793133b(cx, fp.wrapping_add(25088), v22, a0, v9, v28, a2);
					v30 = i6e70056b5e466aa7(cx, fp.wrapping_add(25088), v22, splat64(a0 as u64), splat64(v9 as u64), splat64(v28 as u64), v29, splat(v13 as u32), v26);
					v32 = ceq_r(v30, splat(6u32 as u32));
					v33 = and_r(v22, v32);
					v34 = bsl_r(v33, splat(1u32 as u32), v14);
					if v23 {
						v37 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v22, v37, v34);
						continue 'l1;
					} else {
						v17 = v34;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return cne_r(v17, splat(0u32 as u32));
	}
}

/// `rr_string`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i657e064abe394524(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v74: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	'b3: {
		v2 = k;
		v15 = fla((fp as u64).wrapping_add(4096), 4);
		zrow((fp as u64).wrapping_add(4096), &v2, 24);
		v17 = lda_u64(a0, v2);
		{ let v: R<4> = v17; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4096)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
		v19 = fla((fp as u64).wrapping_add(4352), 4);
		v20 = add64(a0, splat64(8u64 as u64));
		v21 = lda_u64(v20, v2);
		v22 = add64(a0, splat64(40u64 as u64));
		v23 = lda_u64(v20, v2);
		v24 = i106d41b403b7ff9e(cx, fp.wrapping_add(6144), v2, v21, v22, v23, a1);
		{ let v = v24; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(4480), 4);
		v27 = lda_u64(v20, v2);
		v28 = lda_u64(v20, v2);
		v29 = i6eec3df48527a644(cx, fp.wrapping_add(6144), v2, v27, v22, v28, a1);
		{ let v = v29; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v2, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(4480)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v31 = fla((fp as u64).wrapping_add(4608), 4);
		{ let v = and_r(splat(if false { u32::MAX } else { 0 }), splat(1)); stj_u8(v2, v, |j| (((fp as u64).wrapping_add(4608)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v33 = fla((fp as u64).wrapping_add(5120), 4);
		cpyw((fp as u64).wrapping_add(5120), (fp as u64).wrapping_add(4096), &v2, 24);
		v35 = fla((fp as u64).wrapping_add(1536), 4);
		cpyw((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5120), &v2, 24);
		v38 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v43 = i37095b1c0b0ad295(cx, fp.wrapping_add(4608), v2, a0, a1);
		v45 = cne_r(and_r(v43, splat(65535u32 as u32)), splat(46u32 as u32));
		v48 = orr_r(v45, clt_r(sub_r(v42, v40), splat(2u32 as u32)));
		v49 = v48;
		v50 = bic_r(v2, v49);
		v53 = lda_u8_o(add64(v38, cat_w(v40, R([vdupq_n_u32(0); 2]))), v50);
		v56 = orr_r(v48, cne_r(v53, splat((34i64 as i32) as u32)));
		v57 = v56;
		v58 = bic_r(v2, v57);
		v59 = sub_r(v42, splat(1u32 as u32));
		v62 = lda_u8_o(add64(v38, cat_w(v59, R([vdupq_n_u32(0); 2]))), v58);
		v66 = orr_r(v56, cne_r(v62, splat((34i64 as i32) as u32)));
		v67 = and_r(v2, v66);
		v68 = bic_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(2304), 24);
			zrob((fp as u64).wrapping_add(2304), &v68, 24);
			stj_u64(v68, v38, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 24)) as *mut u8);
			v74 = fla((fp as u64).wrapping_add(2312), 24);
			stj_u32(v68, add_r(v40, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(2312)).wrapping_add(j as u64 * 24)) as *mut u8);
			v77 = fla((fp as u64).wrapping_add(2316), 24);
			stj_u32(v68, v59, |j| (((fp as u64).wrapping_add(2316)).wrapping_add(j as u64 * 24)) as *mut u8);
			v79 = fla((fp as u64).wrapping_add(2320), 24);
			stj_u8(v68, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(2320)).wrapping_add(j as u64 * 24)) as *mut u8);
			cpy(l64(a2), at((fp as u64).wrapping_add(2304), iota(0), 24), &v68, 24);
			v82 = i1fd6bbf6125b98b6(cx, fp.wrapping_add(3584), v68, v71);
			v83 = bsl_r(v68, v82, splat(if false { u32::MAX } else { 0 }));
			v86 = v83;
			break 'b3;
		} else {
			v86 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v86;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i658e2de90dbe8ff8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: u64;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((fp as u64).wrapping_add(6400), 376);
		v7 = fla((fp as u64).wrapping_add(37632), 376);
		v8 = fla((fp as u64).wrapping_add(49664), 376);
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(74240), v0, a0, splat(a1 as u32));
			v16 = fla((fp as u64).wrapping_add(92160), 376);
			cpyb((fp as u64).wrapping_add(49664), (fp as u64).wrapping_add(92160), &v0, 376);
			break 'b3;
		} else {
			i175e58e74df58048(cx, fp.wrapping_add(74240), v0, v9, a1);
			v20 = (fp as u64).wrapping_add(92160);
			cpy(at((fp as u64).wrapping_add(49664), iota(0), 376), [(v20 as u64); 8], &v0, 376);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v0, 376);
	v24 = fla((fp as u64).wrapping_add(37936), 376);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 376)) as *mut u8);
	v26 = fla((fp as u64).wrapping_add(37912), 376);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 376)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(37896), 376);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 376)) as *mut u8);
	v31 = fla((fp as u64).wrapping_add(61952), 376);
	cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(37632), &v0, 376);
	v33 = fla((fp as u64).wrapping_add(18432), 376);
	cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(61952), &v0, 376);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 376);
	v36 = ifff6daba2cbe9df9(cx, fp.wrapping_add(31232), v0, v6);
	return v36;
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65962568cb47a73e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v97, v48, v101);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ix_place_pass`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i659b83263ff76952(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<4>;
	let mut v36: R<2>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, a4, a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, a4);
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = id1ddc2de5e52d61e(cx, fp.wrapping_add(12288), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `po_line_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65b09874e1735000(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) {
	let mut v1: R<2>;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v95: R<4>;
	'b3: {
		v1 = k;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(8192), 128);
		stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(8192)).wrapping_add(j as u64 * 128)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(8200), 128);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(8200)).wrapping_add(j as u64 * 128)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(8208), 128);
		stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(8208)).wrapping_add(j as u64 * 128)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(8216), 128);
		v28 = lda_u32_o(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v28), |j| (((fp as u64).wrapping_add(8216)).wrapping_add(j as u64 * 128)) as *mut u8);
		v32 = fla((fp as u64).wrapping_add(8224), 128);
		v36 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		stj_u64(v1, sx64(v36), |j| (((fp as u64).wrapping_add(8224)).wrapping_add(j as u64 * 128)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(8240), 128);
		v44 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v46 = ceq_r(v44, splat(2u32 as u32));
		v47 = bic_r(v1, v46);
		stj_u32(v1, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8240)).wrapping_add(j as u64 * 128)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(8248), 128);
		stj_u32(v1, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4)), |j| (((fp as u64).wrapping_add(8248)).wrapping_add(j as u64 * 128)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(8252), 128);
		stj_u32(v1, a5, |j| (((fp as u64).wrapping_add(8252)).wrapping_add(j as u64 * 128)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(8256), 128);
		v60 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v64 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v65 = add64(v19, splat64(72u64 as u64));
		v66 = i9b9b57687197b0a4(cx, fp.wrapping_add(16384), v1, a0, a1, v60, v64, v65);
		v67 = v66;
		v68 = bic_r(v1, v67);
		stj_u32(v1, bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(8256)).wrapping_add(j as u64 * 128)) as *mut u8);
		v71 = fla((fp as u64).wrapping_add(8244), 128);
		v72 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v74 = cne_r(v72, splat(0u32 as u32));
		v75 = and_r(v1, v74);
		v76 = bic_r(v1, v74);
		v77 = fla((fp as u64).wrapping_add(8312), 128);
		v78 = ld_u32(((fp as u64).wrapping_add(8312)) as *const u8, iota(0), 128);
		stj_u32(v1, bsl_r(v76, splat(0u32 as u32), v78), |j| (((fp as u64).wrapping_add(8244)).wrapping_add(j as u64 * 128)) as *mut u8);
		v81 = fla((fp as u64).wrapping_add(8232), 128);
		v82 = ld_u32(((fp as u64).wrapping_add(8256)) as *const u8, iota(0), 128);
		v84 = cne_r(v82, splat(0u32 as u32));
		v85 = and_r(v1, v84);
		v86 = bic_r(v1, v84);
		v87 = any(&v85);
		if v87 {
			v89 = i6e95f933f7ccc980(cx, fp.wrapping_add(16384), v85, a1, v65);
			v92 = v89;
			break 'b3;
		} else {
			v92 = splat64(v18 as u64);
			break 'b3;
		}
	}
	stj_u64(v1, bsl_w(v86, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(8232)).wrapping_add(j as u64 * 128)) as *mut u8);
	v95 = fla((fp as u64).wrapping_add(12288), 128);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(8192), &v1, 128);
	return ;
}

/// `po_arity`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65bc7e03c3528502(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	v0 = k;
	v5 = (((a1 as u64)) as *const u64).read_unaligned();
	v6 = a1.wrapping_add(72u64);
	v7 = i2fac7c79cfd68aa1(cx, fp.wrapping_add(11776), v0, a0, v5, v6, a2);
	v8 = id1b79f185dfcb2f9(cx, fp.wrapping_add(11776), v0, splat64(a0 as u64), v5, v6, v7);
	return v8;
}

/// `merge_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65c79be98b8b7a04(cx: Cx) {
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
	i8b3add12250a4636(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65cbde6666fa0aa2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = ic4616e04d960080a(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = iba2b1c8c39c051e5(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `wv_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65cee6ed981b08a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i3cd59e71b085cfa5(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i15e3c223888abed2(cx, fp.wrapping_add(2048), v18, a0, v29, a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `anti_rows_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65e98a01904d9994(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = ia215259217eebe44(cx, fp.wrapping_add(20480), v6, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v6, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(8u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, v113);
					v116 = (((v70.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v118 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, ((v116 as u32)));
					ib780295b9106046b(cx, fp.wrapping_add(20480), v102, v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v102, v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v102, v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v102, v121, v125);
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

/// `order_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i65fa3439c55b0e15(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(30208), v5);
	v53 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ia215259217eebe44(cx, fp.wrapping_add(30208), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i6506bd37c82c5674(cx, fp.wrapping_add(30208), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(24576), 144);
				i4213406228cc1037(cx, fp.wrapping_add(30208), v99, v50, v64, v67);
				v104 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 2])))[last(&v99)] as u64));
				v117 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				ic98336ae960e8ddb(cx, fp.wrapping_add(30208), v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_view_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6608ffbe68efb8e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v70: R<2>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v76: R<2>;
	let mut v83: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30) = (v1, 0u32, splat(v11 as u32), v5);
			'l3: loop {
				'b7: {
					v34 = add64(a0, splat64(((320u32.wrapping_add(4u32.wrapping_mul(v28)) as u64)) as u64));
					v35 = lda_u32(v34, v27);
					v37 = ne64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v38 = v37;
					v39 = and_r(v27, v38);
					v40 = any(&v39);
					if v40 {
						v45 = lda_u32(v34, v39);
						v48 = bsl_r(v39, eq64(cat_w(v45, R([vdupq_n_u32(0); 2])), a1), v37);
						v51 = v48;
						break 'b7;
					} else {
						v51 = v37;
						break 'b7;
					}
				}
				'b12: {
					v52 = v51;
					v53 = and_r(v27, v52);
					v54 = any(&v53);
					if v54 {
						'b13: {
							if ((v28 == 0u32)) {
								v70 = splat(5u32 as u32);
								break 'b13;
							} else {
								'b18: {
									v68 = (v28 == 2u32);
									if v68 {
										v78 = splat(if v68 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v76 = bsl_r(v53, splat(if ((v28 == 3u32)) { u32::MAX } else { 0 }), splat(if v68 { u32::MAX } else { 0 }));
										v78 = v76;
										break 'b18;
									}
								}
								v79 = v78;
								v80 = bic_r(v53, v79);
								v81 = bsl_r(v80, splat(3u32 as u32), splat(4u32 as u32));
								v70 = v81;
								break 'b13;
							}
						}
						v72 = bsl_r(v53, ceq_r(v70, a2), v51);
						v59 = v72;
						break 'b12;
					} else {
						v59 = v51;
						break 'b12;
					}
				}
				'b21: {
					v60 = v59;
					v61 = and_r(v27, v60);
					v62 = bsl_r(v61, splat(v28 as u32), v29);
					v63 = orr_r(v30, v61);
					v64 = bic_r(v27, v63);
					v65 = any(&v64);
					if v65 {
						v83 = v28.wrapping_add(1u32);
						if v65 {
							if ((v83 < 7u32)) {
								(v27, v28, v29, v30) = (v64, v83, v62, v63);
								continue 'l3;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v42 = bic_r(v1, v63);
				v43 = bsl_r(v42, splat(4294967295u32 as u32), v62);
				v25 = v43;
				break 'b4;
			}
		} else {
			v23 = i5b99a8197d686f2a(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `wv_adder`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6623218f6dc72fad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 <= v22)) {
			(v25, v26, v27) = (0u32, v5, v11);
			'l3: loop {
				'b7: {
					v28 = if309c8e2ef9f6961(cx, fp.wrapping_add(2048), v1, a0, a1, v25);
					v32 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v32 == a2)) {
						v42 = orr_r(v26, v1);
						(v45, v46) = (v42, v28);
						break 'b7;
					} else {
						(v45, v46) = (v26, v27);
						break 'b7;
					}
				}
				v47 = bic_r(v1, v45);
				v48 = any(&v47);
				if v48 {
					v50 = v25.wrapping_add(1u32);
					if v48 {
						if ((v50 <= v22)) {
							(v25, v26, v27) = (v50, v45, v46);
							continue 'l3;
						} else {
							(v35, v36) = (v45, v46);
							break 'b4;
						}
					} else {
						(v35, v36) = (v45, v46);
						break 'b4;
					}
				} else {
					(v35, v36) = (v45, v46);
					break 'b4;
				}
			}
		} else {
			(v35, v36) = (v5, v11);
			break 'b4;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `own_alive`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i664d355a02783782(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: i32;
	let mut v21: bool;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = true;
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = if601153184e010e9(cx, fp.wrapping_add(3584), v1, v11, v15);
			if v16 {
				v20 = i88fded382311fa92(cx, fp.wrapping_add(3584), v1, v11, v15);
				v21 = (v20 > (0i64 as i32));
				v18 = v21;
				break 'b3;
			} else {
				v18 = v16;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `square_map_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i666d6102c560b0ff(cx: Cx) {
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
	ib85f74a55f268ee9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6685cecec9eb18c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v1 = k;
	v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v12 as u32), a2), splat(0u32 as u32))));
	v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
	v20 = ia3072332fb79b6bf(cx, fp.wrapping_add(1536), v1, a0, v19, splat(a3 as u32));
	v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
	v24 = ceq_r(v23, splat(6u32 as u32));
	return orr_r(v24, ceq_r(v23, splat(8u32 as u32)));
}

/// `consolidate_enckeys_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i66dc56df5794b650(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ia215259217eebe44(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				ie0f31f32b53b999f(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i21153c6e1143428c(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 104);
				i77b13e3da9cd32c4(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v97, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				ideef718924289abd(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				iec253da5b957eb5f(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `delta_key_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67520c59e280edd0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `probe_outside`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6772d6296f8edbfb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v9 = add64(a0, splat64(352u64 as u64));
		v10 = lda_u32(v9, v1);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u32(v9, v14);
			v18 = i74bd6b5b7d04d110(cx, fp.wrapping_add(4096), v14, a1, a2, v17);
			v20 = lda_u64(add64(a0, splat64(360u64 as u64)), v14);
			v21 = lt64s(v18, v20);
			v22 = v21;
			v23 = bic_r(v14, v22);
			v25 = lda_u64(add64(a0, splat64(368u64 as u64)), v23);
			v28 = bsl_r(v14, orr_r(v21, lt64s(v25, v18)), splat(if false { u32::MAX } else { 0 }));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v31;
}

/// `po_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i677e912bc912e15e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v42: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v78: u32;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	'b4: {
		v1 = k;
		v101 = fla((fp as u64).wrapping_add(0), 4);
		v102 = (fp as u64).wrapping_add(0);
		v103 = a3.wrapping_sub(v102);
		v104 = add64(v101, splat64(v103 as u64));
		v105 = fla((fp as u64).wrapping_add(0), 4);
		v106 = (fp as u64).wrapping_add(0);
		v107 = a4.wrapping_sub(v106);
		v108 = add64(v105, splat64(v107 as u64));
		v16 = ifaaeeccb9b853e96(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v19 = lda_u64(a1, v1);
		v20 = ia2aad89bd7ca8da8(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v21 = i6608ffbe68efb8e6(cx, fp.wrapping_add(13824), v1, v19, v16, v20);
		v23 = cne_r(v21, splat(4294967295u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = lo::<2, 4>(v16);
			v29 = add64(a1, splat64(8u64 as u64));
			v30 = lda_u64(v29, v25);
			v32 = lda_u32_o(add64(v30, splat64(320u64 as u64)), v25);
			(v37, v38, v39) = (v25, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v40 = any(&v37);
					if v40 {
						v50 = clt_r(splat(v38 as u32), v32);
						v53 = and_r(v50, ceq_r(v39, splat(4294967295u32 as u32)));
						v54 = and_r(v37, v53);
						v55 = any(&v54);
						if v55 {
							v58 = cne_r(v28, splat(0u32 as u32));
							v59 = v58;
							v60 = and_r(v54, v59);
							v61 = lda_u64(v29, v60);
							v68 = lda_u32(add64(v61, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v38).wrapping_add(0u32))) as u64)) as u64)), v60);
							v71 = and_r(v58, ceq_r(v68, v28));
							v72 = and_r(v54, v71);
							v73 = bsl_r(v72, splat(v38 as u32), v39);
							v74 = bic_r(v54, v24);
							v75 = any(&v74);
							if v75 {
								v78 = v38.wrapping_add(1u32);
								(v37, v38, v39) = (v74, v78, v73);
								continue 'l3;
							} else {
								v42 = v73;
								break 'b9;
							}
						} else {
							v42 = v39;
							break 'b9;
						}
					} else {
						v42 = v39;
						break 'b9;
					}
				}
				v44 = ceq_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v25, v44);
				v46 = orr_r(v24, v45);
				v47 = bic_r(v25, v46);
				v48 = any(&v47);
				if v48 {
					v81 = lda_u64(v29, v47);
					v82 = mul_r(splat(8u32 as u32), v42);
					v88 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v47);
					{ let v = v88; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v47, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v107 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v90 = lda_u64(v29, v47);
					v96 = lda_u32_o(add64(v90, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v82, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v47);
					{ let v = v96; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v47, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v103 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v98 = bsl_r(v47, v42, splat(4294967295u32 as u32));
					v35 = v98;
					break 'b4;
				} else {
					v35 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v35;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67843888dc3359eb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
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
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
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
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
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
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67f9706d549eff36(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v30: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v44: u64;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i16ac204cdd657e7e(cx, fp.wrapping_add(13824), v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((fp as u64).wrapping_add(7936), 80);
				v17 = fla((fp as u64).wrapping_add(7424), 4);
				v44 = (fp as u64).wrapping_add(7424);
				v18 = fla((fp as u64).wrapping_add(7680), 1);
				v19 = fla((fp as u64).wrapping_add(10496), 80);
				i64309cc78d7aea7b(cx, fp.wrapping_add(13824), v1, splat64(a0 as u64), a1, v44, v18);
				v21 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v33 = i299e36266d815bf7(cx, fp.wrapping_add(13824), v26, a0, v11, v32, a2);
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v37 = any(&v27);
			if v37 {
				v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v40 = i74bd6b5b7d04d110(cx, fp.wrapping_add(13824), v27, v16, v39, splat(a2 as u32));
				v41 = bsl_w(v27, v40, v36);
				v30 = v41;
				break 'b3;
			} else {
				v30 = v36;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67f9eaf7f492f14c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i6b917f4e7a6c4d23(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i67fa7c3f5b071640(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6868d238f843fd06(cx: Cx) {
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
	ia4cd641d6f83ba51(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

