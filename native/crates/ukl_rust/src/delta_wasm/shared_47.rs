//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `rr_view`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8eeb5728f4f352c3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v24: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v48 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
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
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v48;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f02f3e2665b3afc(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = if6fe9c52a4b87c99(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f0b056e264b3cfc(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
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
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f312f46f531aa25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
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
					v110 = i7aa747f1767abe73(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i207d10ade60158e1(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f4dd117ff539218(cx: Cx) {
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
	i966782ed8bcd6098(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f5adce4ba9f9e27(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v221: u32;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v198: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v232: u32;
	let mut v227: u32;
	let mut v228: u64;
	let mut v230: u32;
	let mut v202: bool;
	let mut v217: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u32;
	let mut v243: u64;
	let mut v244: bool;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v253: u64;
	let mut v254: bool;
	let mut v215: R<2>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v274: u64;
	let mut v275: bool;
	let mut v284: u64;
	let mut v285: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v321: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v337: u32;
	let mut v392: bool;
	let mut v379: u32;
	let mut v343: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v411: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v354: u32;
	let mut v352: u32;
	let mut v421: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v429: u32;
	let mut v435: u64;
	let mut v441: R<2>;
	let mut v443: u32;
	let mut v449: u64;
	let mut v455: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v375: u32;
	let mut v373: u32;
	let mut v457: u32;
	let mut v377: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(27136), v13);
	v70 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27136), v13, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27136), v13, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v13, v114);
			v116 = bic_r(v13, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v129 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v128);
					v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = (((v129.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v137 = 4u32.wrapping_add(v136);
					v138 = (((v84 as u64)) as *const u32).read_unaligned();
					v139 = (fp as u64).wrapping_add(22272);
					(((v139 as u64)) as *mut u32).write_unaligned(0u32);
					v141 = (fp as u64).wrapping_add(22528);
					(((v141 as u64)) as *mut u32).write_unaligned(0u32);
					(v145, v146, v147, v148, v149, v150) = (v123, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v151 = any(&v145);
							if v151 {
								v159 = splat(if ((v146 < v134)) { u32::MAX } else { 0 });
								v160 = and_r(v145, v159);
								v161 = any(&v160);
								if v161 {
									'b24: {
										v165 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v172 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v146).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v175 = splat(if ((v172.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v176 = and_r(v160, v175);
										v177 = bic_r(v160, v176);
										v178 = bic_r(v177, v122);
										v179 = any(&v178);
										if v179 {
											'b27: {
												v182 = i616bb776cb8903df(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138);
												if v182 {
													v194 = bsl_r(v178, add_r(v147, splat(((v172 & 268435455u32)) as u32)), v147);
													(v200, v201) = (v194, v148);
													break 'b27;
												} else {
													v198 = bsl_r(v178, add_r(v148, splat(((v172 & 268435455u32)) as u32)), v148);
													(v200, v201) = (v147, v198);
													break 'b27;
												}
											}
											v202 = ia0910ecf88f66998(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138, v139, v141);
											if v202 {
												'b39: {
													v205 = bsl_r(v178, add_r(v149, splat(1u32 as u32)), v149);
													v206 = (((v141 as u64)) as *const u32).read_unaligned();
													if ((v206 == 4294967295u32)) {
														v213 = 0u32;
														break 'b39;
													} else {
														v211 = (((v141 as u64)) as *const u32).read_unaligned();
														v213 = v211;
														break 'b39;
													}
												}
												v215 = bsl_r(v178, add_r(v150, splat(v213 as u32)), v150);
												(v185, v186, v187, v188) = (v200, v201, v205, v215);
												break 'b24;
											} else {
												(v185, v186, v187, v188) = (v200, v201, v149, v150);
												break 'b24;
											}
										} else {
											(v185, v186, v187, v188) = (v147, v148, v149, v150);
											break 'b24;
										}
									}
									v189 = bic_r(v160, v122);
									v190 = any(&v189);
									if v190 {
										v217 = v146.wrapping_add(1u32);
										(v145, v146, v147, v148, v149, v150) = (v189, v217, v185, v186, v187, v188);
										continue 'l12;
									} else {
										(v153, v154, v155, v156) = (v186, v185, v187, v188);
										break 'b17;
									}
								} else {
									(v153, v154, v155, v156) = (v148, v147, v149, v150);
									break 'b17;
								}
							} else {
								(v153, v154, v155, v156) = (v148, v147, v149, v150);
								break 'b17;
							}
						}
						if v124 {
							'b30: {
								v221 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v221 != 0u32)) {
									v232 = 0u32;
									break 'b30;
								} else {
									v227 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v228 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v227);
									v230 = (((v228.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v232 = v230;
									break 'b30;
								}
							}
							v233 = v81.wrapping_add(28u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v234);
							v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v238 = 4u32.wrapping_mul(v137);
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v232 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
							v244 = i65f176a58fd6c97a(cx, fp.wrapping_add(27136), v123, v92, 4u32, v243);
							if ((!v244)) {
								return ;
							} else {
								if v124 {
									v253 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v237 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
									v254 = i65f176a58fd6c97a(cx, fp.wrapping_add(27136), v123, v92, 7u32, v253);
									if ((!v254)) {
										return ;
									} else {
										if v124 {
											v260 = v81.wrapping_add(72u64);
											v261 = (((v260 as u64)) as *const u32).read_unaligned();
											v262 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v261);
											v264 = (((v262.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v265 = v81.wrapping_add(76u64);
											v266 = (((v265 as u64)) as *const u32).read_unaligned();
											v267 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v266);
											v269 = (((v267.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v274 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v264 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
											v275 = i65f176a58fd6c97a(cx, fp.wrapping_add(27136), v123, v92, 18u32, v274);
											if ((!v275)) {
												return ;
											} else {
												if v124 {
													v284 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v269) as u32), v156), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
													v285 = i65f176a58fd6c97a(cx, fp.wrapping_add(27136), v123, v92, 19u32, v284);
													if ((!v285)) {
														return ;
													} else {
														if v124 {
															v292 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v293 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v292);
															i8363434e1a57ac40(cx, fp.wrapping_add(27136), v123, v129, v132, v293, v134, v138, 9u32);
															v295 = (((v260 as u64)) as *const u32).read_unaligned();
															v296 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v295);
															v297 = (((v265 as u64)) as *const u32).read_unaligned();
															v298 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v297);
															v300 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v301 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v300);
															v302 = (((v233 as u64)) as *const u32).read_unaligned();
															v303 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v123, v67, v302);
															(v306, v307, v308, v309) = (v123, 0u32, splat(v264 as u32), splat(v269 as u32));
															'l52: loop {
																'b57: {
																	v310 = any(&v306);
																	if v310 {
																		v316 = splat(if ((v307 < v134)) { u32::MAX } else { 0 });
																		v317 = and_r(v306, v316);
																		v318 = any(&v317);
																		if v318 {
																			'b62: {
																				v321 = ia0910ecf88f66998(cx, fp.wrapping_add(27136), v317, v129, v132, v307, v138, v139, v141);
																				if ((!v321)) {
																					(v327, v328) = (v308, v309);
																					break 'b62;
																				} else {
																					if v318 {
																						'b72: {
																							v333 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v308));
																							v334 = add_r(v333, splat(8u32 as u32));
																							v336 = add64(splat64(v296 as u64), cat_w(v334, R([vdupq_n_u32(0); 2])));
																							v337 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v337 == 4294967295u32)) {
																								v343 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v343 = v309;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words2(v334); stj_u32(v317, v343, |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v345 = add_r(v333, splat(12u32 as u32));
																							v347 = add64(splat64(v296 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
																							v348 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v348 == 4294967295u32)) {
																								v354 = 0u32;
																								break 'b82;
																							} else {
																								v352 = (((v141 as u64)) as *const u32).read_unaligned();
																								v354 = v352;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words2(v345); stj_u32(v317, splat(v354 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v356 = (((v139 as u64)) as *const u32).read_unaligned();
																							v357 = 4u32.wrapping_add(v356);
																							v359 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_mul(v307).wrapping_add(v357))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v308)[last(&v317)] as u32));
																							v368 = bsl_r(v317, add_r(v308, splat(1u32 as u32)), v308);
																							v369 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v369 == 4294967295u32)) {
																								v375 = 0u32;
																								break 'b90;
																							} else {
																								v373 = (((v141 as u64)) as *const u32).read_unaligned();
																								v375 = v373;
																								break 'b90;
																							}
																						}
																						v377 = bsl_r(v317, add_r(v309, splat(v375 as u32)), v309);
																						(v327, v328) = (v368, v377);
																						break 'b62;
																					} else {
																						(v327, v328) = (v308, v309);
																						break 'b62;
																					}
																				}
																			}
																			v329 = bic_r(v317, v122);
																			v330 = any(&v329);
																			if v330 {
																				v379 = v307.wrapping_add(1u32);
																				(v306, v307, v308, v309) = (v329, v379, v327, v328);
																				continue 'l52;
																			} else {
																				(v312, v313) = (v327, v328);
																				break 'b57;
																			}
																		} else {
																			(v312, v313) = (v308, v309);
																			break 'b57;
																		}
																	} else {
																		(v312, v313) = (v308, v309);
																		break 'b57;
																	}
																}
																if v124 {
																	(((v296.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v312)[last(&v123)] as u32));
																	(((v298.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v313)[last(&v123)] as u32));
																	(v388, v389, v390, v391) = (v123, 0u32, splat(v237 as u32), splat(v232 as u32));
																	'l65: loop {
																		'b75: {
																			v392 = any(&v388);
																			if v392 {
																				v398 = splat(if ((v389 < v134)) { u32::MAX } else { 0 });
																				v399 = and_r(v388, v398);
																				v400 = any(&v399);
																				if v400 {
																					'b85: {
																						v403 = v132.wrapping_add(324u64);
																						v404 = (((v403 as u64)) as *const u32).read_unaligned();
																						v411 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v404.wrapping_mul(v389).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v414 = splat(if ((v411.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v415 = and_r(v399, v414);
																						v416 = bic_r(v399, v415);
																						v417 = bic_r(v416, v122);
																						v418 = any(&v417);
																						if v418 {
																							v421 = i616bb776cb8903df(cx, fp.wrapping_add(27136), v417, v129, v132, v389, v138);
																							if v421 {
																								v429 = (((v403 as u64)) as *const u32).read_unaligned();
																								v435 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v429.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v435 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v390))[last(&v417)] as u32));
																								v441 = bsl_r(v417, add_r(v390, splat(((v411 & 268435455u32)) as u32)), v390);
																								(v424, v425) = (v441, v391);
																								break 'b85;
																							} else {
																								v443 = (((v403 as u64)) as *const u32).read_unaligned();
																								v449 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v443.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v449 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v391))[last(&v417)] as u32));
																								v455 = bsl_r(v417, add_r(v391, splat(((v411 & 268435455u32)) as u32)), v391);
																								(v424, v425) = (v390, v455);
																								break 'b85;
																							}
																						} else {
																							(v424, v425) = (v390, v391);
																							break 'b85;
																						}
																					}
																					v426 = bic_r(v399, v122);
																					v427 = any(&v426);
																					if v427 {
																						v457 = v389.wrapping_add(1u32);
																						(v388, v389, v390, v391) = (v426, v457, v424, v425);
																						continue 'l65;
																					} else {
																						(v394, v395) = (v425, v424);
																						break 'b75;
																					}
																				} else {
																					(v394, v395) = (v391, v390);
																					break 'b75;
																				}
																			} else {
																				(v394, v395) = (v391, v390);
																				break 'b75;
																			}
																		}
																		if v124 {
																			(((v301.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v394)[last(&v123)] as u32));
																			(((v301.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v123)] as u32));
																			(((v303.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			return ;
																		} else {
																			return ;
																		}
																	}
																} else {
																	return ;
																}
															}
														} else {
															return ;
														}
													}
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `own_print`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f714ea178c1b0e7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = iad1dd6d6a9152321(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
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
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f8b98b10456ed81(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let v = words2(v4); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words2(v12); let l = words2(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `clif_f17_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8f8ea042328bbd17(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i8352ca5f03c55503(cx, fp.wrapping_add(2048), v1, a0, v17, a3, 1u32);
		v19 = lo::<2, 4>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = i26812921695202d3(cx, fp.wrapping_add(2048), v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i901a19da726b1650(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v8: u64;
	let mut v10: R<4>;
	v0 = k;
	v5 = i120a3484728d1090(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	i103490caf0103824(cx, fp.wrapping_add(9728), v0, a0, v5);
	v8 = (fp as u64).wrapping_add(18432);
	core::ptr::copy((v8 as u64) as *const u8, (v6 as u64) as *mut u8, 80);
	v10 = i5057326aec86a72b(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i905bdddbafd42845(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = ifd4865cf679fb200(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			i7f2369e7e182d623(cx, fp.wrapping_add(9728), v8, a0, v5);
			v13 = fla((fp as u64).wrapping_add(18432), 80);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ia157a287e9e0b1d6(cx, fp.wrapping_add(9728), v8, splat64(a0 as u64), a1, v5, v11, splat(a2 as u32));
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `ungiven_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9083e3c5e124b7ee(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v86: R<2>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v99: R<4>;
	let mut v100: i32;
	let mut v89: R<4>;
	let mut v109: u32;
	'b5: {
		v4 = k;
		v17 = i39c3922cbd18c70b(cx, fp.wrapping_add(8192), v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 2]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = if26aeccbf7b36349(cx, fp.wrapping_add(8192), v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = ie86b9a480c4ed17b(cx, fp.wrapping_add(8192), v53, a0, a1, a2, v88);
										id97c77068fe33fd1(cx, fp.wrapping_add(8192), v53, a5, a6, v88, v89);
										if v54 {
											v109 = v88.wrapping_add(1u32);
											if v54 {
												if ((v109 < a4)) {
													v88 = v109;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v92 = ((-1i64 as i32) as u32);
						v94 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v95 = mul_r(splat(4u32 as u32), a6);
						v99 = add64(splat64(a5 as u64), add64(splat64(v94 as u64), cat_w(v95, R([vdupq_n_u32(0); 2]))));
						v100 = (v92 as i32);
						stg_u32_o((0u64.wrapping_add((v94 as u64)).wrapping_add((a5 as u64))) as *mut u8, v95, 1, v53, splat(v100 as u32));
						i9da2114bf5e6a5fc(cx, fp.wrapping_add(9728), v53, a5, a6, v100);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9154f997b73e5af4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i69392d04a6139d05(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = ib2db6f2c241a9775(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `shape_ix_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i915a509202cd109c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, 0u32);
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(splat(v34 as u32), v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, splat64((((v34 as u64)).wrapping_mul(4u64)) as u64));
						v50 = lda_u8(add64(a0, splat64(((v23.wrapping_add(8u32).wrapping_add(v34) as u64)) as u64)), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v55 = v34.wrapping_add(1u32);
							(v33, v34) = (v39, v55);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = iaaee4b2bbfd1d9a2(cx, fp.wrapping_add(0), v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i91ebd0e017566064(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>) -> R<4> {
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	v8 = eor_r(a2, a3);
	v9 = lo::<2, 4>(v8);
	v11 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v14 = orr_r(v12, R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v15 = R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
	v17 = orr_r(v15, R(core::array::from_fn(|r| vshlq_u32(v9.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = eor_r(v9, v14);
	v20 = mul_r(v18, splat(((18446744072069020081u64 as u32)) as u32));
	v21 = eor_r(v11, v17);
	v23 = mul_r(v21, splat(((18446744071661406839u64 as u32)) as u32));
	v25 = eor_r(v20, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v27 = eor_r(v23, R(core::array::from_fn(|r| vshlq_u32(v23.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v29 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v31 = eor_r(v27, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v32 = cat_w(v29, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v32);
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i920e75d1925a4ee6(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v156: R<4>;
	let mut v295: u64;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v252: R<4>;
	let mut v296: u64;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v292: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v32 = i7e2cbbd7b828cdb7(cx, fp.wrapping_add(4096), v1, a0, a2);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = id7dee3b8429bb2a3(cx, fp.wrapping_add(4096), v34, a0, a1, a2, a3);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v1, v40);
		v43 = any(&v42);
		if v43 {
			'b9: {
				v45 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v42, a0, a2);
				v48 = cne_r(and_r(v45, splat(65535u32 as u32)), splat(21u32 as u32));
				v49 = and_r(v42, v48);
				v50 = any(&v49);
				if v50 {
					sta_u32(a3, v49, a2);
					v56 = bsl_r(v49, splat(4u32 as u32), v41);
					v57 = orr_r(v40, v49);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v40, v41);
					break 'b9;
				}
			}
			v62 = bic_r(v42, v60);
			v63 = any(&v62);
			if v63 {
				v65 = add64(a0, splat64(8u64 as u64));
				v66 = lda_u64(v65, v62);
				v67 = add64(a0, splat64(40u64 as u64));
				v68 = lda_u64(v65, v62);
				v69 = ifb73ca8896a8b95f(cx, fp.wrapping_add(5120), v62, v66, v67, v68, a2);
				(v72, v73, v74, v75) = (v62, v69, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v86 = cne_r(v73, splat(4294967295u32 as u32));
							v87 = and_r(v72, v86);
							v88 = any(&v87);
							if v88 {
								v91 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v87, a0, v73);
								v96 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v74, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v75, v73), v75);
								v104 = bsl_r(v97, add_r(v74, splat(1u32 as u32)), v74);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = i1ff423f41c5c82a7(cx, fp.wrapping_add(4096), v105, a0, a2, v73);
									(v72, v73, v74, v75) = (v105, v109, v104, v102);
									continue 'l12;
								} else {
									(v78, v79) = (v104, v102);
									break 'b17;
								}
							} else {
								(v78, v79) = (v74, v75);
								break 'b17;
							}
						} else {
							(v78, v79) = (v74, v75);
							break 'b17;
						}
					}
					'b22: {
						v81 = cne_r(v78, splat(1u32 as u32));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(a3, v82, a2);
							v113 = bsl_r(v82, splat(5u32 as u32), v61);
							v114 = orr_r(v60, v82);
							(v117, v118) = (v114, v113);
							break 'b22;
						} else {
							(v117, v118) = (v60, v61);
							break 'b22;
						}
					}
					v119 = bic_r(v62, v117);
					v120 = any(&v119);
					if v120 {
						'b27: {
							v122 = i9eb2a3bd68edfeaa(cx, fp.wrapping_add(4096), v119, a0, v79, 29u32);
							v124 = cne_r(v122, splat(4294967295u32 as u32));
							v125 = and_r(v119, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, v79);
								v130 = bsl_r(v125, splat(6u32 as u32), v118);
								v131 = orr_r(v117, v125);
								(v134, v135) = (v131, v130);
								break 'b27;
							} else {
								(v134, v135) = (v117, v118);
								break 'b27;
							}
						}
						v136 = bic_r(v119, v134);
						v137 = any(&v136);
						if v137 {
							'b32: {
								v139 = i9eb2a3bd68edfeaa(cx, fp.wrapping_add(4096), v136, a0, a2, 28u32);
								v141 = cne_r(v139, splat(4294967295u32 as u32));
								v142 = and_r(v136, v141);
								v143 = any(&v142);
								if v143 {
									sta_u32(a3, v142, a2);
									v147 = bsl_r(v142, splat(7u32 as u32), v135);
									v148 = orr_r(v134, v142);
									(v151, v152) = (v148, v147);
									break 'b32;
								} else {
									(v151, v152) = (v134, v135);
									break 'b32;
								}
							}
							v153 = bic_r(v136, v151);
							v154 = any(&v153);
							if v154 {
								v156 = fla((fp as u64).wrapping_add(1792), 4);
								v295 = (fp as u64).wrapping_add(1792);
								v157 = ib2119cbb68198821(cx, fp.wrapping_add(4096), v153, a0, v79, v295, a3);
								v159 = cne_r(v157, splat(4294967295u32 as u32));
								v160 = and_r(v153, v159);
								v161 = bsl_r(v160, v157, v152);
								v162 = orr_r(v151, v160);
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									'b39: {
										v168 = lda_u64(add64(a0, splat64(176u64 as u64)), v163);
										v169 = cat_w(a2, R([vdupq_n_u32(0); 2]));
										v170 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
										ie3d48178801e5806(cx, fp.wrapping_add(4096), v163, a1, 0u32, v168, v169, v170, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v172 = i9eb2a3bd68edfeaa(cx, fp.wrapping_add(4096), v163, a0, v79, 30u32);
										v174 = cne_r(v172, splat(4294967295u32 as u32));
										v175 = and_r(v163, v174);
										v176 = any(&v175);
										if v176 {
											v179 = i22d021a11d01f520(cx, fp.wrapping_add(4096), v175, a0, a1, a2, splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v172, a3);
											v181 = cne_r(v179, splat(4294967295u32 as u32));
											v182 = and_r(v175, v181);
											v183 = bsl_r(v182, v179, v161);
											v184 = orr_r(v162, v182);
											(v187, v188) = (v184, v183);
											break 'b39;
										} else {
											(v187, v188) = (v162, v161);
											break 'b39;
										}
									}
									v189 = bic_r(v163, v187);
									v190 = any(&v189);
									if v190 {
										v192 = i9eb2a3bd68edfeaa(cx, fp.wrapping_add(4096), v189, a0, a2, 27u32);
										v194 = ceq_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v189, v194);
										v196 = bsl_r(v195, splat(4294967295u32 as u32), v188);
										v197 = orr_r(v187, v195);
										v198 = bic_r(v189, v197);
										v199 = any(&v198);
										if v199 {
											'b46: {
												v202 = i5333a261a3b94b12(cx, fp.wrapping_add(5120), v198, a0, v192);
												v205 = cne_r(and_r(v202, splat(65535u32 as u32)), splat(23u32 as u32));
												v206 = and_r(v198, v205);
												v207 = any(&v206);
												if v207 {
													sta_u32(a3, v206, v192);
													v211 = bsl_r(v206, splat(8u32 as u32), v196);
													v212 = orr_r(v197, v206);
													(v215, v216) = (v212, v211);
													break 'b46;
												} else {
													(v215, v216) = (v197, v196);
													break 'b46;
												}
											}
											v217 = bic_r(v198, v215);
											v218 = any(&v217);
											if v218 {
												v220 = lda_u64(v65, v217);
												v221 = lda_u64(v65, v217);
												v222 = ifb73ca8896a8b95f(cx, fp.wrapping_add(5120), v217, v220, v67, v221, v192);
												(v225, v226, v227, v228, v229) = (v217, v222, v215, splat((0i64 as i32) as u32), v216);
												'l49: loop {
													'b54: {
														v230 = any(&v225);
														if v230 {
															v238 = cne_r(v226, splat(4294967295u32 as u32));
															v239 = and_r(v225, v238);
															v240 = any(&v239);
															if v240 {
																'b59: {
																	v243 = ifc06e1ae9b5982a0(cx, fp.wrapping_add(4096), v239, a0, v226);
																	v245 = ceq_r(v243, R([vdupq_n_u32(0); 2]));
																	v246 = and_r(v239, v245);
																	v247 = bic_r(v239, v246);
																	v248 = bic_r(v247, v227);
																	v249 = any(&v248);
																	if v249 {
																		v252 = fla((fp as u64).wrapping_add(3072), 4);
																		v296 = (fp as u64).wrapping_add(3072);
																		v253 = i375cf914acc1a078(cx, fp.wrapping_add(4096), v248, a0, a1, a2, v228, splat((-1i64 as i32) as u32), v226, v296, a3);
																		v255 = cne_r(v253, splat(4294967295u32 as u32));
																		v256 = and_r(v248, v255);
																		v257 = bsl_r(v256, v253, v229);
																		v258 = orr_r(v227, v256);
																		v259 = bic_r(v248, v258);
																		v260 = any(&v259);
																		if v260 {
																			'b64: {
																				v269 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r))));
																				v271 = cne_r(v269, splat(4294967295u32 as u32));
																				v272 = and_r(v259, v271);
																				v273 = any(&v272);
																				if v273 {
																					v276 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r))));
																					v277 = i7c20f523dd47d827(cx, fp.wrapping_add(4096), v272, a0, a1, a2, v228, v276, a3);
																					v279 = cne_r(v277, splat(4294967295u32 as u32));
																					v280 = and_r(v272, v279);
																					v281 = bsl_r(v280, v277, v257);
																					v282 = orr_r(v258, v280);
																					(v285, v286) = (v282, v281);
																					break 'b64;
																				} else {
																					(v285, v286) = (v258, v257);
																					break 'b64;
																				}
																			}
																			v287 = bic_r(v259, v246);
																			v288 = bic_r(v287, v285);
																			v290 = bsl_r(v288, add_r(v228, splat((1i64 as i32) as u32)), v228);
																			(v263, v264, v265) = (v285, v290, v286);
																			break 'b59;
																		} else {
																			(v263, v264, v265) = (v258, v228, v257);
																			break 'b59;
																		}
																	} else {
																		(v263, v264, v265) = (v227, v228, v229);
																		break 'b59;
																	}
																}
																v266 = bic_r(v239, v263);
																v267 = any(&v266);
																if v267 {
																	v292 = i1ff423f41c5c82a7(cx, fp.wrapping_add(4096), v266, a0, v192, v226);
																	(v225, v226, v227, v228, v229) = (v266, v292, v263, v264, v265);
																	continue 'l49;
																} else {
																	(v232, v233) = (v263, v265);
																	break 'b54;
																}
															} else {
																(v232, v233) = (v227, v229);
																break 'b54;
															}
														} else {
															(v232, v233) = (v227, v229);
															break 'b54;
														}
													}
													v234 = bic_r(v217, v232);
													v235 = bsl_r(v234, splat(4294967295u32 as u32), v233);
													v53 = v235;
													break 'b8;
												}
											} else {
												v53 = v216;
												break 'b8;
											}
										} else {
											v53 = v196;
											break 'b8;
										}
									} else {
										v53 = v188;
										break 'b8;
									}
								} else {
									v53 = v161;
									break 'b8;
								}
							} else {
								v53 = v152;
								break 'b8;
							}
						} else {
							v53 = v135;
							break 'b8;
						}
					} else {
						v53 = v118;
						break 'b8;
					}
				}
			} else {
				v53 = v61;
				break 'b8;
			}
		} else {
			v53 = v41;
			break 'b8;
		}
	}
	return v53;
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i920ed6b2c97e4ebe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `consolidate_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i921b192d35deb6f9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v82: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<2>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: u32;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: R<4>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v122: R<2>;
	let mut v152: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v170: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: bool;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: bool;
	let mut v211: bool;
	let mut v208: u32;
	let mut v209: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: u32;
	let mut v222: bool;
	let mut v229: bool;
	let mut v226: u32;
	let mut v227: bool;
	let mut v232: R<4>;
	let mut v234: R<4>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(77312), v7);
	v59 = (fp as u64).wrapping_add(94208);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ic2c17aa8155b9af3(cx, fp.wrapping_add(77312), v7, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ib9bd12cf59c960a7(cx, fp.wrapping_add(77312), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words2(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			'b16: {
				v125 = fla((fp as u64).wrapping_add(20992), 216);
				v126 = fla((fp as u64).wrapping_add(27904), 216);
				i32d713b5d5dc8157(cx, fp.wrapping_add(77312), v7, v56, v70, v73, true);
				v128 = fla((fp as u64).wrapping_add(97280), 216);
				cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(97280), &v7, 216);
				cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
				v132 = ld_u64(((fp as u64).wrapping_add(27904).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = fla((fp as u64).wrapping_add(34816), 64);
				v136 = v70.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(77312), v7, v56, v137);
				v139 = fla((fp as u64).wrapping_add(36864), 64);
				i509e0dfa102905f4(cx, fp.wrapping_add(77312), v7, v138, v134);
				v141 = fla((fp as u64).wrapping_add(80384), 64);
				cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(80384), &v7, 64);
				cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
				v144 = (((v136 as u64)) as *const u32).read_unaligned();
				v145 = if4efe24dd03617c6(cx, fp.wrapping_add(77312), v7, v56, v144);
				i3d4d1e258ba34cf6(cx, fp.wrapping_add(77312), v7, v135, a30, a31, a27);
				v147 = cne_r(a30, splat(0u32 as u32));
				v148 = v147;
				v149 = bic_r(v7, v148);
				v150 = any(&v149);
				if v150 {
					v152 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v149, 64);
					v154 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					v155 = (((fp as u64).wrapping_add(77312).wrapping_add(first(&v149) as u64 * 64)) as *const u64).read_unaligned();
					v157 = (((v155.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v159 = bsl_r(v149, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), v147);
					v162 = v159;
					break 'b16;
				} else {
					v162 = v147;
					break 'b16;
				}
			}
			v163 = v162;
			v164 = and_r(v7, v163);
			v165 = bic_r(v7, v164);
			v166 = any(&v165);
			if v166 {
				v169 = (((v70.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v170 = if4efe24dd03617c6(cx, fp.wrapping_add(77312), v165, v56, v169);
				v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v173 = v145.wrapping_add(432u64);
				v174 = (((fp as u64).wrapping_add(27904).wrapping_add(192u64).wrapping_add(first(&v165) as u64 * 216)) as *const u64).read_unaligned();
				v175 = ic13a94babfc83ec0(cx, fp.wrapping_add(77312), v165, v174, v170, v172, v173);
				if ((!v175)) {
					v179 = fla((fp as u64).wrapping_add(77312), 64);
					cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
					v181 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v181, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v165); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					return ;
				} else {
					if v166 {
						'b25: {
							v186 = fla((fp as u64).wrapping_add(39168), 104);
							v188 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v189 = if4efe24dd03617c6(cx, fp.wrapping_add(77312), v165, v56, v188);
							v190 = fla((fp as u64).wrapping_add(77312), 64);
							cpyb((fp as u64).wrapping_add(77312), (fp as u64).wrapping_add(34816), &v165, 64);
							v192 = ld_u64(((fp as u64).wrapping_add(77312)) as *const u8, iota(0), 64);
							v194 = lda_u32_o(add64(v192, splat64(4u64 as u64)), v165);
							v195 = fla((fp as u64).wrapping_add(42496), 104);
							i30864e0b8dc6cca7(cx, fp.wrapping_add(77312), v165, splat64(v189 as u64), v125, v194);
							v197 = fla((fp as u64).wrapping_add(103424), 104);
							cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(103424), &v165, 104);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v165, 104);
							i6069c9a879f2a225(cx, fp.wrapping_add(77312), v165, v125, v135, v145, v186, 3u32, v81);
							v201 = v81.wrapping_add(360u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = (v202 != 0u32);
							if v203 {
								v211 = v203;
								break 'b25;
							} else {
								v208 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v209 = (v208 != 0u32);
								v211 = v209;
								break 'b25;
							}
						}
						'b28: {
							if ((!v211)) {
								v214 = fla((fp as u64).wrapping_add(45824), 480);
								i51d556031f868e64(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
								v216 = fla((fp as u64).wrapping_add(114688), 480);
								cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(114688), &v165, 480);
								id9b2664340dd6575(cx, fp.wrapping_add(77312), v165, v145, v214, v81);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v221 = (((v201 as u64)) as *const u32).read_unaligned();
							v222 = (v221 != 0u32);
							if v222 {
								v229 = v222;
								break 'b31;
							} else {
								v226 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v227 = (v226 != 0u32);
								v229 = v227;
								break 'b31;
							}
						}
						if ((!v229)) {
							v232 = fla((fp as u64).wrapping_add(61184), 480);
							i51d556031f868e64(cx, fp.wrapping_add(77312), v165, v125, splat64(v145 as u64));
							v234 = fla((fp as u64).wrapping_add(114688), 480);
							cpyb((fp as u64).wrapping_add(61184), (fp as u64).wrapping_add(114688), &v165, 480);
							if6be9fe97e20ef77(cx, fp.wrapping_add(77312), v165, v125, v145, v232, v81);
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

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i924080ec9cc6f5c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v186: R<2>;
	let mut v222: R<2>;
	let mut v223: u32;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v224: bool;
	let mut v190: R<4>;
	let mut v192: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v301: R<4>;
	let mut v303: R<2>;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<4>;
	let mut v320: R<2>;
	let mut v182: u32;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: R<2>;
	let mut v298: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v18) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v18, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i8ea419be37cf4dc6(cx, fp.wrapping_add(4608), v18, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		(v56, v57, v58, v59) = (v18, v52, splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v62 = add64(v48, mul64(cat_w(v57, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v63 = { let a = l64(v62); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v56); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v56, v65);
				v67 = any(&v66);
				if v67 {
					v70 = { let a = l64(v62); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v66); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v71 = bsl_r(v66, v70, v63);
					v73 = ceq_r(v71, splat(0u32 as u32));
					v74 = and_r(v66, v73);
					v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v58);
					v76 = orr_r(v59, v74);
					v77 = bic_r(v66, v76);
					v79 = ceq_r(v71, splat(4294967295u32 as u32));
					v80 = and_r(v77, v79);
					(v83, v84, v85, v86) = (v76, v80, v71, v75);
					break 'b6;
				} else {
					(v83, v84, v85, v86) = (v59, v22, v63, v58);
					break 'b6;
				}
			}
			'b9: {
				v87 = bic_r(v56, v83);
				v88 = bic_r(v87, v84);
				v89 = any(&v88);
				if v89 {
					v92 = ieccefceea7b07078(cx, fp.wrapping_add(4608), v88, a0, sub_r(v85, splat(1u32 as u32)), a1);
					v93 = v92;
					v94 = and_r(v88, v93);
					v95 = orr_r(v83, v94);
					v96 = bic_r(v88, v95);
					v97 = bic_r(v96, v84);
					v100 = bsl_r(v97, and_r(add_r(v57, splat(1u32 as u32)), v50), v57);
					(v103, v104) = (v95, v100);
					break 'b9;
				} else {
					(v103, v104) = (v83, v57);
					break 'b9;
				}
			}
			v105 = bic_r(v56, v103);
			v106 = any(&v105);
			if v106 {
				(v56, v57, v58, v59) = (v105, v104, v86, v103);
				continue 'l3;
			} else {
				'b15: {
					v110 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v112 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32_o(add64(a0, add64(v110, v112)), v18, v104);
					v117 = v86;
					v118 = and_r(v18, v117);
					v119 = any(&v118);
					if v119 {
						v122 = lda_u32(add64(a0, splat64(344u64 as u64)), v118);
						(v130, v131) = (v118, 0u32);
						'l14: loop {
							v132 = any(&v130);
							if v132 {
								v135 = clt_r(splat(v131 as u32), v122);
								v136 = and_r(v130, v135);
								v137 = any(&v136);
								if v137 {
									'b30: {
										v144 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v131)) as u64)) as u64)), v136);
										v146 = eq64(v144, splat64(0u64 as u64));
										v147 = and_r(v136, v146);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = v144;
											v153 = add64(a0, v152);
											v154 = ic8c47fa31c466659(cx, fp.wrapping_add(4608), v148, a0, a1, splat(v131 as u32));
											v164 = add64(v153, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v154, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v166 = { let a = l64(v164); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v148); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v167 = v152;
											sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v167, mul64(splat64(4u64 as u64), add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v112)), v148, v166);
											break 'b30;
										} else {
											break 'b30;
										}
									}
									if v137 {
										v182 = v131.wrapping_add(1u32);
										(v130, v131) = (v136, v182);
										continue 'l14;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				}
				'b23: {
					v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v127 = and_r(v18, v126);
					v128 = any(&v127);
					if v128 {
						v186 = lda_u32(add64(a0, splat64(344u64 as u64)), v127);
						(v222, v223) = (v127, 0u32);
						'l22: loop {
							v224 = any(&v222);
							if v224 {
								v227 = clt_r(splat(v223 as u32), v186);
								v228 = and_r(v222, v227);
								v229 = any(&v228);
								if v229 {
									'b38: {
										v232 = ic8c47fa31c466659(cx, fp.wrapping_add(4608), v228, a0, a1, splat(v223 as u32));
										v233 = v232;
										v237 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v223) as u64)) as u64)), v228);
										v239 = ceq_r(v237, splat(1u32 as u32));
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										v243 = v239;
										v244 = bic_r(v228, v243);
										v245 = lo::<2, 4>(v242);
										v249 = bsl_r(v244, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v245);
										v252 = bsl_r(v244, splat(0u32 as u32), (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))));
										v253 = add64(a0, splat64(776u64 as u64));
										v256 = add64(v253, splat64(((16u32.wrapping_mul(v223) as u64)) as u64));
										v257 = { let a = l64(v256); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v259 = clt_r(v249, v257);
										v260 = and_r(v228, v259);
										v261 = any(&v260);
										if v261 {
											{ let a = l64(v256); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v260); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v267 = add64(v256, splat64(4u64 as u64));
										v268 = { let a = l64(v267); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = cgt_r(v249, v268);
										v271 = and_r(v228, v270);
										v272 = any(&v271);
										if v272 {
											{ let a = l64(v267); let xs = words2(v249); let ys = [0; 8]; let b = bits(&v271); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v277 = add64(v256, splat64(8u64 as u64));
										v278 = { let a = l64(v277); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = clt_r(v252, v278);
										v281 = and_r(v228, v280);
										v282 = any(&v281);
										if v282 {
											{ let a = l64(v277); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v281); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v287 = add64(v256, splat64(12u64 as u64));
										v288 = { let a = l64(v287); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v228); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v290 = cgt_r(v252, v288);
										v291 = and_r(v228, v290);
										v292 = any(&v291);
										if v292 {
											{ let a = l64(v287); let xs = words2(v252); let ys = [0; 8]; let b = bits(&v291); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v229 {
										v298 = v223.wrapping_add(1u32);
										(v222, v223) = (v228, v298);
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
				'b33: {
					v190 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v192 = add64(a0, v190);
					v195 = add64(v192, mul64(cat_w(v104, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v197 = { let a = l64(v195); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v200 = v197;
					v201 = ceq_r(v200, splat((0i64 as i32) as u32));
					v204 = and_r(v201, cne_r(a2, splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v206 = bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v207 = cne_r(v200, splat((0i64 as i32) as u32));
					v211 = and_r(v207, ceq_r(add_r(v200, a2), splat((0i64 as i32) as u32)));
					v212 = bic_r(v18, v211);
					v216 = sub_r(v206, bsl_r(v212, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v218 = cne_r(v216, splat((0i64 as i32) as u32));
					v219 = and_r(v18, v218);
					v220 = any(&v219);
					if v220 {
						v301 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v301); let xs = words2(v216); let ys = [0; 8]; let b = bits(&v219); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v307 = mul64(v44, sx64(a2));
				v308 = add64(a0, splat64(636u64 as u64));
				v309 = lo::<2, 4>(v307);
				v310 = { let a = l64(v308); let xs = words2(v309); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v313 = clt_r(add_r(v310, v309), v310);
				v314 = bic_r(v18, v313);
				v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
				v316 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v316); let xs = words2(add_r((lo::<2, 4>(shr64(v307, (32u64 as u32) % 64))), v315)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		ia670c5e0693b20f1(cx, fp.wrapping_add(0), v18, v38, a1, a2);
		return ;
	}
}

/// `atoms_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9262d199f4b5475c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32_o(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32_o(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32_o(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32_o(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 2]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<2, 4>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 2]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i2a590d1e149e79bf(cx, fp.wrapping_add(4096), v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `by_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i927d7fba6d0266ca(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i43a38651d2516e75(cx, fp.wrapping_add(5120), v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i43a38651d2516e75(cx, fp.wrapping_add(5120), v16, v10, a2, v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

