//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0a5626d967471624(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v142 = i1da923bc79774adb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b259d24b1982432(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v8: R<2>;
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
	let mut v125: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<4>;
	let mut v220: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v227: R<4>;
	let mut v229: u64;
	let mut v267: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v296: u64;
	let mut v297: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v302: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v313: R<2>;
	let mut v318: u32;
	let mut v319: u64;
	let mut v321: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(32256), v8);
	v67 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ic2c17aa8155b9af3(cx, fp.wrapping_add(32256), v8, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ib9bd12cf59c960a7(cx, fp.wrapping_add(32256), v8, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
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
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v8, v111);
			v113 = bic_r(v8, v112);
			v114 = any(&v113);
			if v114 {
				v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v118 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v113, v64, v117);
				v120 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v113, v64, v120);
				v123 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = ib9fddb7c24b26eba(cx, fp.wrapping_add(32256), v113, v118, v121, v104, v123, v125);
				v127 = mul_r(splat(8u32 as u32), v104);
				v130 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(3u32 as u32))));
				v133 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v130), 1);
				v134 = ceq_r(v126, splat(4294967295u32 as u32));
				v137 = orr_r(v134, ceq_r(v133, splat(268435455u32 as u32)));
				v138 = and_r(v113, v137);
				v139 = orr_r(v112, v138);
				v140 = bic_r(v113, v139);
				v141 = any(&v140);
				if v141 {
					v146 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(5u32 as u32))));
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
					v149 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v146), 1);
					v152 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(0u32 as u32))));
					v155 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v152), 1);
					v156 = mul_r(splat(8u32 as u32), v155);
					v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(2u32 as u32))));
					v162 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v159), 1);
					v165 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(1u32 as u32))));
					v168 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v140, v165), 1);
					v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v156, splat(1u32 as u32))));
					v174 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v140, v171), 1);
					v175 = cne_r(v149, splat(6u32 as u32));
					v176 = ceq_r(v149, splat(6u32 as u32));
					v177 = ceq_r(v149, splat(7u32 as u32));
					v178 = orr_r(v176, v177);
					v179 = v177;
					v180 = and_r(v140, v179);
					v181 = bic_r(v140, v179);
					v184 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(6u32 as u32))));
					v187 = ldg_u32_o(base_on(&v180, 0u64.wrapping_add((v121 as u64))), ix_on(v180, v184), 1);
					v188 = bsl_r(v181, v133, v187);
					v190 = ceq_r(v188, splat(268435455u32 as u32));
					v191 = and_r(v140, v190);
					v192 = orr_r(v139, v191);
					v193 = bic_r(v140, v192);
					v194 = any(&v193);
					if v194 {
						v197 = add_r(splat(2u32 as u32), v126);
						v201 = ldg_u32_o((0u64.wrapping_add((v78 as u64))) as *const u8, ix_on(v193, v197), 4);
						v202 = i84933b8803f657d7(cx, fp.wrapping_add(32256), v193, v64, v201);
						(v205, v206) = (v193, 0u32);
						'l14: loop {
							'b19: {
								v207 = any(&v205);
								if v207 {
									v214 = clt_r(splat(v206 as u32), v174);
									v215 = and_r(v205, v214);
									v216 = any(&v215);
									if v216 {
										'b24: {
											v219 = i011cc4263e6823f4(cx, fp.wrapping_add(32256), v215, v64, v162, v168, v206);
											v220 = v206.wrapping_add(1u32);
											v222 = clt_r(splat(v220 as u32), v174);
											v223 = and_r(v215, v222);
											v224 = any(&v223);
											if v224 {
												v227 = fla((fp as u64).wrapping_add(23808), 128);
												v229 = ((v206 as u64)).wrapping_mul(8u64);
												stj_u64(v223, v219, |j| (((fp as u64).wrapping_add(23808).wrapping_add((v229 as u64))).wrapping_add(j as u64 * 128)) as *mut u8);
												break 'b24;
											} else {
												break 'b24;
											}
										}
										'b30: {
											v234 = v175;
											v235 = and_r(v215, v234);
											v236 = any(&v235);
											if v236 {
												i113db805c5cf9535(cx, fp.wrapping_add(32256), v235, v202, v133, splat(v206 as u32), v219);
												break 'b30;
											} else {
												break 'b30;
											}
										}
										'b36: {
											v241 = v178;
											v242 = and_r(v215, v241);
											v243 = any(&v242);
											if v243 {
												v246 = ceq_r(splat(v220 as u32), v174);
												v247 = and_r(v242, v246);
												v248 = bic_r(v242, v246);
												v251 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v127, splat(2u32 as u32))));
												v254 = ld_u32(base_on(&v247, 0u64.wrapping_add((v121 as u64))), ix_on(v247, v251), 1);
												i113db805c5cf9535(cx, fp.wrapping_add(32256), v242, v202, v188, splat(v206 as u32), bsl_w(v248, v219, cat_w(sub_r(splat(4294967295u32 as u32), v254), R([vdupq_n_u32(0); 2]))));
												break 'b36;
											} else {
												break 'b36;
											}
										}
										v261 = bic_r(v215, v192);
										v262 = any(&v261);
										if v262 {
											(v205, v206) = (v261, v220);
											continue 'l14;
										} else {
											break 'b19;
										}
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
							'b25: {
								v209 = v175;
								v210 = and_r(v193, v209);
								v211 = any(&v210);
								if v211 {
									v267 = lda_u64(add64(v202, splat64(600u64 as u64)), v210);
									sta_u32_o(add64(v202, add64(v267, cat_w(mul_r(splat(4u32 as u32), v133), R([vdupq_n_u32(0); 2])))), v210, splat((-1i64 as i32) as u32));
									icbfc02aa0522c1b3(cx, fp.wrapping_add(33792), v210, v202, v133, splat((-1i64 as i32) as u32));
									break 'b25;
								} else {
									break 'b25;
								}
							}
							'b31: {
								v277 = v178;
								v278 = and_r(v193, v277);
								v279 = any(&v278);
								if v279 {
									v282 = lda_u64(add64(v202, splat64(600u64 as u64)), v278);
									sta_u32_o(add64(v202, add64(v282, cat_w(mul_r(splat(4u32 as u32), v188), R([vdupq_n_u32(0); 2])))), v278, splat((1i64 as i32) as u32));
									icbfc02aa0522c1b3(cx, fp.wrapping_add(33792), v278, v202, v188, splat((1i64 as i32) as u32));
									break 'b31;
								} else {
									break 'b31;
								}
							}
							if ((v125 != 4u32)) {
								return ;
							} else {
								if v194 {
									v296 = (fp as u64).wrapping_add(27904);
									v297 = v78.wrapping_add(40u64);
									v298 = (((v297 as u64)) as *const u32).read_unaligned();
									v299 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v193, v64, v298);
									v300 = (fp as u64).wrapping_add(29696);
									ib4e65cb38e3db20f(cx, fp.wrapping_add(32256), v193, v78, v121, v299, 2u32, v123, v125, 0u64);
									v302 = (fp as u64).wrapping_add(35840);
									core::ptr::copy((v302 as u64) as *const u8, (v300 as u64) as *mut u8, 56);
									core::ptr::copy((v300 as u64) as *const u8, (v296 as u64) as *mut u8, 56);
									v305 = (((v297 as u64)) as *const u32).read_unaligned();
									v306 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v193, v64, v305);
									v307 = fla((fp as u64).wrapping_add(23808), 128);
									v308 = sub_r(v174, splat(1u32 as u32));
									v309 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v126.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))); r += 1; } R(_o) };
									i77f75097ff117161(cx, fp.wrapping_add(32256), v193, splat64(v64 as u64), splat64(v118 as u64), splat64(v296 as u64), splat64(v306 as u64), v126, v307, v308, splat(if true { u32::MAX } else { 0 }), orr_r(v309, add_r(v188, splat(1u32 as u32))));
									v313 = bic_r(v193, v277);
									{ let i = words2(v146); stj_u32(v193, bsl_r(v313, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v279 {
										v318 = (((v297 as u64)) as *const u32).read_unaligned();
										v319 = if4efe24dd03617c6(cx, fp.wrapping_add(32256), v278, v64, v318);
										v321 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										iefd843aadabf15bd(cx, fp.wrapping_add(32256), v278, splat64(v319 as u64), splat(v321 as u32), v126, v202, v188);
										return ;
									} else {
										return ;
									}
								} else {
									return ;
								}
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
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b2de4ef114f6caa(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i619b592873e28e85(cx, fp.wrapping_add(0), v3, v12, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b33a029b1804984(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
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
	v10 = iaa91dd1641fdc468(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b653c8eca49fcf0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v48: u32;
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
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v122: R<2>;
	let mut v144: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v146: R<2>;
	let mut v156: R<2>;
	let mut v159: R<4>;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v147: u32;
	let mut v166: R<2>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v194: R<2>;
	let mut v197: R<4>;
	let mut v198: u32;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<2>;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(191488), v7);
	v59 = (fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ic2c17aa8155b9af3(cx, fp.wrapping_add(191488), v7, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ib9bd12cf59c960a7(cx, fp.wrapping_add(191488), v7, v62);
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
			v125 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = if4efe24dd03617c6(cx, fp.wrapping_add(191488), v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = if4efe24dd03617c6(cx, fp.wrapping_add(191488), v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((fp as u64).wrapping_add(22016), 5200);
			v136 = ibb7e2dd3ce8481c8(cx, fp.wrapping_add(191488), v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words2(v136)[first(&v151) & 7] as u32);
							v161 = i94a503c4be696ddc(cx, fp.wrapping_add(191488), v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v166 = add_r(v142, splat(a31 as u32));
								(v141, v142, v143) = (v151, v166, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = i61bcfa55701745d2(cx, fp.wrapping_add(191488), v7, v146, a30, a31, a27);
					if v86 {
						v169 = a28.wrapping_add(0u64);
						v170 = i2e1f70c4a9369532(cx, fp.wrapping_add(191488), v85, v132, v147);
						(((v169 as u64)) as *mut u32).write_unaligned(v170);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v176 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v176 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v139)) {
						(v182, v183) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v184 = add_r(splat(v182 as u32), a30);
								v186 = clt_r(v184, splat(v139 as u32));
								v187 = and_r(v7, v186);
								v188 = bic_r(v7, v186);
								v189 = any(&v187);
								if v189 {
									v194 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v197 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v187, v194), 1);
									v198 = (words2(v136)[first(&v187) & 7] as u32);
									v199 = i94a503c4be696ddc(cx, fp.wrapping_add(191488), v187, v135, v198, v197, 0u64, splat(0u32 as u32), (0i64 as i32));
									v202 = v199;
									break 'b32;
								} else {
									v202 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v203 = bsl_r(v188, splat(0u32 as u32), v202);
								v204 = fla((fp as u64).wrapping_add(190464), 8);
								v205 = fla((fp as u64).wrapping_add(190720), 8);
								ibacf1d2b5ce49682(cx, fp.wrapping_add(191488), v7, v203, a30, a31, a27);
								v207 = fla((fp as u64).wrapping_add(194560), 8);
								cpyb((fp as u64).wrapping_add(190720), (fp as u64).wrapping_add(194560), &v7, 8);
								cpyb((fp as u64).wrapping_add(190464), (fp as u64).wrapping_add(190720), &v7, 8);
								v211 = cne_r(v203, splat(0u32 as u32));
								v212 = and_r(v7, v211);
								v213 = any(&v212);
								if v213 {
									v216 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v219 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v212, v216), 1);
									v220 = add_r(splat(v176 as u32), v183);
									v221 = ld_u32(((fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v220, v221);
									v223 = (fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words2(v136)[first(&v212) & 7] as u32);
									v227 = i94a503c4be696ddc(cx, fp.wrapping_add(191488), v212, v135, v226, v219, v132, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v183, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v182.wrapping_add(a31);
								if v233 {
									if ((v235 < v139)) {
										(v182, v183) = (v235, v232);
										continue 'l29;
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
}

/// `plan_order_patterns_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0b7e6844630516fb(cx: Cx) {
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
	id73740372a16075f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0bc4a77c121bd518(cx: Cx) {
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
	ieb108375937c8b2c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c2b0ca9b5068e7c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i9d6ae28b94ead122(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `drop_parts_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0c3a661cea3c3748(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = if4efe24dd03617c6(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `sk_label_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ca0d278053a0189(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			idce66b52e9551d2e(cx, fp.wrapping_add(1536), v2, a0);
			v17 = i21ecbe912dbc3c6c(cx, fp.wrapping_add(1536), v2, a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `kill_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0ccfeb07139e7510(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v91: R<2>;
	let mut v76: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v94 = fla((fp as u64).wrapping_add(0), 4);
	v95 = (fp as u64).wrapping_add(0);
	v97 = add64(v94, splat64(a0.wrapping_sub(v95) as u64));
	v11 = mul_r(a4, splat(16u32 as u32));
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v11); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v11);
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), a4);
	v20 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), v11);
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, v11), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), a4);
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, a4), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v81 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v76)), R([vdupq_n_u32(0); 2]))), v71);
											v82 = i856302135ea75b30(cx, fp.wrapping_add(5120), v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v91 = add_r(v31, a4);
						(v30, v31, v32) = (v39, v91, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `sk_group_steps`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0cf3d4f81c16157d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5: R<2>, a6: u32, a7: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v54: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v117: R<2>;
	let mut v86: R<2>;
	let mut v77: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<4>;
	let mut v96: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v145: u32;
	let mut v112: R<4>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((fp as u64).wrapping_add(3072), 4);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((fp as u64).wrapping_add(3328), 4);
					i9e8177dcdca4cef4(cx, fp.wrapping_add(5120), v3, v36, a5, a6, a7);
					v39 = fla((fp as u64).wrapping_add(8704), 4);
					cpyw((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(8704), &v3, 8);
					cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(3328), &v3, 8);
					v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 2]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((fp as u64).wrapping_add(4096), 8);
					ibacf1d2b5ce49682(cx, fp.wrapping_add(5120), v3, v63, a5, a6, a7);
					v66 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v119, a2, v124, cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2])));
						v129 = idaca70592dabdca0(cx, fp.wrapping_add(5120), v119, a2, v127, cat_w(v30, R([vdupq_n_u32(0); 2])));
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((fp as u64).wrapping_add(3200), 4);
				v136 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d0d6d6a4512d31c(cx: Cx) {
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
	i832f1c9186afd4d6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_counted`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d162356438211de(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v43: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v18 = 2784u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v7, false, v16);
					'l9: loop {
						'b13: {
							v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v41, v42, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v41, v42, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v41, v2);
										(v60, v61, v62) = (v111, v42, false);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v41, true, v43);
											break 'b16;
										} else {
											(v60, v61, v62) = (v41, v42, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v60, v61, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v61, v62);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v61, v62);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v61, v62);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v16);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d1d4701ba34b21f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = ic07582859f682a39(cx, fp.wrapping_add(3072), v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `names_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d1df352f7bda085(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v8 = i9bdd6fbd3b168157(cx, fp.wrapping_add(6656), v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla((fp as u64).wrapping_add(768), 56);
		v11 = fla((fp as u64).wrapping_add(2560), 24);
		i2b4865742b0cc563(cx, fp.wrapping_add(5632), v0, a0, a1);
		v13 = fla((fp as u64).wrapping_add(7168), 24);
		cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(7168), &v0, 24);
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v16 = fla((fp as u64).wrapping_add(817), 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(816), 56);
		v22 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = id325041ab509f797(cx, fp.wrapping_add(5632), v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	stj_u8(v0, and_r(v33, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v35 = fla((fp as u64).wrapping_add(818), 56);
	v37 = i8f3270b04c0cee89(cx, fp.wrapping_add(5632), v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v37, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v39 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `ic_run_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d49fa43268f2ac9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i3c1decf99773ebc6(cx, fp.wrapping_add(1536), v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d5e7769447de35f(cx: Cx) {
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
	i51ca1c707eaa88fc(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d6ad3de9ef96b45(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: i64, a3: u64, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v27: i64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v40: u32;
	let mut v46: u64;
	let mut v47: i64;
	let mut v49: bool;
	let mut v54: bool;
	let mut v52: bool;
	let mut v68: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v66: u32;
	let mut v69: i64;
	'b3: {
		v1 = k;
		v17 = (a5 & 255u32);
		v19 = (a5.wrapping_shr(8u32 as u32) & 255u32);
		v21 = (a5.wrapping_shr(16u32 as u32) & 255u32);
		if ((v19 == 255u32)) {
			v27 = a2;
			break 'b3;
		} else {
			if ((v19 == 253u32)) {
				v30 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
				v31 = 4u32.wrapping_add(v17);
				v33 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v40 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v33.wrapping_mul(a4).wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v40.wrapping_add(v21))) as u64))) as u64)) as *const u64).read_unaligned();
				v47 = (v46 as i64);
				v27 = v47;
				break 'b3;
			} else {
				'b8: {
					v49 = (v19 == 6u32);
					if v49 {
						v54 = v49;
						break 'b8;
					} else {
						v52 = (v17 == 255u32);
						v54 = v52;
						break 'b8;
					}
				}
				'b11: {
					if v54 {
						v68 = 0u32;
						break 'b11;
					} else {
						v57 = 4u32.wrapping_add(v17);
						v59 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v66 = (((a3.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_mul(a4).wrapping_add(v57))) as u64))) as u64)) as *const u32).read_unaligned();
						v68 = v66;
						break 'b11;
					}
				}
				v69 = i1615288b0856f1be(cx, fp.wrapping_add(3072), v1, a0, a1, a2, v19, v68, v21);
				v27 = v69;
				break 'b3;
			}
		}
	}
	return v27;
}

