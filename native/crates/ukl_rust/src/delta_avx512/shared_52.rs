//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7277fd762219efe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = id80b2c863fbb4a8d(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia72a213c970e2eeb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: i64;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: i64;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v282: u64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v269: u64;
	let mut v271: R<1>;
	let mut v276: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v265: R<1>;
	let mut v267: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ldg_u32_o(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i09cda9cee86f9e27(cx, fp.wrapping_add(3584), v61, a1, a4);
						v68 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = i97358eb3fde83e94(cx, fp.wrapping_add(2560), v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = i763f4a63bf7ae955(cx, fp.wrapping_add(2560), v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = a1.wrapping_add(8u64);
									v137 = (((v136 as u64)) as *const u64).read_unaligned();
									v138 = a1.wrapping_add(40u64);
									v139 = (((v136 as u64)) as *const u64).read_unaligned();
									v140 = i0bebc6b1df14b4a0(cx, fp.wrapping_add(4096), v132, v137, v138, v139, a4);
									v142 = ceq_r(v140, splat(4294967295u32 as u32));
									v143 = bic_r(v132, v142);
									v144 = bsl_r(v143, v140, splat(4294967295u32 as u32));
									v146 = ceq_r(v144, splat(4294967295u32 as u32));
									v147 = bic_r(v132, v146);
									v148 = ((-1i64 as i32) as i64);
									v151 = bsl_w(v132, bsl_w(v147, cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(v148 as u64)), v123);
									v152 = orr_r(v122, v132);
									(v155, v156) = (v152, v151);
									break 'b23;
								} else {
									(v155, v156) = (v122, v123);
									break 'b23;
								}
							}
							v157 = bic_r(v124, v155);
							v158 = any(&v157);
							if v158 {
								'b28: {
									v161 = and_r(v127, v58);
									v162 = and_r(v157, v161);
									v163 = any(&v162);
									if v163 {
										v166 = i09cda9cee86f9e27(cx, fp.wrapping_add(3584), v162, a1, a4);
										v172 = add_r(splat(608u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v166, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v175 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v162, v172), 1);
										v177 = bsl_w(v162, cat_w(v175, R([vdupq_n_u32(0); 1])), v156);
										v178 = orr_r(v155, v162);
										(v181, v182) = (v178, v177);
										break 'b28;
									} else {
										(v181, v182) = (v155, v156);
										break 'b28;
									}
								}
								v183 = bic_r(v157, v181);
								v184 = any(&v183);
								if v184 {
									'b35: {
										v187 = and_r(v128, v83);
										v188 = and_r(v183, v187);
										v189 = any(&v188);
										if v189 {
											'b36: {
												v192 = a1.wrapping_add(8u64);
												v193 = (((v192 as u64)) as *const u64).read_unaligned();
												v194 = a1.wrapping_add(40u64);
												v195 = (((v192 as u64)) as *const u64).read_unaligned();
												v196 = i0bebc6b1df14b4a0(cx, fp.wrapping_add(4096), v188, v193, v194, v195, a4);
												v198 = ceq_r(v196, splat(4294967295u32 as u32));
												v199 = bic_r(v188, v198);
												v200 = bsl_r(v199, v196, splat(4294967295u32 as u32));
												v202 = ceq_r(v200, splat(4294967295u32 as u32));
												v203 = bic_r(v188, v202);
												v204 = ((-1i64 as i32) as i64);
												v205 = any(&v203);
												if v205 {
													v213 = i96adb8749006fcf3(cx, fp.wrapping_add(2560), v203, a1, v200, a4);
													v214 = bsl_w(v203, v213, splat64(v204 as u64));
													v217 = v214;
													break 'b36;
												} else {
													v217 = splat64(v204 as u64);
													break 'b36;
												}
											}
											v218 = bsl_w(v188, v217, v182);
											v219 = orr_r(v181, v188);
											(v208, v209) = (v219, v218);
											break 'b35;
										} else {
											(v208, v209) = (v181, v182);
											break 'b35;
										}
									}
									v210 = bic_r(v183, v208);
									v211 = any(&v210);
									if v211 {
										'b41: {
											v223 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v224 = and_r(v210, v223);
											v225 = any(&v224);
											if v225 {
												v228 = (((v39 as u64)) as *const u64).read_unaligned();
												v230 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v233 = ldg_u32_o((0u64.wrapping_add((v228 as u64))) as *const u8, ix_on(v224, v230), 1);
												v235 = bsl_w(v224, cat_w(v233, R([vdupq_n_u32(0); 1])), v209);
												v236 = orr_r(v208, v224);
												(v239, v240) = (v236, v235);
												break 'b41;
											} else {
												(v239, v240) = (v208, v209);
												break 'b41;
											}
										}
										v241 = bic_r(v210, v239);
										v242 = any(&v241);
										if v242 {
											'b48: {
												v246 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v247 = and_r(v241, v246);
												v248 = any(&v247);
												if v248 {
													v251 = fla((fp as u64).wrapping_add(1536), 4);
													v282 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v247, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v247, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
													v253 = i1cf318bad99a2045(cx, fp.wrapping_add(2560), v247, splat64(a1 as u64), a4, v282);
													v254 = v253;
													v255 = and_r(v247, v254);
													v256 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
													v257 = bsl_w(v255, v256, v240);
													v258 = orr_r(v239, v255);
													v259 = bic_r(v247, v258);
													v260 = any(&v259);
													if v260 {
														v269 = (((v39 as u64)) as *const u64).read_unaligned();
														v271 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v276 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v269 as u64))) as *const u8, ix_on(v259, v271), 1);
														v278 = bsl_w(v259, cat_w(v276, R([vdupq_n_u32(0); 1])), v257);
														v279 = orr_r(v258, v259);
														(v263, v264) = (v279, v278);
														break 'b48;
													} else {
														(v263, v264) = (v258, v257);
														break 'b48;
													}
												} else {
													(v263, v264) = (v239, v240);
													break 'b48;
												}
											}
											v265 = bic_r(v241, v263);
											v267 = bsl_w(v265, cat_w(a4, R([vdupq_n_u32(0); 1])), v264);
											v55 = v267;
											break 'b5;
										} else {
											v55 = v240;
											break 'b5;
										}
									} else {
										v55 = v209;
										break 'b5;
									}
								} else {
									v55 = v182;
									break 'b5;
								}
							} else {
								v55 = v156;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia752838448377bc2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v7 = i2eef6f737e23c6c7(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v8 = lda_u64(a1, v3);
		v10 = lda_u32_o(add64(v8, splat64(424u64 as u64)), v3);
		v12 = ne64(v7, cat_w(v10, R([vdupq_n_u32(0); 1])));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = lda_u32_o(add64(v17, splat64(420u64 as u64)), v14);
			v22 = bsl_r(v14, ne64(v7, cat_w(v19, R([vdupq_n_u32(0); 1]))), v12);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v12;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(a1, v27);
			v32 = lda_u32_o(add64(v30, splat64(428u64 as u64)), v27);
			v35 = bsl_r(v27, ne64(v7, cat_w(v32, R([vdupq_n_u32(0); 1]))), v25);
			v38 = v35;
			break 'b6;
		} else {
			v38 = v25;
			break 'b6;
		}
	}
	return v38;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia753f02077f7267c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: i64;
	let mut v20: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32_o(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<1, 2>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = ia94cbfb80dba2c94(cx, fp.wrapping_add(0), v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `wave_join_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7646ed82d93ae01(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i210fe5d552ef808a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7826def2af3e63b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ib2cb9bb581e4b19e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7921605b0e0624b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v15 = ib5c02c2c8d1f1ee9(cx, fp.wrapping_add(15360), v3, a3, a4);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v3, v17);
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a3, splat64(60u64 as u64));
				v23 = lda_u32(v22, v19);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v19, v25);
				v27 = any(&v26);
				if v27 {
					v32 = lda_u32(v22, v26);
					v33 = i48914bcf376cec16(cx, fp.wrapping_add(18944), v26, a3, a4, v32);
					v34 = bsl_w(v26, v33, splat64((0i64 as i64) as u64));
					v37 = v34;
					break 'b6;
				} else {
					v37 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v19, a1, splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v18);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v50 = cne_r(v40, a2);
						v51 = and_r(v39, v50);
						v52 = any(&v51);
						if v52 {
							'b15: {
								v55 = fla((fp as u64).wrapping_add(9472), 80);
								v56 = fla((fp as u64).wrapping_add(12032), 80);
								v57 = (l64(a0)[first(&v51) & 15] as u64);
								v59 = eq64(a0, splat64(v57 as u64));
								v60 = bic_r(v51, v59);
								v61 = any(&v60);
								if v61 {
									i9ed97bdfbfe94ba1(cx, fp.wrapping_add(15360), v51, a0, v40);
									v65 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								} else {
									ic8c7ad680ec71fcd(cx, fp.wrapping_add(15360), v51, v57, v40);
									v69 = fla((fp as u64).wrapping_add(24064), 80);
									cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(24064), &v51, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(12032), &v51, 80);
								v74 = ld_u32(((fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v75 = bsl_r(v51, v74, v41);
								v76 = fla((fp as u64).wrapping_add(15360), 80);
								cpyb((fp as u64).wrapping_add(15360), (fp as u64).wrapping_add(9472), &v51, 80);
								v78 = fla((fp as u64).wrapping_add(15424), 80);
								v79 = cne_r(ld_u8(((fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v80 = v79;
								v81 = and_r(v51, v80);
								v82 = bic_r(v51, v80);
								v83 = any(&v81);
								if v83 {
									v85 = ia91101be64951160(cx, fp.wrapping_add(21504), v81, v76, a3, a4);
									v87 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v85.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v90 = v87;
									break 'b18;
								} else {
									v90 = splat(v13 as u32);
									break 'b18;
								}
							}
							'b21: {
								v91 = any(&v82);
								if v91 {
									v93 = ie42d8da12229517c(cx, fp.wrapping_add(21504), v82, v76, v37, a4);
									v95 = bsl_r(v82, and_r(v93, splat(1)), v90);
									v98 = v95;
									break 'b21;
								} else {
									v98 = v90;
									break 'b21;
								}
							}
							v100 = cne_r(v98, R([vdupq_n_u32(0); 1]));
							v101 = and_r(v51, v100);
							v102 = bsl_r(v101, splat(if false { u32::MAX } else { 0 }), v42);
							v103 = orr_r(v43, v101);
							v104 = bic_r(v51, v103);
							v105 = bsl_r(v104, v75, v40);
							(v39, v40, v41, v42, v43) = (v104, v105, v75, v102, v103);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v46 = bic_r(v19, v43);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v42);
				v30 = v47;
				break 'b5;
			}
		} else {
			v30 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v30;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7c49f79a4057932(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<1>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v18 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32))));
	v21 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v18), 1);
	v23 = ic40392be0397b996(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v21)));
	v26 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32))));
	v29 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v26), 1);
	v32 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32))));
	v35 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v32), 1);
	v37 = ic40392be0397b996(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v35)));
	v40 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32))));
	v43 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v40), 1);
	v46 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32))));
	v49 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v46), 1);
	v52 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32))));
	v55 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v52), 1);
	v57 = ic40392be0397b996(cx, fp.wrapping_add(17920), v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i2331cefc9fb9aaf0(cx, fp.wrapping_add(31232), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 176);
	cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((fp as u64).wrapping_add(6400), 176);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia820964ccb124660(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 1]);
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
						v75 = add_r(v73, (lo::<1, 2>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<1, 2>(v79)));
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
					v110 = i94cd606ae88d9170(cx, fp.wrapping_add(8704), v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i3053954c32bd7923(cx, fp.wrapping_add(8704), v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia83a21ec461e2237(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 376);
			v19 = (fp as u64).wrapping_add(40192);
			v20 = (fp as u64).wrapping_add(52224);
			i81813b3c17175077(cx, fp.wrapping_add(76800), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(94720);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 376);
			v25 = (fp as u64).wrapping_add(40496);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40472);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40456);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40464);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(64512);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 376);
			v35 = (fp as u64).wrapping_add(20224);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 376), [(v35 as u64); 16], &v1, 376);
			v38 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = ib970d53ed4c37558(cx, fp.wrapping_add(33280), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = ib970d53ed4c37558(cx, fp.wrapping_add(33280), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i60afb53d0346c994(cx, fp.wrapping_add(33280), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia88dd10efad12d2e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	v8 = eor_r(a2, a3);
	v9 = lo::<1, 2>(v8);
	v11 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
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
	v32 = cat_w(v29, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v31, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v32);
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8a7e118733e2133(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i6cdfc8d571aca20d(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8ff2f9d04c380af(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i269b59b09dc32013(cx, fp.wrapping_add(11776), v1, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i4654ba3c2f3feb50(cx, fp.wrapping_add(11776), v46, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a3 as u64), splat64(a4 as u64), splat64(a5 as u64), splat64(a6 as u64), a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia91101be64951160(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v23: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v50: u32;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v79: bool;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v81: R<1>;
	let mut v115: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v105: u32;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0i32;
	(v18, v19, v20) = (v4, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v37 = lda_u32(add64(a1, splat64(56u64 as u64)), v18);
				v39 = clt_r(splat(v19 as u32), v37);
				v40 = and_r(v18, v39);
				v41 = any(&v40);
				if v41 {
					v44 = i48914bcf376cec16(cx, fp.wrapping_add(7680), v40, a1, a2, splat(v19 as u32));
					v46 = ia88dd10efad12d2e(cx, fp.wrapping_add(7680), v40, 0u64, 0u32, v20, v44);
					v47 = bsl_w(v40, v46, v20);
					if v41 {
						v50 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v40, v50, v47);
						continue 'l1;
					} else {
						v23 = v47;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		v24 = if271b9791f786c01(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v23, 24301u64);
		v25 = lda_u64(a0, v4);
		v27 = lda_u64_o(add64(v25, splat64(616u64 as u64)), v4);
		v29 = add64(v25, v27);
		v30 = lda_u64(a0, v4);
		v32 = lda_u32_o(add64(v30, splat64(632u64 as u64)), v4);
		v34 = and_r((lo::<1, 2>(v24)), v32);
		(v53, v54, v55, v56) = (v4, v34, splat(v16 as u32), v10);
		'l9: loop {
			'b13: {
				v60 = { let a = l64(add64(v29, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v53); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v62 = ceq_r(v60, splat(0u32 as u32));
				v63 = and_r(v53, v62);
				v64 = bsl_r(v63, splat((0i64 as i32) as u32), v55);
				v65 = orr_r(v56, v63);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
					'l12: loop {
						'b20: {
							v79 = any(&v76);
							if v79 {
								v87 = lda_u32(add64(a1, splat64(56u64 as u64)), v76);
								v90 = and_r(clt_r(splat(v77 as u32), v87), v78);
								v91 = and_r(v76, v90);
								v92 = any(&v91);
								if v92 {
									v95 = lda_u64(a0, v91);
									v97 = ibf86343aaae0c354(cx, fp.wrapping_add(7680), v91, v95, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
									v98 = i48914bcf376cec16(cx, fp.wrapping_add(7680), v91, a1, a2, splat(v77 as u32));
									v100 = bsl_r(v91, eq64(v97, v98), v78);
									v101 = bic_r(v91, v65);
									v102 = any(&v101);
									if v102 {
										v105 = v77.wrapping_add(1u32);
										(v76, v77, v78) = (v101, v105, v100);
										continue 'l12;
									} else {
										v81 = v100;
										break 'b20;
									}
								} else {
									v81 = v78;
									break 'b20;
								}
							} else {
								v81 = v78;
								break 'b20;
							}
						}
						v82 = v81;
						v83 = and_r(v66, v82);
						v84 = any(&v83);
						if v84 {
							v108 = lda_u64(a0, v83);
							v109 = if67d8e1848c1f88a(cx, fp.wrapping_add(7680), v83, v108, v54);
							v110 = bsl_r(v83, v109, v64);
							v111 = orr_r(v65, v83);
							(v71, v72) = (v111, v110);
							break 'b13;
						} else {
							(v71, v72) = (v65, v64);
							break 'b13;
						}
					}
				} else {
					(v71, v72) = (v65, v64);
					break 'b13;
				}
			}
			v73 = bic_r(v53, v71);
			v74 = any(&v73);
			if v74 {
				v115 = and_r(add_r(v54, splat(1u32 as u32)), v32);
				if v74 {
					(v53, v54, v55, v56) = (v73, v115, v72, v71);
					continue 'l9;
				} else {
					return v72;
				}
			} else {
				return v72;
			}
		}
	}
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9276e3633b425ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v24 = (l64(a0)[first(&v2) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 15] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 15] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			v41 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v48 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v49 = i0116569496edc7f7(cx, fp.wrapping_add(3584), v2, a0, v48, splat(a4 as u32));
			v51 = add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1])));
			v52 = lda_u32(v51, v2);
			v53 = ceq_r(v52, splat(6u32 as u32));
			v57 = ceq_r(orr_r(v53, ceq_r(v52, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v58);
			v60 = any(&v59);
			if v60 {
				v66 = lda_u32(v51, v59);
				v68 = ceq_r(v66, splat(8u32 as u32));
				v69 = and_r(v59, v68);
				v70 = bsl_r(v69, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v71 = orr_r(v58, v69);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					'b10: {
						v76 = add64(a0, splat64(520u64 as u64));
						v77 = lda_u32(v76, v72);
						v78 = mul_r(splat(4u32 as u32), v48);
						v82 = lda_u32_o(add64(a0, cat_w(add_r(v77, v78), R([vdupq_n_u32(0); 1]))), v72);
						v86 = lda_u32_o(add64(a0, cat_w(add_r(v82, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
						v88 = ceq_r(v86, splat(0u32 as u32));
						v89 = and_r(v72, v88);
						v90 = bic_r(v72, v88);
						v91 = any(&v89);
						if v91 {
							v94 = lda_u32(v76, v89);
							v98 = lda_u32_o(add64(a0, cat_w(add_r(v94, v78), R([vdupq_n_u32(0); 1]))), v89);
							v102 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
							v105 = v102;
							break 'b10;
						} else {
							v105 = splat(v15 as u32);
							break 'b10;
						}
					}
					'b15: {
						v106 = any(&v90);
						if v106 {
							'b16: {
								v111 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
								v112 = ic9a7e615e60473cf(cx, fp.wrapping_add(3584), v90, a1, v111);
								v113 = bsl_r(v90, v112, splat(4294967295u32 as u32));
								v114 = ceq_r(v113, splat(4294967295u32 as u32));
								v115 = v114;
								v116 = bic_r(v90, v115);
								v117 = any(&v116);
								if v117 {
									v133 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
									v135 = bsl_r(v116, ceq_r(v133, splat(4294967295u32 as u32)), v114);
									v138 = v135;
									break 'b16;
								} else {
									v138 = v114;
									break 'b16;
								}
							}
							v139 = v138;
							v140 = and_r(v90, v139);
							v141 = bsl_r(v140, splat(4294967293u32 as u32), v70);
							v142 = orr_r(v71, v140);
							v143 = bic_r(v90, v142);
							v144 = any(&v143);
							if v144 {
								v152 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v143);
								v153 = bsl_r(v143, v152, v105);
								(v120, v121, v122, v123) = (v142, v153, v141, v113);
								break 'b15;
							} else {
								(v120, v121, v122, v123) = (v142, v105, v141, v113);
								break 'b15;
							}
						} else {
							(v120, v121, v122, v123) = (v71, v105, v70, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v124 = bic_r(v72, v120);
					v125 = any(&v124);
					if v125 {
						v156 = ceq_r(v121, splat(4294967295u32 as u32));
						v157 = v156;
						v158 = bic_r(v124, v157);
						v162 = orr_r(v156, cne_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v163 = and_r(v124, v162);
						v164 = bsl_r(v163, splat(4294967295u32 as u32), v122);
						v165 = orr_r(v120, v163);
						v166 = bic_r(v124, v165);
						v167 = any(&v166);
						if v167 {
							'b25: {
								v170 = cne_r(v123, splat(4294967295u32 as u32));
								v171 = v170;
								v172 = and_r(v166, v171);
								v173 = any(&v172);
								if v173 {
									v179 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v172);
									v182 = bsl_r(v172, cne_r(and_r(v179, splat(16777216u32 as u32)), splat(0u32 as u32)), v170);
									v185 = v182;
									break 'b25;
								} else {
									v185 = v170;
									break 'b25;
								}
							}
							'b30: {
								v186 = v185;
								v187 = and_r(v166, v186);
								v188 = any(&v187);
								if v188 {
									'b31: {
										v196 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v123), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v187);
										v198 = ceq_r(v196, splat(4294967295u32 as u32));
										v199 = bic_r(v187, v198);
										v200 = any(&v199);
										if v200 {
											v214 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v196), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v199);
											v215 = bsl_r(v199, v214, splat(4294967295u32 as u32));
											v218 = v215;
											break 'b31;
										} else {
											v218 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v219 = ceq_r(v218, splat(4294967295u32 as u32));
									v220 = v219;
									v221 = bic_r(v187, v220);
									v225 = orr_r(v219, cne_r(R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v226 = and_r(v187, v225);
									v227 = bsl_r(v226, splat(4294967292u32 as u32), v164);
									v228 = orr_r(v165, v226);
									(v203, v204) = (v228, v227);
									break 'b30;
								} else {
									(v203, v204) = (v165, v164);
									break 'b30;
								}
							}
							v205 = bic_r(v166, v203);
							v206 = any(&v205);
							if v206 {
								v231 = bsl_r(v205, and_r(v121, splat(7)), v204);
								v64 = v231;
								break 'b5;
							} else {
								v64 = v204;
								break 'b5;
							}
						} else {
							v64 = v164;
							break 'b5;
						}
					} else {
						v64 = v122;
						break 'b5;
					}
				} else {
					v64 = v70;
					break 'b5;
				}
			} else {
				v64 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v62 = ic50e7f0f5249c0bf(cx, fp.wrapping_add(0), v2, v24, v28, v33, a3, a4, a5);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia932228fb314666d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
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
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v7);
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
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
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
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia94cbfb80dba2c94(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `wave_head_size_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia97c27d8a0a57d28(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	ib8d27c65d98ab7e4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_admitted`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia980b6c93d64670c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: i32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v144: bool;
	let mut v163: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	'b5: {
		v5 = k;
		v17 = 0i32;
		v18 = i85924cf34fb90bc2(cx, fp.wrapping_add(38400), v5, a0, a1, a2, a3);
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
					v34 = ia752838448377bc2(cx, fp.wrapping_add(38400), v28, a0, a1, a2);
					v36 = bsl_r(v28, ceq_r(v34, R([vdupq_n_u32(0); 1])), v26);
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
					v47 = ibb159a8ac0764d15(cx, fp.wrapping_add(38400), v44, a0, a1, a2);
					v48 = lda_u64(a1, v44);
					v50 = lda_u32_o(add64(v48, splat64(408u64 as u64)), v44);
					v51 = cat_w(v50, R([vdupq_n_u32(0); 1]));
					v52 = lda_u64(a1, v44);
					v54 = lda_u32_o(add64(v52, splat64(412u64 as u64)), v44);
					v55 = cat_w(v54, R([vdupq_n_u32(0); 1]));
					v56 = fla((fp as u64).wrapping_add(12288), 376);
					v57 = lda_u32(v24, v44);
					v59 = lda_u64(add64(a1, splat64(24u64 as u64)), v44);
					v61 = lda_u64(add64(a1, splat64(40u64 as u64)), v44);
					v62 = fla((fp as u64).wrapping_add(45312), 376);
					v63 = fla((fp as u64).wrapping_add(57344), 376);
					v64 = (l64(a0)[first(&v44) & 15] as u64);
					v66 = eq64(a0, splat64(v64 as u64));
					v67 = bic_r(v44, v66);
					v68 = any(&v67);
					if v68 {
						i0a6f6ce25140bde8(cx, fp.wrapping_add(81920), v44, a0, v57);
						v72 = fla((fp as u64).wrapping_add(99840), 376);
						cpyb((fp as u64).wrapping_add(57344), (fp as u64).wrapping_add(99840), &v44, 376);
						break 'b11;
					} else {
						icb4a6b1717348632(cx, fp.wrapping_add(81920), v44, v64, v57);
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
				v93 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v44, v56);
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
									v113 = i9713e780f8a96329(cx, fp.wrapping_add(38400), v108, a0, v112, v96, splat(2u32 as u32));
									v115 = ne64(v113, v47);
									v116 = and_r(v108, v115);
									v117 = bic_r(v108, v116);
									v118 = bic_r(v117, v97);
									v119 = any(&v118);
									if v119 {
										'b23: {
											v122 = lda_u32(v24, v118);
											v123 = i9713e780f8a96329(cx, fp.wrapping_add(38400), v118, a0, v122, v96, splat(3u32 as u32));
											v124 = lda_u32(v24, v118);
											v125 = i9713e780f8a96329(cx, fp.wrapping_add(38400), v118, a0, v124, v96, splat(4u32 as u32));
											v126 = eq64(v123, v51);
											v127 = eq64(v123, v55);
											v128 = v127;
											v129 = and_r(v118, v128);
											v130 = bic_r(v118, v128);
											v131 = any(&v129);
											if v131 {
												v139 = ief1ed0603512b14a(cx, fp.wrapping_add(38400), v129, a0, a1, v125, a3);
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
												v146 = ibb2c9c959a8ea82c(cx, fp.wrapping_add(38400), v130, a0, a1, a2, a3, true, v126, v125);
												v148 = bsl_r(v130, and_r(v146, splat(1)), v143);
												v151 = v148;
												break 'b28;
											} else {
												v151 = v143;
												break 'b28;
											}
										}
										v152 = cne_r(v151, R([vdupq_n_u32(0); 1]));
										v153 = ibb2c9c959a8ea82c(cx, fp.wrapping_add(38400), v118, a0, a1, a2, a3, false, v126, v125);
										v155 = orr_r(v153, and_r(v127, v152));
										v158 = and_r(ceq_r(v152, R([vdupq_n_u32(0); 1])), v155);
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
									v163 = i60afb53d0346c994(cx, fp.wrapping_add(38400), v136, v56);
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

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia98b71a792719bfe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = icf4e1a1928d3c175(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a685ec3020adf6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v3: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	'b3: {
		v3 = k;
		v21 = add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64));
		v23 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v3);
		v24 = lo::<1, 2>(v23);
		v26 = lda_u32(add64(a0, splat64(212u64 as u64)), v3);
		v27 = fla((fp as u64).wrapping_add(15104), 64);
		v28 = (l64(a1)[first(&v3) & 15] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			ic83a37e11acd4f24(cx, fp.wrapping_add(25600), v3, a1, v26);
			v35 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		} else {
			ib2cf00c6ea2fdc93(cx, fp.wrapping_add(25600), v3, v28, v26);
			v39 = fla((fp as u64).wrapping_add(28672), 64);
			cpyb((fp as u64).wrapping_add(15104), (fp as u64).wrapping_add(28672), &v3, 64);
			break 'b3;
		}
	}
	v43 = ld_u32(((fp as u64).wrapping_add(15104).wrapping_add(60u64)) as *const u8, iota(0), 64);
	v45 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v47 = lda_u32_o(add64(v45, splat64(12u64 as u64)), v3);
	v49 = cne_r(v47, splat(0u32 as u32));
	v50 = bic_r(v3, v49);
	v51 = bsl_r(v50, splat(0u32 as u32), splat(1u32 as u32));
	v52 = fla((fp as u64).wrapping_add(7168), 248);
	v53 = add64(v52, splat64(32u64 as u64));
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), l64(a0), &v3, 216);
	v55 = fla((fp as u64).wrapping_add(17408), 248);
	cpy(at((fp as u64).wrapping_add(17408).wrapping_add(32u64), iota(0), 248), at((fp as u64).wrapping_add(7168).wrapping_add(32u64), iota(0), 248), &v3, 216);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u64(v3, v21, |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v24, |j| (((fp as u64).wrapping_add(17408).wrapping_add(16u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v43, |j| (((fp as u64).wrapping_add(17408).wrapping_add(20u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	stj_u32(v3, v51, |j| (((fp as u64).wrapping_add(17408).wrapping_add(24u64)).wrapping_add(j as u64 * 248)) as *mut u8);
	return ;
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9b09659d7a3c5dd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_within`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab50c8afad5dd78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: i64;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v23 = cne_r(a4, splat(4294967295u32 as u32));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v28 = add64(a0, splat64(208u64 as u64));
			v29 = fla((fp as u64).wrapping_add(12288), 56);
			cpy(at((fp as u64).wrapping_add(12288), iota(0), 56), l64(v28), &v25, 56);
			v31 = fla((fp as u64).wrapping_add(12340), 56);
			v32 = ld_u32(((fp as u64).wrapping_add(12340)) as *const u8, iota(0), 56);
			v33 = ceq_r(v32, splat(4u32 as u32));
			v34 = v33;
			v35 = and_r(v25, v34);
			v36 = fla((fp as u64).wrapping_add(12332), 56);
			v37 = ld_u32(((fp as u64).wrapping_add(12332)) as *const u8, iota(0), 56);
			v40 = bsl_r(v25, and_r(v33, ceq_r(v37, splat(1u32 as u32))), v23);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v23;
			break 'b3;
		}
	}
	'b6: {
		v44 = v43;
		v45 = and_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u64(add64(a0, splat64(184u64 as u64)), v45);
			v56 = lda_u32_o(add64(v49, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v45);
			v57 = sub_r(v56, splat(1u32 as u32));
			v58 = (9223372036854775808u64 as i64);
			v60 = lda_u32(add64(a0, splat64(256u64 as u64)), v45);
			v61 = cat_w(v60, R([vdupq_n_u32(0); 1]));
			sta_u32(add64(a1, splat64(352u64 as u64)), v45, v57);
			sta_u64(add64(a1, splat64(360u64 as u64)), v45, splat64(v58 as u64));
			sta_u64(add64(a1, splat64(368u64 as u64)), v45, v61);
			v70 = v45;
			break 'b6;
		} else {
			v70 = v7;
			break 'b6;
		}
	}
	v71 = bic_r(v0, v70);
	v72 = any(&v71);
	if v72 {
		v74 = add64(a0, splat64(176u64 as u64));
		v75 = lda_u64(v74, v71);
		v76 = fla((fp as u64).wrapping_add(10240), 4);
		v77 = fla((fp as u64).wrapping_add(10496), 4);
		v78 = fla((fp as u64).wrapping_add(10752), 4);
		v79 = if405956806048c3d(cx, fp.wrapping_add(12288), v71, v75, a2, v76, v77, v78);
		v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
		v82 = and_r(v71, v81);
		v83 = orr_r(v70, v82);
		v84 = bic_r(v71, v83);
		v85 = any(&v84);
		if v85 {
			v89 = lda_u64(add64(a0, splat64(184u64 as u64)), v84);
			v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
			v91 = ifc51fee8fee337db(cx, fp.wrapping_add(12288), v84, v89, a3, v90);
			v93 = ceq_r(v91, splat(4294967295u32 as u32));
			v94 = and_r(v84, v93);
			v95 = orr_r(v83, v94);
			v96 = bic_r(v84, v95);
			v97 = any(&v96);
			if v97 {
				v100 = lda_u64(v74, v96);
				v101 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(16 * r))));
				v105 = lda_u32_o(add64(v100, cat_w(add_r(v101, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
				v106 = and_r(v105, splat(255u32 as u32));
				v107 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
				v108 = ceq_r(v107, splat(0u32 as u32));
				v109 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(16 * r))));
				v110 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
				v116 = i0004afd93a4fa2a4(cx, fp.wrapping_add(12288), v96, a0, add_r(v109, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), sub_r(splat(1u32 as u32), v110))))));
				v117 = fla((fp as u64).wrapping_add(11264), 8);
				v118 = fla((fp as u64).wrapping_add(11520), 8);
				i407c0a0216ca7934(cx, fp.wrapping_add(12288), v96, v106, v108, v116, v117, v118);
				v120 = ld64n((fp as u64).wrapping_add(11264) as u64);
				v121 = ld64n((fp as u64).wrapping_add(11520) as u64);
				sta_u32(add64(a1, splat64(352u64 as u64)), v96, v91);
				sta_u64(add64(a1, splat64(360u64 as u64)), v96, v120);
				sta_u64(add64(a1, splat64(368u64 as u64)), v96, v121);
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

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab397921ba582a55(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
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
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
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
	i348b0476c801b3f7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabae1a46387ebb03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i32750f6b751b5e13(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ic3896f0249bf0ef3(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac287f076d2736a0(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i6a39cd0424b7d1aa(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

