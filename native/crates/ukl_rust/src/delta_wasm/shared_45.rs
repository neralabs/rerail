//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_sketch_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd02e7fab0e3e4fa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(56320);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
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
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			if8563c48286bdd7d(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(58880), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(58880), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(42496), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(42496), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v138);
			v141 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v141);
			id5ec01aa7b340c02(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd392d5cbd2ea8e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v137 = ib22630041ede8d5a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v106, v51, v133, a2.wrapping_add(((v76.wrapping_mul(v50) as u64))), a3, v83, v84);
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

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibd494fe05e3f0b75(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: R<2>;
	v10 = k;
	v53 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, v145);
				v147 = i4f5177a6cce24784(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v121, v146, v124, v88, v134, 5u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = (cx.fp as u64).wrapping_add(21248);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = (cx.fp as u64).wrapping_add(22784);
						i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
						v169 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v169 as u64) as *const u8, (v167 as u64) as *mut u8, 48);
						core::ptr::copy((v167 as u64) as *const u8, (v156 as u64) as *mut u8, 48);
						v172 = if9575a5c5830a4eb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v121, v124, v88, v134);
						v173 = v172;
						v174 = and_r(v152, v173);
						v175 = bic_r(v152, v173);
						v176 = any(&v174);
						if v176 {
							v180 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v181 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v60, v180);
							v184 = v181;
							break 'b17;
						} else {
							v184 = v53;
							break 'b17;
						}
					}
					'b20: {
						v185 = any(&v175);
						if v185 {
							v188 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v189 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v60, v188);
							v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
							v193 = v190;
							break 'b20;
						} else {
							v193 = splat64(v184 as u64);
							break 'b20;
						}
					}
					v195 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v196 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v195);
					v198 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v199 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v198);
					v200 = (((v144 as u64)) as *const u32).read_unaligned();
					v201 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v200);
					v202 = (((v157 as u64)) as *const u32).read_unaligned();
					v203 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v202);
					v205 = i957a1b9ed82f9d85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v196 as u64), splat64(v199 as u64), splat64(v201 as u64), splat64(v203 as u64), splat64(v156 as u64), splat64(v124 as u64), v88, v147, 5u32, v193, and_r(v133, splat(268435455u32 as u32)));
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
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdbe3ed2e6adf4e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `drop_part`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibddd7acf29de7762(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v79: bool;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v97: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: bool;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v67: u32;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: bool;
	let mut v209: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v215: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v241: u32;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v26 = (0u32 < a1);
				if v26 {
					v32 = 0u32;
					'l6: loop {
						'b12: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 7] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i235b2f5689ed41ce(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							} else {
								i92ace34d4d116e83(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				'b15: {
					v79 = any(&v75);
					if v79 {
						if v26 {
							(v81, v82, v83) = (v75, 0u32, splat(4294967295u32 as u32));
							'l18: loop {
								'b32: {
									v84 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v85 = (v82 as u64);
									v86 = v85.wrapping_mul(4u64);
									v87 = add64(v84, splat64(v86 as u64));
									v88 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v89 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v91 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v92 = clt_r(v88, v91);
									v93 = v92;
									v94 = and_r(v81, v93);
									v95 = any(&v94);
									if v95 {
										'b38: {
											v111 = ceq_r(v83, splat(4294967295u32 as u32));
											v112 = v111;
											v113 = bic_r(v94, v112);
											v114 = any(&v113);
											if v114 {
												v125 = add64(a0, splat64(v85.wrapping_mul(80u64) as u64));
												v126 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
												v127 = cat_w(v83, R([vdupq_n_u32(0); 2]));
												v129 = add64(a0, mul64(v127, splat64(80u64 as u64)));
												v132 = lda_u32(add64(v84, mul64(v127, splat64(4u64 as u64))), v113);
												v133 = i59ac58c5b9d841e9(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v113, v125, v126, v129, v132);
												v134 = bsl_r(v113, v133, v111);
												v137 = v134;
												break 'b38;
											} else {
												v137 = v111;
												break 'b38;
											}
										}
										v138 = bsl_r(v94, v137, v92);
										v117 = v138;
										break 'b32;
									} else {
										v117 = v92;
										break 'b32;
									}
								}
								v118 = v117;
								v119 = and_r(v81, v118);
								v120 = bsl_r(v119, splat(v82 as u32), v83);
								v121 = bic_r(v81, v76);
								v122 = any(&v121);
								if v122 {
									v140 = v82.wrapping_add(1u32);
									if v122 {
										if ((v140 < a1)) {
											(v81, v82, v83) = (v121, v140, v120);
											continue 'l18;
										} else {
											v97 = v120;
											break 'b15;
										}
									} else {
										v97 = v120;
										break 'b15;
									}
								} else {
									v97 = v120;
									break 'b15;
								}
							}
						} else {
							v97 = splat(4294967295u32 as u32);
							break 'b15;
						}
					} else {
						v97 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				'b27: {
					v98 = bic_r(v75, v76);
					v100 = ceq_r(v97, splat(4294967295u32 as u32));
					v101 = and_r(v98, v100);
					v102 = bsl_r(v101, v77, v78);
					v103 = orr_r(v76, v101);
					v104 = bic_r(v98, v103);
					v105 = any(&v104);
					if v105 {
						'b35: {
							v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v149 = cat_w(v97, R([vdupq_n_u32(0); 2]));
							v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
							v152 = lda_u32(v151, v104);
							sta_u32(v151, v104, add_r(v152, splat(1u32 as u32)));
							v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
							v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v104), R([vdupq_n_u32(0); 2]));
							v159 = v158;
							v160 = and_r(v104, v159);
							v161 = any(&v160);
							if v161 {
								'b41: {
									v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
									cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
									v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
									v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
									v173 = ceq_r(v171, splat(4294967295u32 as u32));
									v174 = bic_r(v160, v173);
									v175 = any(&v174);
									if v175 {
										v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v186 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
										v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
										v190 = v187;
										break 'b41;
									} else {
										v190 = splat64((0i64 as i64) as u64);
										break 'b41;
									}
								}
								v192 = bsl_r(v160, ne64(v190, a2), v158);
								v178 = v192;
								break 'b35;
							} else {
								v178 = v158;
								break 'b35;
							}
						}
						v179 = v178;
						v180 = and_r(v104, v179);
						v181 = bic_r(v104, v180);
						v182 = bic_r(v181, v103);
						v183 = any(&v182);
						if v183 {
							v194 = i81ef3b787f398e59(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v97, a2, v152);
							v195 = v194;
							v196 = and_r(v182, v195);
							v197 = orr_r(v180, v196);
							v198 = bic_r(v182, v197);
							v199 = bic_r(v198, v103);
							v200 = any(&v199);
							if v200 {
								'b53: {
									if ((a3 != 0u64)) {
										(v211, v212) = (v199, 0u32);
										'l52: loop {
											'b58: {
												v213 = any(&v211);
												if v213 {
													v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
													v229 = clt_r(splat(v212 as u32), v227);
													v230 = and_r(v211, v229);
													v231 = any(&v230);
													if v231 {
														v234 = add_r(a4, v77);
														v235 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, splat(v212 as u32));
														id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
														v237 = bic_r(v230, v103);
														v238 = any(&v237);
														if v238 {
															v241 = v212.wrapping_add(1u32);
															(v211, v212) = (v237, v241);
															continue 'l52;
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
											v215 = add_r(a4, v77);
											v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
											v218 = mul_r(splat(4u32 as u32), v215);
											{ let i = words2(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
								v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
								v164 = v209;
								break 'b27;
							} else {
								v164 = v77;
								break 'b27;
							}
						} else {
							v164 = v77;
							break 'b27;
						}
					} else {
						v164 = v77;
						break 'b27;
					}
				}
				v165 = bic_r(v75, v103);
				v166 = any(&v165);
				if v166 {
					(v75, v76, v77, v78) = (v165, v103, v164, v102);
					continue 'l7;
				} else {
					v30 = v102;
					break 'b5;
				}
			}
		} else {
			v28 = i734985ce4b0285c7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdf8b71710a0f497(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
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
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			if8563c48286bdd7d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i78d9941430597ae6(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v7, 104);
			i9a82b84ec7c6054c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v121, v127, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `part_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe91db9c8b42fe7f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v25: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words2(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}

/// `enc_join`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe9eeb25e8efc8a1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v4: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: i64;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v74: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v173: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v196: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v199: u32;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v261: R<4>;
	let mut v262: R<4>;
	let mut v266: R<4>;
	let mut v267: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	v4 = k;
	v33 = lda_u64(add64(a0, splat64(240u64 as u64)), v4);
	v34 = fla((cx.fp as u64).wrapping_add(12800), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(12808), 88);
	v37 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
	{ let i = words2(iota(0)); stj_u64(v4, splat64(v37 as u64), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(12816), 88);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
	{ let i = words2(iota(0)); stj_u64(v4, v40, |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v42 = add64(v34, splat64(40u64 as u64));
	v43 = (cx.fp as u64).wrapping_add(20992);
	(((v43 as u64)) as *mut u64).write_unaligned(((!0u64)));
	v46 = (cx.fp as u64).wrapping_add(21000);
	(((v46 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
	v48 = (cx.fp as u64).wrapping_add(21504);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v50 = (cx.fp as u64).wrapping_add(15616);
	core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), [(v50 as u64); 8], &v4, 16);
	v53 = add64(v34, splat64(56u64 as u64));
	(((v43 as u64)) as *mut u64).write_unaligned(0u64);
	(((v46 as u64)) as *mut i64).write_unaligned(v37);
	core::ptr::copy((v43 as u64) as *const u8, (v48 as u64) as *mut u8, 16);
	v57 = (cx.fp as u64).wrapping_add(16128);
	core::ptr::copy((v48 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
	cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), [(v57 as u64); 8], &v4, 16);
	v60 = fla((cx.fp as u64).wrapping_add(12872), 88);
	{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(12880), 88);
	{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(12884), 88);
	v65 = add64(a1, splat64(20u64 as u64));
	v66 = lda_u32(v65, v4);
	{ let i = words2(iota(0)); stj_u32(v4, v66, |j| (((cx.fp as u64).wrapping_add(12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
	(v69, v70, v71) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v72 = any(&v69);
			if v72 {
				v82 = v70.wrapping_mul(128u32);
				v83 = lda_u32(v65, v69);
				v85 = clt_r(splat(v82 as u32), v83);
				v86 = and_r(v69, v85);
				v87 = any(&v86);
				if v87 {
					v91 = lda_u32(add64(a1, splat64(24u64 as u64)), v86);
					v93 = lda_u32(add64(a1, splat64(28u64 as u64)), v86);
					v95 = add_r(v91, mul_r(splat(v70 as u32), v93));
					v96 = lda_u32(v65, v86);
					v97 = sub_r(v96, splat(v82 as u32));
					v99 = clt_r(splat(128u32 as u32), v97);
					v100 = bic_r(v86, v99);
					v101 = bsl_r(v100, v97, splat(128u32 as u32));
					v104 = lda_u64(add64(v33, cat_w(v95, R([vdupq_n_u32(0); 2]))), v86);
					v108 = lda_u64(add64(v33, cat_w(add_r(v95, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v109 = fla((cx.fp as u64).wrapping_add(18176), 16);
					v113 = lda_u64(add64(v33, cat_w(add_r(v95, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v113, |j| (((cx.fp as u64).wrapping_add(18176)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v115 = fla((cx.fp as u64).wrapping_add(18184), 16);
					v119 = lda_u64(add64(v33, cat_w(add_r(v95, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v119, |j| (((cx.fp as u64).wrapping_add(18184)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v121 = fla((cx.fp as u64).wrapping_add(18688), 16);
					v125 = lda_u64(add64(v33, cat_w(add_r(v95, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v125, |j| (((cx.fp as u64).wrapping_add(18688)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v127 = fla((cx.fp as u64).wrapping_add(18696), 16);
					v131 = lda_u64(add64(v33, cat_w(add_r(v95, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					{ let i = words2(iota(0)); stj_u64(v86, v131, |j| (((cx.fp as u64).wrapping_add(18696)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v136 = lda_u32(add64(v33, cat_w(add_r(v95, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v86);
					v139 = add64(v33, cat_w(add_r(v95, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
					v140 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					sta_u64(v139, v86, v140);
					v144 = add64(v33, cat_w(add_r(v95, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
					v145 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					sta_u32(v144, v86, v145);
					v147 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					v149 = lt64s(v104, v147);
					v150 = bic_r(v86, v149);
					v151 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v150, v151, v104), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v154 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					v156 = lt64s(v154, v108);
					v157 = bic_r(v86, v156);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v157, v158, v108), |j| (((cx.fp as u64).wrapping_add(12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v161 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					v163 = lt64s(v161, v104);
					v164 = bic_r(v86, v163);
					v165 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, bsl_w(v164, v165, v104), |j| (((cx.fp as u64).wrapping_add(12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v168 = fla((cx.fp as u64).wrapping_add(19456), 16);
					i03c065b3183d2f67(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v86, v42, v109);
					v170 = fla((cx.fp as u64).wrapping_add(22528), 16);
					cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(22528), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19456), iota(0), 16), &v86, 16);
					v173 = fla((cx.fp as u64).wrapping_add(19968), 16);
					ieb11ef3804b5602b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v86, v53, v121);
					cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(22528), &v86, 16);
					cpy(at((cx.fp as u64).wrapping_add(12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64).wrapping_add(19968), iota(0), 16), &v86, 16);
					v177 = and_r(v136, splat(65535u32 as u32));
					v178 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u32(v86, add_r(v178, v177), |j| (((cx.fp as u64).wrapping_add(12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v181 = cat_w(v101, R([vdupq_n_u32(0); 2]));
					v182 = v108;
					v184 = sub64(v182, v104);
					v185 = { let w0 = l64(v184); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
					v189 = mul64(v181, cat_w(sub_r(splat(64u32 as u32), (lo::<2, 4>(v185))), R([vdupq_n_u32(0); 2])));
					v190 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
					{ let i = words2(iota(0)); stj_u64(v86, add64(v190, v189), |j| (((cx.fp as u64).wrapping_add(12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
					v196 = bsl_r(v86, orr_r(v71, cne_r(R(core::array::from_fn(|r| vshlq_u32(v136.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32))), v71);
					if v87 {
						v199 = v70.wrapping_add(1u32);
						(v69, v70, v71) = (v86, v199, v196);
						continue 'l1;
					} else {
						v74 = v196;
						break 'b6;
					}
				} else {
					v74 = v71;
					break 'b6;
				}
			} else {
				v74 = v71;
				break 'b6;
			}
		}
		'b11: {
			v75 = fla((cx.fp as u64).wrapping_add(12824), 88);
			v76 = lda_u32(v65, v4);
			v78 = ceq_r(v76, splat(0u32 as u32));
			v79 = bic_r(v4, v78);
			v80 = any(&v79);
			if v80 {
				v202 = if9fef827cd19da8a(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v79, a0, a1, splat(0u32 as u32));
				v203 = bsl_w(v79, v202, splat64((0i64 as i64) as u64));
				v206 = v203;
				break 'b11;
			} else {
				v206 = splat64((0i64 as i64) as u64);
				break 'b11;
			}
		}
		'b14: {
			{ let i = words2(iota(0)); stj_u64(v4, v206, |j| (((cx.fp as u64).wrapping_add(12824)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
			v208 = fla((cx.fp as u64).wrapping_add(12832), 88);
			v209 = lda_u32(v65, v4);
			v211 = ceq_r(v209, splat(0u32 as u32));
			v212 = bic_r(v4, v211);
			v213 = any(&v212);
			if v213 {
				v215 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
				v216 = lda_u32(v65, v212);
				v218 = if9fef827cd19da8a(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v212, a0, a1, sub_r(v216, splat(1u32 as u32)));
				v219 = lda_u32(v65, v212);
				v220 = i2fd3b6484b37c108(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v212, v215, v218, v219);
				v221 = bsl_w(v212, v220, splat64((0i64 as i64) as u64));
				v224 = v221;
				break 'b14;
			} else {
				v224 = splat64((0i64 as i64) as u64);
				break 'b14;
			}
		}
		{ let i = words2(iota(0)); stj_u64(v4, v224, |j| (((cx.fp as u64).wrapping_add(12832)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v227 = add64(v33, cat_w(a2, R([vdupq_n_u32(0); 2])));
		v228 = ld_u64(((cx.fp as u64).wrapping_add(12800)) as *const u8, iota(0), 88);
		sta_u64(v227, v4, v228);
		v232 = add64(v33, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
		v233 = ld_u64(((cx.fp as u64).wrapping_add(12808)) as *const u8, iota(0), 88);
		sta_u64(v232, v4, v233);
		v237 = add64(v33, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
		v238 = fla((cx.fp as u64).wrapping_add(12840), 88);
		v239 = ld_u64(((cx.fp as u64).wrapping_add(12840)) as *const u8, iota(0), 88);
		sta_u64(v237, v4, v239);
		v243 = add64(v33, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
		v244 = fla((cx.fp as u64).wrapping_add(12848), 88);
		v245 = ld_u64(((cx.fp as u64).wrapping_add(12848)) as *const u8, iota(0), 88);
		sta_u64(v243, v4, v245);
		v249 = add64(v33, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
		v250 = fla((cx.fp as u64).wrapping_add(12856), 88);
		v251 = ld_u64(((cx.fp as u64).wrapping_add(12856)) as *const u8, iota(0), 88);
		sta_u64(v249, v4, v251);
		v255 = add64(v33, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
		v256 = fla((cx.fp as u64).wrapping_add(12864), 88);
		v257 = ld_u64(((cx.fp as u64).wrapping_add(12864)) as *const u8, iota(0), 88);
		sta_u64(v255, v4, v257);
		v261 = add64(v33, cat_w(add_r(a2, splat(48u32 as u32)), R([vdupq_n_u32(0); 2])));
		v262 = ld_u64(((cx.fp as u64).wrapping_add(12872)) as *const u8, iota(0), 88);
		sta_u64(v261, v4, v262);
		v266 = add64(v33, cat_w(add_r(a2, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
		v267 = ld_u32(((cx.fp as u64).wrapping_add(12880)) as *const u8, iota(0), 88);
		sta_u32(v266, v4, v267);
		v271 = add64(v33, cat_w(add_r(a2, splat(60u32 as u32)), R([vdupq_n_u32(0); 2])));
		v272 = ld_u32(((cx.fp as u64).wrapping_add(12884)) as *const u8, iota(0), 88);
		sta_u32(v271, v4, v272);
		v276 = add64(v33, cat_w(add_r(a2, splat(64u32 as u32)), R([vdupq_n_u32(0); 2])));
		v277 = ld_u64(((cx.fp as u64).wrapping_add(12816)) as *const u8, iota(0), 88);
		sta_u64(v276, v4, v277);
		v281 = add64(v33, cat_w(add_r(a2, splat(72u32 as u32)), R([vdupq_n_u32(0); 2])));
		v282 = ld_u64(((cx.fp as u64).wrapping_add(12824)) as *const u8, iota(0), 88);
		sta_u64(v281, v4, v282);
		v286 = add64(v33, cat_w(add_r(a2, splat(80u32 as u32)), R([vdupq_n_u32(0); 2])));
		v287 = ld_u64(((cx.fp as u64).wrapping_add(12832)) as *const u8, iota(0), 88);
		sta_u64(v286, v4, v287);
		v291 = add64(v33, cat_w(add_r(a2, splat(88u32 as u32)), R([vdupq_n_u32(0); 2])));
		v292 = v74;
		v293 = bic_r(v4, v292);
		sta_u32(v291, v4, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)));
		return ;
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibea8841976d8f7f8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v53: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v117: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: bool;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: R<2>;
	v10 = k;
	v53 = 0u64;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v88 = add_r(splat(a27.wrapping_sub(v70).wrapping_mul(8u32) as u32), a28);
			v93 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v88, splat(v93 as u32));
			v95 = v94;
			v96 = bic_r(v10, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v100 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v101 = (v100 != 0u32);
					if v101 {
						v116 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v112 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v114 = bsl_r(v96, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
						v116 = v114;
						break 'b8;
					}
				}
				v117 = bsl_r(v96, v116, v94);
				v104 = v117;
				break 'b7;
			} else {
				v104 = v94;
				break 'b7;
			}
		}
		v105 = v104;
		v106 = and_r(v10, v105);
		v107 = bic_r(v10, v106);
		v108 = any(&v107);
		if v108 {
			v120 = (((v74.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v120);
			v123 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v107, v60, v123);
			v126 = (((v124.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v130 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v126 as u32), v88), splat(3u32 as u32))));
			v133 = ld_u32((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v107, v130), 1);
			v134 = (((v77 as u64)) as *const u32).read_unaligned();
			v137 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v138 = and_r(v107, v137);
			v139 = orr_r(v106, v138);
			v140 = bic_r(v107, v139);
			v141 = any(&v140);
			if v141 {
				v144 = v74.wrapping_add(20u64);
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v146 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v60, v145);
				v147 = i4f5177a6cce24784(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v140, v121, v146, v124, v88, v134, 2u32);
				v149 = ceq_r(v147, splat(4294967295u32 as u32));
				v150 = and_r(v140, v149);
				v151 = orr_r(v139, v150);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					'b17: {
						v156 = (cx.fp as u64).wrapping_add(21248);
						v157 = v74.wrapping_add(24u64);
						v158 = (((v157 as u64)) as *const u32).read_unaligned();
						v159 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v158);
						v161 = (((v74.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v161);
						v164 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v166 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v167 = (cx.fp as u64).wrapping_add(22784);
						i2403111aea3db20f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v74, v159, v162, 8u32, v164, v166);
						v169 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v169 as u64) as *const u8, (v167 as u64) as *mut u8, 48);
						core::ptr::copy((v167 as u64) as *const u8, (v156 as u64) as *mut u8, 48);
						v172 = if9575a5c5830a4eb(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v121, v124, v88, v134);
						v173 = v172;
						v174 = and_r(v152, v173);
						v175 = bic_r(v152, v173);
						v176 = any(&v174);
						if v176 {
							v180 = (((v74.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v181 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v60, v180);
							v184 = v181;
							break 'b17;
						} else {
							v184 = v53;
							break 'b17;
						}
					}
					'b20: {
						v185 = any(&v175);
						if v185 {
							v188 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v189 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v60, v188);
							v190 = bsl_w(v175, splat64(v189 as u64), splat64(v184 as u64));
							v193 = v190;
							break 'b20;
						} else {
							v193 = splat64(v184 as u64);
							break 'b20;
						}
					}
					v195 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v196 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v195);
					v198 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v199 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v198);
					v200 = (((v144 as u64)) as *const u32).read_unaligned();
					v201 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v200);
					v202 = (((v157 as u64)) as *const u32).read_unaligned();
					v203 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, v60, v202);
					v205 = i957a1b9ed82f9d85(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v152, splat64(v60 as u64), splat64(v121 as u64), splat64(v196 as u64), splat64(v199 as u64), splat64(v201 as u64), splat64(v203 as u64), splat64(v156 as u64), splat64(v124 as u64), v88, v147, 2u32, v193, and_r(v133, splat(268435455u32 as u32)));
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
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibeedcacecfdefc1f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v70: bool;
	let mut v72: u32;
	let mut v82: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v96: bool;
	let mut v114: u32;
	let mut v117: i64;
	let mut v120: i32;
	let mut v124: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: i64;
	let mut v133: i32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v98: u32;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v154: u32;
	let mut v157: i64;
	let mut v160: i32;
	let mut v164: u32;
	let mut v237: u32;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v106: u32;
	let mut v169: u32;
	let mut v170: R<2>;
	let mut v204: R<2>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u32;
	let mut v291: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v295: u32;
	let mut v308: u64;
	let mut v309: u64;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u64;
	let mut v325: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v335: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u32;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u32;
	let mut v246: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v225: u32;
	let mut v296: u32;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: i64;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v709: R<2>;
	let mut v710: u32;
	let mut v711: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v301: u32;
	let mut v367: i64;
	let mut v368: u64;
	let mut v369: i64;
	let mut v421: bool;
	let mut v699: u32;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u64;
	let mut v717: u64;
	let mut v718: u32;
	let mut v719: u32;
	let mut v722: u32;
	let mut v723: u64;
	let mut v725: u64;
	let mut v727: u64;
	let mut v729: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: bool;
	let mut v217: u32;
	let mut v302: bool;
	let mut v375: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v385: u64;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u32;
	let mut v397: u32;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v404: u64;
	let mut v406: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u32;
	let mut v670: u32;
	let mut v671: u32;
	let mut v672: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v746: R<2>;
	let mut v750: R<2>;
	let mut v748: bool;
	let mut v305: R<2>;
	let mut v431: u64;
	let mut v424: u64;
	let mut v425: u64;
	let mut v426: u64;
	let mut v427: u64;
	let mut v429: u64;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v751: R<2>;
	let mut v752: bool;
	let mut v754: u32;
	let mut v756: u32;
	let mut v767: u64;
	let mut v769: bool;
	let mut v432: u64;
	let mut v433: bool;
	let mut v687: u32;
	let mut v688: u32;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v806: u32;
	let mut v773: R<2>;
	let mut v435: bool;
	let mut v436: R<2>;
	let mut v439: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v776: u32;
	let mut v778: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v797: u64;
	let mut v799: bool;
	let mut v803: R<2>;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v445: bool;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v579: u64;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v585: u32;
	let mut v586: u32;
	let mut v593: u32;
	let mut v601: u64;
	let mut v604: u64;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v621: u32;
	let mut v629: u64;
	let mut v631: R<4>;
	let mut v634: R<4>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v637: bool;
	let mut v638: u64;
	let mut v639: u64;
	let mut v476: u64;
	let mut v478: u32;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v645: u32;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v651: u32;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v658: u32;
	let mut v659: R<2>;
	let mut v517: u64;
	let mut v518: u32;
	let mut v510: u64;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v486: u32;
	let mut v487: u64;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<4>;
	let mut v515: R<2>;
	let mut v545: u32;
	let mut v489: u32;
	let mut v490: u32;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u64;
	let mut v503: u64;
	let mut v507: u32;
	let mut v532: u64;
	let mut v525: u64;
	let mut v526: u64;
	let mut v527: u64;
	let mut v528: u64;
	let mut v530: u64;
	let mut v534: u64;
	let mut v536: u32;
	let mut v539: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(240u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (0u32 < v52);
		if v70 {
			v72 = 0u32;
			'l3: loop {
				v82 = 0u32;
				'l5: loop {
					'b16: {
						v83 = (cx.fp as u64).wrapping_add(12544);
						i2664d8829fc47f09(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v47, v72, v82);
						v85 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
						v87 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v47 as u64) as *const u8, (v87 as u64) as *mut u8, 104);
						v89 = (cx.fp as u64).wrapping_add(57392);
						v90 = (((v89 as u64)) as *const u32).read_unaligned();
						i4a133dcfeb9f24ef(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v83, v90.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v82).wrapping_mul(128u32)));
						v96 = any(&v9);
						if v96 {
							v98 = v82.wrapping_add(1u32);
							if v96 {
								if ((v98 < 2u32)) {
									v82 = v98;
									continue 'l5;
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
					if v96 {
						v106 = v72.wrapping_add(1u32);
						if v96 {
							if ((v106 < v52)) {
								v72 = v106;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v75 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v76 = (v75 as u32);
	if ((v54 == 2u32)) {
		v114 = v76.wrapping_add(8u32);
		v117 = (((v114 & ((!3u32)))) as i64);
		v120 = (((a1.wrapping_add(((v114 as u64))) as u64)) as *const i32).read_unaligned();
		v124 = (v117.wrapping_add((((v120 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v56)) {
			(v150, v151) = (0u32, v18);
			'l17: loop {
				'b33: {
					v154 = v124.wrapping_add(v150.wrapping_mul(24u32)).wrapping_add(16u32);
					v157 = (((v154 & ((!7u32)))) as i64);
					v160 = (((a1.wrapping_add(((v154 as u64))) as u64)) as *const i32).read_unaligned();
					v164 = (v157.wrapping_add((((v160 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v58)) {
						(v169, v170) = (0u32, v151);
						'l32: loop {
							'b52: {
								v172 = v164.wrapping_add(v169.wrapping_mul(64u32));
								v173 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v47 as u64) as *const u8, (v173 as u64) as *mut u8, 104);
								v175 = (cx.fp as u64).wrapping_add(57384);
								v176 = (((v175 as u64)) as *const u32).read_unaligned();
								v177 = (cx.fp as u64).wrapping_add(57440);
								v178 = (((v177 as u64)) as *const u32).read_unaligned();
								v184 = v176.wrapping_add(v150.wrapping_mul(v178).wrapping_add(v169).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v185 = (cx.fp as u64).wrapping_add(67840);
								ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v48, v184);
								v187 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 88);
								v189 = (cx.fp as u64).wrapping_add(59904);
								i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v185, 4294967295u32);
								v191 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 248);
								v193 = (cx.fp as u64).wrapping_add(57856);
								ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v189);
								v195 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 64);
								v197 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v193 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v199 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v197 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v201 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v47, v172, v199, 0u32, v150, 0u32, v169, a2);
								if ((!v201)) {
									v210 = orr_r(v170, v9);
									v213 = v210;
									break 'b52;
								} else {
									v213 = v170;
									break 'b52;
								}
							}
							v214 = bic_r(v9, v213);
							v215 = any(&v214);
							if v215 {
								v217 = v169.wrapping_add(1u32);
								if v215 {
									if ((v217 < v58)) {
										(v169, v170) = (v217, v213);
										continue 'l32;
									} else {
										v204 = v213;
										break 'b33;
									}
								} else {
									v204 = v213;
									break 'b33;
								}
							} else {
								v204 = v213;
								break 'b33;
							}
						}
					} else {
						v204 = v151;
						break 'b33;
					}
				}
				v205 = bic_r(v9, v204);
				v206 = any(&v205);
				if v206 {
					v225 = v150.wrapping_add(1u32);
					if v206 {
						if ((v225 < v56)) {
							(v150, v151) = (v225, v204);
							continue 'l17;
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
		'b19: {
			v127 = v76.wrapping_add(32u32);
			v128 = (!7u32);
			v130 = (((v127 & v128)) as i64);
			v133 = (((a1.wrapping_add(((v127 as u64))) as u64)) as *const i32).read_unaligned();
			v137 = (v130.wrapping_add((((v133 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v138 = v76.wrapping_add(40u32);
			v140 = (((v138 & v128)) as i64);
			v143 = (((a1.wrapping_add(((v138 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v56)) {
				(v233, v234, v235) = (v9, 0u32, v18);
				'l18: loop {
					'b49: {
						v237 = v137.wrapping_add(v234.wrapping_mul(136u32));
						if ((v54 == 3u32)) {
							'b46: {
								v250 = v52.wrapping_add(v234);
								v251 = (cx.fp as u64).wrapping_add(13568);
								v252 = (cx.fp as u64).wrapping_add(57344);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v254 = (cx.fp as u64).wrapping_add(57384);
								v255 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v256 = (cx.fp as u64).wrapping_add(57440);
								v257 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v263 = v255.wrapping_add(v234.wrapping_mul(v257).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v264 = (cx.fp as u64).wrapping_add(17664);
								ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v263);
								v266 = (cx.fp as u64).wrapping_add(60928);
								if any(&v233) { core::ptr::copy((v266 as u64) as *const u8, (v264 as u64) as *mut u8, 88); }
								v268 = v56.wrapping_add(v250);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v270 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v271 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v233, (v48.wrapping_add(((v270.wrapping_add(v268.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v282 = (cx.fp as u64).wrapping_add(15616);
								ie24e90db237ec0b1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v264, v281);
								v284 = (cx.fp as u64).wrapping_add(80896);
								if any(&v233) { core::ptr::copy((v284 as u64) as *const u8, (v282 as u64) as *mut u8, 64); }
								if any(&v233) { core::ptr::copy((v282 as u64) as *const u8, (v251 as u64) as *mut u8, 64); }
								v287 = v237.wrapping_add(8u32);
								v288 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v288 == 5u32)) {
									v295 = 2u32;
									break 'b46;
								} else {
									v295 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								v296 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v296 == 5u32)) {
									v301 = v250;
									break 'b67;
								} else {
									v301 = 0u32;
									break 'b67;
								}
							}
							v302 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a1, v47, v287, v251, v295, v234, v301, 0u32, a2);
							if ((!v302)) {
								v305 = orr_r(v235, v233);
								v246 = v305;
								break 'b49;
							} else {
								v246 = v235;
								break 'b49;
							}
						} else {
							v291 = any(&v233);
							if v291 {
								'b59: {
									v308 = (cx.fp as u64).wrapping_add(13312);
									v309 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v311 = (cx.fp as u64).wrapping_add(57384);
									v312 = (((v311 as u64)) as *const u32).read_unaligned();
									v313 = (cx.fp as u64).wrapping_add(57440);
									v314 = (((v313 as u64)) as *const u32).read_unaligned();
									v320 = v312.wrapping_add(v234.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v321 = (cx.fp as u64).wrapping_add(67840);
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v48, v320);
									v323 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
									v325 = (cx.fp as u64).wrapping_add(59904);
									i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v321, 4294967295u32);
									v327 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
									v329 = (cx.fp as u64).wrapping_add(57856);
									ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v325);
									v331 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
									v333 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
									v335 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v333 as u64) as *const u8, (v335 as u64) as *mut u8, 64);
									core::ptr::copy((v335 as u64) as *const u8, (v308 as u64) as *mut u8, 64);
									v338 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v308 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
									v340 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v308 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v342 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v344 = (((v311 as u64)) as *const u32).read_unaligned();
									v345 = (((v313 as u64)) as *const u32).read_unaligned();
									v351 = v344.wrapping_add(v234.wrapping_mul(v345).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v352 = (cx.fp as u64).wrapping_add(25344);
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v351);
									v354 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v354 as u64) as *const u8, (v352 as u64) as *mut u8, 88);
									core::ptr::copy((v352 as u64) as *const u8, (v342 as u64) as *mut u8, 88);
									v357 = i6d8336715eb602e7(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v46, v56, v234);
									if ((v60 > 16u32)) {
										v361 = (cx.fp as u64).wrapping_add(22536);
										v362 = (((v361 as u64)) as *const i64).read_unaligned();
										v363 = (((v342 as u64)) as *const i64).read_unaligned();
										if ((v362 >= v363)) {
											v367 = (((v361 as u64)) as *const i64).read_unaligned();
											v368 = (v367 as u64);
											v369 = (((v342 as u64)) as *const i64).read_unaligned();
											if ((v368.wrapping_sub(((v369 as u64))) >= 262144u64)) {
												'b91: {
													v375 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v375 as u64) as *mut u8, 0, 12);
													(((v375 as u64)) as *mut u32).write_unaligned(1u32);
													v378 = (cx.fp as u64).wrapping_add(28932);
													(((v378 as u64)) as *mut u32).write_unaligned(3u32);
													v380 = (cx.fp as u64).wrapping_add(28936);
													(((v380 as u64)) as *mut u32).write_unaligned(4u32);
													v382 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v382 as u64) as *mut u8, 0, 12);
													(((v382 as u64)) as *mut u32).write_unaligned(3u32);
													v385 = (cx.fp as u64).wrapping_add(29444);
													(((v385 as u64)) as *mut u32).write_unaligned(4u32);
													v387 = (cx.fp as u64).wrapping_add(29448);
													(((v387 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v390 = (((v311 as u64)) as *const u32).read_unaligned();
													v391 = (((v313 as u64)) as *const u32).read_unaligned();
													v397 = v390.wrapping_add(v234.wrapping_mul(v391).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v398 = (cx.fp as u64).wrapping_add(40192);
													i40cf9b1fcce0917e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, 0u32, v60, v397);
													v400 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v400 as u64) as *const u8, (v398 as u64) as *mut u8, 88);
													v402 = (cx.fp as u64).wrapping_add(32256);
													i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v398, 4294967295u32);
													v404 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 248);
													v406 = (cx.fp as u64).wrapping_add(30208);
													ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v402);
													v408 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v408 as u64) as *const u8, (v406 as u64) as *mut u8, 64);
													v410 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v406 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
													v412 = (((v410 as u64)) as *const u32).read_unaligned();
													if ((v412 == 0u32)) {
														v431 = 0u64;
														break 'b91;
													} else {
														v424 = (cx.fp as u64).wrapping_add(57392);
														v425 = (((v424 as u64)) as *const u64).read_unaligned();
														v426 = (cx.fp as u64).wrapping_add(57400);
														v427 = (((v426 as u64)) as *const u64).read_unaligned();
														v429 = 8u64.wrapping_mul(v425.wrapping_add(v427));
														v431 = v429;
														break 'b91;
													}
												}
												'b105: {
													v432 = v431.wrapping_add(128u64);
													v433 = (v357 != 0u32);
													if v433 {
														v435 = ic0de742eadd4b9a3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, v60);
														v436 = bsl_r(v233, splat(if v435 { u32::MAX } else { 0 }), splat(if v433 { u32::MAX } else { 0 }));
														v439 = v436;
														break 'b105;
													} else {
														v439 = splat(if v433 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v291 {
														(v441, v442, v443, v444) = (v233, 0u32, splat64(v432 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v445 = (v442 > 0u32);
																if v445 {
																	v454 = bsl_r(v441, splat(if ((v357 == 0u32)) { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
																	v457 = v454;
																	break 'b118;
																} else {
																	v457 = splat(if v445 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v458 = v457;
																v459 = bic_r(v441, v458);
																v460 = (v442 == 1u32);
																if v460 {
																	v463 = bsl_r(v459, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 }), splat(if v460 { u32::MAX } else { 0 }));
																	v466 = v463;
																	break 'b125;
																} else {
																	v466 = splat(if v460 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v469 = orr_r(v457, and_r(v466, v439));
																v470 = and_r(v441, v469);
																v471 = bic_r(v441, v470);
																v472 = bic_r(v471, v235);
																v473 = any(&v472);
																if v473 {
																	'b136: {
																		v476 = ((v442 as u64)).wrapping_mul(4u64);
																		v478 = (((v375.wrapping_add(v476) as u64)) as *const u32).read_unaligned();
																		if v473 {
																			v517 = v382.wrapping_add(v476);
																			v518 = (((v517 as u64)) as *const u32).read_unaligned();
																			if ((v478 < v518)) {
																				(v486, v487) = (v478, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																						v489 = (((v311 as u64)) as *const u32).read_unaligned();
																						v490 = (((v313 as u64)) as *const u32).read_unaligned();
																						v496 = v489.wrapping_add(v234.wrapping_mul(v490).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v486).wrapping_mul(128u32));
																						v497 = (cx.fp as u64).wrapping_add(54016);
																						i40cf9b1fcce0917e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, a0, v234, v486, v60, v496);
																						core::ptr::copy((v400 as u64) as *const u8, (v497 as u64) as *mut u8, 88);
																						v500 = (cx.fp as u64).wrapping_add(46080);
																						i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v497, 4294967295u32);
																						core::ptr::copy((v404 as u64) as *const u8, (v500 as u64) as *mut u8, 248);
																						v503 = (cx.fp as u64).wrapping_add(44032);
																						ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v500);
																						core::ptr::copy((v408 as u64) as *const u8, (v503 as u64) as *mut u8, 64);
																						core::ptr::copy((v503 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
																						v507 = (((v410 as u64)) as *const u32).read_unaligned();
																						if ((v507 == 0u32)) {
																							v532 = 0u64;
																							break 'b146;
																						} else {
																							v525 = (cx.fp as u64).wrapping_add(57392);
																							v526 = (((v525 as u64)) as *const u64).read_unaligned();
																							v527 = (cx.fp as u64).wrapping_add(57400);
																							v528 = (((v527 as u64)) as *const u64).read_unaligned();
																							v530 = 8u64.wrapping_mul(v526.wrapping_add(v528));
																							v532 = v530;
																							break 'b146;
																						}
																					}
																					v534 = v487.wrapping_add(v532.wrapping_add(128u64));
																					if v473 {
																						v536 = v486.wrapping_add(1u32);
																						if v473 {
																							v539 = (((v517 as u64)) as *const u32).read_unaligned();
																							if ((v536 < v539)) {
																								(v486, v487) = (v536, v534);
																								continue 'l139;
																							} else {
																								v510 = v534;
																								break 'b136;
																							}
																						} else {
																							v510 = v534;
																							break 'b136;
																						}
																					} else {
																						v510 = v534;
																						break 'b136;
																					}
																				}
																			} else {
																				v510 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v510 = 0u64;
																			break 'b136;
																		}
																	}
																	v512 = lt64(splat64(v510 as u64), v443);
																	v513 = and_r(v472, v512);
																	v514 = bsl_w(v513, splat64(v510 as u64), v443);
																	v515 = bsl_r(v513, splat(v442 as u32), v444);
																	(v481, v482) = (v514, v515);
																	break 'b133;
																} else {
																	(v481, v482) = (v443, v444);
																	break 'b133;
																}
															}
															v483 = bic_r(v441, v235);
															v484 = any(&v483);
															if v484 {
																v545 = v442.wrapping_add(1u32);
																if v484 {
																	if ((v545 < 3u32)) {
																		(v441, v442, v443, v444) = (v483, v545, v481, v482);
																		continue 'l112;
																	} else {
																		v447 = v482;
																		break 'b113;
																	}
																} else {
																	v447 = v482;
																	break 'b113;
																}
															} else {
																v447 = v482;
																break 'b113;
															}
														}
													} else {
														v447 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v448 = bic_r(v233, v235);
												v449 = any(&v448);
												if v449 {
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v554 = (((v311 as u64)) as *const u32).read_unaligned();
													v555 = (((v313 as u64)) as *const u32).read_unaligned();
													v565 = (((v48.wrapping_add(((v554.wrapping_add(v234.wrapping_mul(v555).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v566 = (v565 != 0u32);
													v567 = clt_r(v447, splat(3u32 as u32));
													v568 = ceq_r(v447, splat(1u32 as u32));
													v574 = and_r(v567, ceq_r(and_r(and_r(v568, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 })), splat(if v566 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v575 = and_r(v448, v574);
													v576 = any(&v575);
													if v576 {
														'b126: {
															v579 = (cx.fp as u64).wrapping_add(43520);
															v582 = add64(splat64(v375 as u64), mul64(cat_w(v447, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v583 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
															v585 = (((v311 as u64)) as *const u32).read_unaligned();
															v586 = (((v313 as u64)) as *const u32).read_unaligned();
															v593 = (words2(add_r(splat(v585 as u32), mul_r(add_r(splat(v234.wrapping_mul(v586).wrapping_add(0u32).wrapping_mul(6u32) as u32), v583), splat(128u32 as u32))))[first(&v575) & 7] as u32);
															ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v48, v593);
															core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
															i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v321, 4294967295u32);
															core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
															ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v325);
															core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
															core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
															v601 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v333 as u64) as *const u8, (v601 as u64) as *mut u8, 64);
															core::ptr::copy((v601 as u64) as *const u8, (v579 as u64) as *mut u8, 64);
															v604 = (cx.fp as u64).wrapping_add(47616);
															v605 = v568;
															v606 = bic_r(v575, v605);
															v607 = any(&v606);
															if v607 {
																v610 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v606, v447), 4);
																v611 = add_r(v610, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																v613 = (((v311 as u64)) as *const u32).read_unaligned();
																v614 = (((v313 as u64)) as *const u32).read_unaligned();
																v621 = (words2(add_r(splat(v613 as u32), mul_r(add_r(splat(v234.wrapping_mul(v614).wrapping_add(0u32).wrapping_mul(6u32) as u32), v611), splat(128u32 as u32))))[first(&v606) & 7] as u32);
																ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v48, v621);
																core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
																i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v321, 4294967295u32);
																core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
																ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v325);
																core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
																core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
																v629 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v333 as u64) as *const u8, (v629 as u64) as *mut u8, 64);
																v631 = bsl_w(v606, splat64(v629 as u64), splat64(v579 as u64));
																v634 = v631;
																break 'b126;
															} else {
																v634 = splat64(v579 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v634); core::ptr::copy(f[first(&v575) & 7] as *const u8, (v604 as u64) as *mut u8, 64); }
														v637 = (words2(cne_r(v447, splat(1u32 as u32)))[first(&v575) & 7] != 0);
														v638 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v579, v604, v637);
														v639 = i79df92b50b68b8f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v308, v308, false);
														if ((v638 < v639)) {
															core::ptr::copy((v579 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
															core::ptr::copy((v604 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															v645 = (words2(bsl_r(v606, splat(18u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v646 = bsl_r(v575, splat(v645 as u32), splat(0u32 as u32));
															v648 = ceq_r(v447, splat(0u32 as u32));
															v649 = bic_r(v575, v648);
															v651 = (words2(bsl_r(v649, splat(1u32 as u32), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v652 = bsl_r(v575, splat(v651 as u32), splat(0u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															v654 = bsl_r(v575, v653, splat(0u32 as u32));
															v655 = ld_u32(base_on(&v606, 0u64.wrapping_add((v375 as u64))), ix_on(v606, v447), 4);
															v658 = (words2(bsl_r(v606, add_r(v655, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v575) & 7] as u32);
															v659 = bsl_r(v575, splat(v658 as u32), splat(0u32 as u32));
															(v416, v417, v418, v419, v420) = (v448, v646, v652, v654, v659);
															break 'b59;
														} else {
															(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v421 = any(&v416);
								if v421 {
									(((a1.wrapping_add(((v237.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v416)] as u32));
									(((a1.wrapping_add(((v237.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v416)] as u32));
									v670 = v237.wrapping_add(8u32);
									v671 = (words2(v419)[first(&v416) & 7] as u32);
									v672 = i59760d2ea3be8be1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v416, a1, v47, v670, v338, 0u32, v234, v671, 0u32, a2);
									v674 = ceq_r(v672, R([vdupq_n_u32(0); 2]));
									v675 = and_r(v416, v674);
									v676 = orr_r(v235, v675);
									v677 = bic_r(v416, v676);
									v678 = any(&v677);
									if v678 {
										'b100: {
											v681 = cne_r(v417, splat(0u32 as u32));
											v682 = v681;
											v683 = and_r(v677, v682);
											v684 = any(&v683);
											if v684 {
												v687 = v237.wrapping_add(72u32);
												v688 = (words2(v420)[first(&v683) & 7] as u32);
												v689 = i59760d2ea3be8be1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v683, a1, v47, v687, v340, 0u32, v234, v688, 0u32, a2);
												v691 = bsl_r(v683, ceq_r(v689, R([vdupq_n_u32(0); 2])), v681);
												v694 = v691;
												break 'b100;
											} else {
												v694 = v681;
												break 'b100;
											}
										}
										v695 = v694;
										v696 = and_r(v677, v695);
										v697 = orr_r(v676, v696);
										v246 = v697;
										break 'b49;
									} else {
										v246 = v676;
										break 'b49;
									}
								} else {
									v246 = v235;
									break 'b49;
								}
							} else {
								v246 = v235;
								break 'b49;
							}
						}
					}
					v247 = bic_r(v233, v246);
					v248 = any(&v247);
					if v248 {
						v699 = v234.wrapping_add(1u32);
						if v248 {
							if ((v699 < v56)) {
								(v233, v234, v235) = (v247, v699, v246);
								continue 'l18;
							} else {
								v240 = v246;
								break 'b19;
							}
						} else {
							v240 = v246;
							break 'b19;
						}
					} else {
						v240 = v246;
						break 'b19;
					}
				}
			} else {
				v240 = v18;
				break 'b19;
			}
		}
		v241 = bic_r(v9, v240);
		v242 = any(&v241);
		if v242 {
			if v242 {
				if v70 {
					(v709, v710, v711) = (v241, 0u32, v240);
					'l62: loop {
						'b86: {
							v713 = v147.wrapping_add(v710.wrapping_mul(200u32));
							v714 = v713.wrapping_add(8u32);
							v715 = (cx.fp as u64).wrapping_add(57344);
							if any(&v709) { core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104); }
							v717 = (cx.fp as u64).wrapping_add(57392);
							v718 = (((base_on(&v709, (v717 as u64)) as u64)) as *const u32).read_unaligned();
							v719 = 2u32.wrapping_mul(v710);
							v722 = v718.wrapping_add(v719.wrapping_add(0u32).wrapping_mul(128u32));
							v723 = (cx.fp as u64).wrapping_add(67840);
							ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v722);
							v725 = (cx.fp as u64).wrapping_add(76288);
							if any(&v709) { core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88); }
							v727 = (cx.fp as u64).wrapping_add(59904);
							i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
							v729 = (cx.fp as u64).wrapping_add(88064);
							if any(&v709) { core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248); }
							v731 = (cx.fp as u64).wrapping_add(57856);
							ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
							v733 = (cx.fp as u64).wrapping_add(85504);
							if any(&v709) { core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64); }
							v735 = (cx.fp as u64).wrapping_add(70656);
							if any(&v709) { core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64); }
							v737 = (cx.fp as u64).wrapping_add(13312);
							if any(&v709) { core::ptr::copy((v735 as u64) as *const u8, (v737 as u64) as *mut u8, 64); }
							v739 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v714, v737, 1u32, v710, 0u32, 0u32, a2);
							if ((!v739)) {
								v746 = orr_r(v711, v709);
								v750 = v746;
								break 'b86;
							} else {
								v748 = any(&v709);
								if v748 {
									v754 = v713.wrapping_add(72u32);
									core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
									v756 = (((v717 as u64)) as *const u32).read_unaligned();
									ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v756.wrapping_add(v719.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
									i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
									core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
									ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
									core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
									core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
									v767 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v735 as u64) as *const u8, (v767 as u64) as *mut u8, 64);
									v769 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v754, v767, 1u32, v710, 1u32, 0u32, a2);
									if ((!v769)) {
										v773 = orr_r(v711, v709);
										v750 = v773;
										break 'b86;
									} else {
										if v748 {
											v776 = v713.wrapping_add(136u32);
											v778 = v56.wrapping_add(v62).wrapping_add(v710);
											core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
											v780 = (cx.fp as u64).wrapping_add(57384);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											v782 = (cx.fp as u64).wrapping_add(57440);
											v783 = (((v782 as u64)) as *const u32).read_unaligned();
											ifabff182bd2b9972(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v781.wrapping_add(v778.wrapping_mul(v783).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
											i4dc4f1fc1cd8acf3(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
											core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
											ib904cbbfba5d5bf4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
											core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
											core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
											v797 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v735 as u64) as *const u8, (v797 as u64) as *mut u8, 64);
											v799 = i8b4039c7b1516641(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v776, v797, 0u32, v778, 0u32, 0u32, a2);
											if ((!v799)) {
												v803 = orr_r(v711, v709);
												v750 = v803;
												break 'b86;
											} else {
												v750 = v711;
												break 'b86;
											}
										} else {
											v750 = v711;
											break 'b86;
										}
									}
								} else {
									v750 = v711;
									break 'b86;
								}
							}
						}
						v751 = bic_r(v709, v750);
						v752 = any(&v751);
						if v752 {
							v806 = v710.wrapping_add(1u32);
							if v752 {
								if ((v806 < v52)) {
									(v709, v710, v711) = (v751, v806, v750);
									continue 'l62;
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
				return ;
			}
		} else {
			return ;
		}
	}
}