/// `po_key_order`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0d9cc116513b31d0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words2(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words2(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0dfe0b04d7732745(cx: Cx) {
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
	i703f535d74675634(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e0fa2d842ede3db(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = ic5eb8dbbc324c151(cx, fp.wrapping_add(0), v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e329fd61d2998d5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v14: R<2>;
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
	let mut v116: u64;
	let mut v117: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v155: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v192: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v209: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v223: R<2>;
	let mut v229: u32;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v258: u32;
	let mut v260: R<2>;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v297: R<2>;
	let mut v303: u32;
	let mut v309: u32;
	let mut v310: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v320: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v332: u32;
	let mut v334: R<2>;
	let mut v340: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v369: u32;
	let mut v371: R<2>;
	let mut v377: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v394: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v14);
	v67 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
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
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v116 = v81.wrapping_add(20u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v117.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v124 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v125 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v124);
						v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = 320u32.wrapping_add(v127);
						v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
						v135 = v132;
						break 'b12;
					} else {
						v135 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v137 = clt_r(v104, splat(v135 as u32));
					v138 = and_r(v113, v137);
					v139 = any(&v138);
					if v139 {
						v141 = v78.wrapping_add(20u64);
						v142 = (((v141 as u64)) as *const u32).read_unaligned();
						v143 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v64, v142);
						v144 = (((v141 as u64)) as *const u32).read_unaligned();
						v145 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v138, v64, v144);
						v147 = (((v145.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v149 = add_r(splat(v147 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v149, 1, v138, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v155 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v155.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v161 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v162 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v161);
						v164 = (((v162.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v165 = 320u32.wrapping_add(v164);
						v167 = (((v162.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v169 = v165.wrapping_sub(v167).checked_div(4u32).unwrap_or(0);
						v172 = v169;
						break 'b18;
					} else {
						v172 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v174 = clt_r(v104, splat(v172 as u32));
					v175 = and_r(v113, v174);
					v176 = any(&v175);
					if v176 {
						v178 = v78.wrapping_add(24u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v175, v64, v179);
						v181 = (((v178 as u64)) as *const u32).read_unaligned();
						v182 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v175, v64, v181);
						v184 = (((v182.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v186 = add_r(splat(v184 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v180 as u64))) as *mut u8, v186, 1, v175, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v192 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v192.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v198 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v199 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v198);
						v201 = (((v199.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v202 = 320u32.wrapping_add(v201);
						v204 = (((v199.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v206 = v202.wrapping_sub(v204).checked_div(4u32).unwrap_or(0);
						v209 = v206;
						break 'b24;
					} else {
						v209 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v211 = clt_r(v104, splat(v209 as u32));
					v212 = and_r(v113, v211);
					v213 = any(&v212);
					if v213 {
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v212, v64, v216);
						v218 = (((v215 as u64)) as *const u32).read_unaligned();
						v219 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v212, v64, v218);
						v221 = (((v219.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v217 as u64))) as *mut u8, v223, 1, v212, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v229 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v229.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v235 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v236 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v235);
						v238 = (((v236.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v239 = 320u32.wrapping_add(v238);
						v241 = (((v236.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v243 = v239.wrapping_sub(v241).checked_div(4u32).unwrap_or(0);
						v246 = v243;
						break 'b30;
					} else {
						v246 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v248 = clt_r(v104, splat(v246 as u32));
					v249 = and_r(v113, v248);
					v250 = any(&v249);
					if v250 {
						v252 = v78.wrapping_add(32u64);
						v253 = (((v252 as u64)) as *const u32).read_unaligned();
						v254 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v249, v64, v253);
						v255 = (((v252 as u64)) as *const u32).read_unaligned();
						v256 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v249, v64, v255);
						v258 = (((v256.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v260 = add_r(splat(v258 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v254 as u64))) as *mut u8, v260, 1, v249, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v266 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v266.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v272 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v273 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v272);
						v275 = (((v273.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v276 = 320u32.wrapping_add(v275);
						v278 = (((v273.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v280 = v276.wrapping_sub(v278).checked_div(4u32).unwrap_or(0);
						v283 = v280;
						break 'b36;
					} else {
						v283 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v285 = clt_r(v104, splat(v283 as u32));
					v286 = and_r(v113, v285);
					v287 = any(&v286);
					if v287 {
						v289 = v78.wrapping_add(36u64);
						v290 = (((v289 as u64)) as *const u32).read_unaligned();
						v291 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v286, v64, v290);
						v292 = (((v289 as u64)) as *const u32).read_unaligned();
						v293 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v286, v64, v292);
						v295 = (((v293.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v297 = add_r(splat(v295 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v291 as u64))) as *mut u8, v297, 1, v286, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v303 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v303.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v309 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v310 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v309);
						v312 = (((v310.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v313 = 320u32.wrapping_add(v312);
						v315 = (((v310.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v317 = v313.wrapping_sub(v315).checked_div(4u32).unwrap_or(0);
						v320 = v317;
						break 'b42;
					} else {
						v320 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v322 = clt_r(v104, splat(v320 as u32));
					v323 = and_r(v113, v322);
					v324 = any(&v323);
					if v324 {
						v326 = v78.wrapping_add(40u64);
						v327 = (((v326 as u64)) as *const u32).read_unaligned();
						v328 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v323, v64, v327);
						v329 = (((v326 as u64)) as *const u32).read_unaligned();
						v330 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v323, v64, v329);
						v332 = (((v330.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v334 = add_r(splat(v332 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v328 as u64))) as *mut u8, v334, 1, v323, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v340 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v340.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v346 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v347 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v346);
						v349 = (((v347.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v350 = 320u32.wrapping_add(v349);
						v352 = (((v347.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v354 = v350.wrapping_sub(v352).checked_div(4u32).unwrap_or(0);
						v357 = v354;
						break 'b48;
					} else {
						v357 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v359 = clt_r(v104, splat(v357 as u32));
					v360 = and_r(v113, v359);
					v361 = any(&v360);
					if v361 {
						v363 = v78.wrapping_add(44u64);
						v364 = (((v363 as u64)) as *const u32).read_unaligned();
						v365 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v360, v64, v364);
						v366 = (((v363 as u64)) as *const u32).read_unaligned();
						v367 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v360, v64, v366);
						v369 = (((v367.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v371 = add_r(splat(v369 as u32), mul_r(splat(4u32 as u32), v104));
						stg_u32_o((0u64.wrapping_add((v365 as u64))) as *mut u8, v371, 1, v360, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v377 = (((v116 as u64)) as *const u32).read_unaligned();
					if ((((v377.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v383 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v384 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v113, v64, v383);
						v386 = (((v384.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v387 = 320u32.wrapping_add(v386);
						v389 = (((v384.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v391 = v387.wrapping_sub(v389).checked_div(4u32).unwrap_or(0);
						v394 = v391;
						break 'b54;
					} else {
						v394 = 0u32;
						break 'b54;
					}
				}
				v396 = clt_r(v104, splat(v394 as u32));
				v397 = and_r(v113, v396);
				v398 = any(&v397);
				if v398 {
					v400 = v78.wrapping_add(48u64);
					v401 = (((v400 as u64)) as *const u32).read_unaligned();
					v402 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v397, v64, v401);
					v403 = (((v400 as u64)) as *const u32).read_unaligned();
					v404 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v397, v64, v403);
					v406 = (((v404.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v408 = add_r(splat(v406 as u32), mul_r(splat(4u32 as u32), v104));
					stg_u32_o((0u64.wrapping_add((v402 as u64))) as *mut u8, v408, 1, v397, splat(0u32 as u32));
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

/// `merge_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0e4065b660d9963f(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v142 = i48cf6f390c99df0c(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

