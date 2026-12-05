//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia915d3b0f7a67492(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i4e3c6b62f565e84f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia935cbc36832cd5e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `cand_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9513d402c1a3e57(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
		v14 = clt_r(a4, v12);
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = i0a2e5134842a9723(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v15, a0, a1, a4);
			v22 = v19;
			break 'b3;
		} else {
			v22 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v23 = bsl_r(v16, splat(4294967295u32 as u32), v22);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = bic_r(v0, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ida4f0393567dfdb1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v26, a0, a2, a3, v23, a5);
			v30 = bsl_r(v26, v29, splat((0i64 as i32) as u32));
			v33 = v30;
			break 'b6;
		} else {
			v33 = splat((0i64 as i32) as u32);
			break 'b6;
		}
	}
	return v33;
}

/// `phase_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia96c1fed60e3b3c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v30: i32;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v191: bool;
	let mut v229: u32;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v226: R<1>;
	v3 = k;
	v13 = 0u32;
	v30 = 0i32;
	v31 = lda_u64(a1, v3);
	v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v34 = 4u32.wrapping_mul(a3);
	v38 = lda_u32(add64(v31, cat_w(add_r(v33, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v39 = lda_u64(a1, v3);
	v41 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v45 = lda_u32(add64(v39, cat_w(add_r(v41, splat(v34 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (0u32, splat(v30 as u32), splat(v13 as u32), splat(v13 as u32), v38, v45, splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
	'l1: loop {
		'b6: {
			v60 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v47) as u32), a4);
			v62 = clt_r(add_r(splat(v47 as u32), a4), splat(64u32 as u32));
			v63 = v62;
			v64 = and_r(v3, v63);
			v66 = lda_u32(add64(a0, splat64(204u64 as u64)), v64);
			v69 = and_r(v62, clt_r(v60, v66));
			v70 = and_r(v3, v69);
			v71 = bic_r(v3, v69);
			v72 = lda_u64(a1, v70);
			v74 = lda_u32(add64(a1, splat64(24u64 as u64)), v70);
			v75 = mul_r(splat(4u32 as u32), v60);
			v79 = lda_u32(add64(v72, cat_w(add_r(v74, v75), R([vdupq_n_u32(0); 1]))), v70);
			v81 = bsl_r(v71, splat((0i64 as i32) as u32), bsl_r(v70, v79, v48));
			v82 = fla((cx.fp as u64).wrapping_add(11264), 8);
			v84 = cne_r(v81, splat((0i64 as i32) as u32));
			v85 = and_r(v3, v84);
			v86 = bic_r(v3, v84);
			v88 = bsl_r(v86, splat(0u32 as u32), bsl_r(v85, splat(1u32 as u32), v49));
			v89 = fla((cx.fp as u64).wrapping_add(11520), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v88, a4, a5, a6);
			v91 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11264), (cx.fp as u64).wrapping_add(11520), &v3, 8);
			v94 = fla((cx.fp as u64).wrapping_add(11776), 8);
			v95 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v96 = v95;
			v97 = and_r(v3, v96);
			v98 = bic_r(v3, v96);
			v100 = bsl_r(v98, splat(0u32 as u32), bsl_r(v97, splat(1u32 as u32), v50));
			v101 = fla((cx.fp as u64).wrapping_add(12032), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v100, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(12032), &v3, 8);
			v105 = any(&v85);
			if v105 {
				'b7: {
					v107 = ld_u32(((cx.fp as u64).wrapping_add(11264)) as *const u8, iota(0), 8);
					v108 = add_r(v51, v107);
					v109 = ld_u32(((cx.fp as u64).wrapping_add(11776)) as *const u8, iota(0), 8);
					v110 = add_r(v52, v109);
					v111 = lda_u64(a1, v85);
					v112 = lda_u64(a1, v85);
					v114 = lda_u32(add64(a1, splat64(16u64 as u64)), v85);
					v116 = lda_u32(add64(a1, splat64(20u64 as u64)), v85);
					v118 = lda_u32(add64(v112, splat64(16u64 as u64)), v85);
					v120 = cne_r(v118, splat(0u32 as u32));
					v121 = and_r(v85, v120);
					v122 = bic_r(v85, v120);
					v124 = bsl_r(v122, v114, bsl_r(v121, v116, v53));
					v125 = bsl_r(v85, v124, v54);
					v129 = lda_u32(add64(v111, cat_w(add_r(v125, v75), R([vdupq_n_u32(0); 1]))), v85);
					v130 = lda_u64(a1, v85);
					v132 = lda_u32(add64(a1, splat64(36u64 as u64)), v85);
					v133 = mul_r(splat(4u32 as u32), v108);
					sta_u32(add64(v130, cat_w(add_r(v132, v133), R([vdupq_n_u32(0); 1]))), v85, v129);
					v138 = lda_u64(a1, v85);
					v140 = lda_u32(add64(a1, splat64(40u64 as u64)), v85);
					v143 = add64(v138, cat_w(add_r(v140, v133), R([vdupq_n_u32(0); 1])));
					v144 = and_r(v85, v96);
					v145 = bic_r(v85, v96);
					v147 = bsl_r(v145, splat(4294967295u32 as u32), bsl_r(v144, splat(1u32 as u32), v55));
					sta_u32(v143, v85, v147);
					v149 = lda_u64(a1, v85);
					v151 = lda_u32(add64(a1, splat64(48u64 as u64)), v85);
					sta_u32(add64(v149, cat_w(add_r(v151, v133), R([vdupq_n_u32(0); 1]))), v85, v110);
					v156 = add64(a0, splat64(184u64 as u64));
					v157 = lda_u64(v156, v144);
					v159 = lda_u32(add64(v157, splat64(12u64 as u64)), v144);
					v162 = and_r(v95, cne_r(v159, splat(0u32 as u32)));
					v163 = and_r(v85, v162);
					v164 = bic_r(v85, v162);
					v165 = any(&v163);
					if v165 {
						v181 = lda_u64(a1, v163);
						v183 = lda_u32(add64(a1, splat64(60u64 as u64)), v163);
						sta_u32(add64(v181, cat_w(add_r(v183, mul_r(splat(4u32 as u32), v110)), R([vdupq_n_u32(0); 1]))), v163, v129);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v191 = any(&v164);
				if v191 {
					v193 = and_r(v164, v96);
					v194 = any(&v193);
					if v194 {
						v197 = lda_u64(v156, v193);
						v199 = lda_u32(add64(v197, splat64(0u64 as u64)), v193);
						v200 = bsl_r(v193, v199, v56);
						(v203, v204, v205) = (v193, splat(0u32 as u32), v57);
						'l18: loop {
							v206 = any(&v203);
							if v206 {
								v209 = clt_r(v204, v200);
								v210 = and_r(v203, v209);
								v211 = any(&v210);
								if v211 {
									v215 = (((a2.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
									v217 = bsl_r(v210, splat(((v215 as u32)) as u32), v205);
									v218 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v210, a0, v129, v204);
									v219 = add_r(v217, splat(40u32 as u32));
									v220 = v218;
									v221 = (words1(v204)[first(&v210) & 7] as u32);
									v222 = i0ef08973f976084a(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v210, a2, v219, v110, v221, v220);
									if v211 {
										v226 = bsl_r(v210, add_r(v204, splat(1u32 as u32)), v204);
										(v203, v204, v205) = (v210, v226, v217);
										continue 'l18;
									} else {
										(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v217);
										break 'b6;
									}
								} else {
									(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
									break 'b6;
								}
							} else {
								(v168, v169, v170, v171, v172) = (v124, v125, v147, v200, v205);
								break 'b6;
							}
						}
					} else {
						(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
						break 'b6;
					}
				} else {
					(v168, v169, v170, v171, v172) = (v124, v125, v147, v56, v57);
					break 'b6;
				}
			} else {
				(v168, v169, v170, v171, v172) = (v53, v54, v55, v56, v57);
				break 'b6;
			}
		}
		v173 = fla((cx.fp as u64).wrapping_add(11268), 8);
		v174 = ld_u32(((cx.fp as u64).wrapping_add(11268)) as *const u8, iota(0), 8);
		v175 = add_r(v51, v174);
		v176 = fla((cx.fp as u64).wrapping_add(11780), 8);
		v177 = ld_u32(((cx.fp as u64).wrapping_add(11780)) as *const u8, iota(0), 8);
		v178 = add_r(v52, v177);
		v179 = any(&v3);
		if v179 {
			v229 = v47.wrapping_add(a5);
			if v179 {
				if ((v229 < 64u32)) {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57) = (v229, v81, v88, v100, v175, v178, v168, v169, v170, v171, v172);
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

/// `wv_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9898c186307c6bc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = i35d5aa60148313fb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v13, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i9fd2d26ffd32fd7d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v13, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

/// `wv_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d32f26fa6c7781(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = id09835c91b14514b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5b29f83c31eba7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u64;
	let mut v186: u64;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v196: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v214: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v217: bool;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v237: u64;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v230: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v254: bool;
	let mut v258: u32;
	let mut v259: bool;
	let mut v262: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v269: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v280: R<1>;
	let mut v282: u32;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v308: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: bool;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v350: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v332: R<1>;
	let mut v326: u32;
	let mut v328: R<1>;
	let mut v359: u32;
	let mut v360: R<1>;
	let mut v361: u32;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v352: R<1>;
	let mut v878: bool;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v335: u32;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v880: R<1>;
	let mut v1032: bool;
	let mut v382: R<1>;
	let mut v385: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v895: u32;
	let mut v896: u32;
	let mut v897: bool;
	let mut v881: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1034: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v436: bool;
	let mut v900: u32;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v923: R<1>;
	let mut v927: R<1>;
	let mut v928: u32;
	let mut v929: u64;
	let mut v930: u32;
	let mut v931: u32;
	let mut v935: R<1>;
	let mut v936: R<2>;
	let mut v1044: u32;
	let mut v1045: u32;
	let mut v1046: bool;
	let mut v1035: R<1>;
	let mut v1036: bool;
	let mut v391: u32;
	let mut v397: u32;
	let mut v398: bool;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v939: R<1>;
	let mut v943: R<1>;
	let mut v941: R<1>;
	let mut v937: bool;
	let mut v1054: R<1>;
	let mut v1050: bool;
	let mut v1052: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v438: R<1>;
	let mut v440: R<1>;
	let mut v441: u32;
	let mut v443: u32;
	let mut v445: u32;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v910: u32;
	let mut v912: R<1>;
	let mut v915: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<2>;
	let mut v1016: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<2>;
	let mut v1100: R<2>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: u32;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v467: bool;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v949: bool;
	let mut v1019: u32;
	let mut v1062: u32;
	let mut v1063: R<1>;
	let mut v1064: u32;
	let mut v1069: R<1>;
	let mut v1070: u32;
	let mut v1072: u64;
	let mut v1076: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1101: R<1>;
	let mut v1102: bool;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v920: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: bool;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v1109: bool;
	let mut v1254: u64;
	let mut v1255: u64;
	let mut v429: R<1>;
	let mut v481: u32;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: u32;
	let mut v490: u32;
	let mut v495: u32;
	let mut v496: R<1>;
	let mut v497: u32;
	let mut v501: u32;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v957: u32;
	let mut v958: u32;
	let mut v959: bool;
	let mut v1086: R<1>;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: bool;
	let mut v1111: R<1>;
	let mut v510: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v967: R<1>;
	let mut v963: u32;
	let mut v965: R<1>;
	let mut v1126: u32;
	let mut v1127: u32;
	let mut v1128: R<1>;
	let mut v1129: R<1>;
	let mut v1130: R<1>;
	let mut v1131: bool;
	let mut v1112: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v1117: R<1>;
	let mut v1118: bool;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v606: R<1>;
	let mut v607: u64;
	let mut v610: R<1>;
	let mut v613: R<1>;
	let mut v968: R<1>;
	let mut v969: R<1>;
	let mut v970: bool;
	let mut v1134: u32;
	let mut v1135: bool;
	let mut v1137: R<1>;
	let mut v1140: R<1>;
	let mut v1152: R<1>;
	let mut v1156: R<1>;
	let mut v1157: u32;
	let mut v1158: u64;
	let mut v1159: u32;
	let mut v1160: u32;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<2>;
	let mut v525: u32;
	let mut v526: u32;
	let mut v527: u32;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v614: R<1>;
	let mut v615: bool;
	let mut v972: u32;
	let mut v974: R<1>;
	let mut v977: R<1>;
	let mut v1141: R<1>;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1170: R<1>;
	let mut v1174: R<1>;
	let mut v1172: R<1>;
	let mut v1168: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v532: bool;
	let mut v596: R<1>;
	let mut v618: u64;
	let mut v619: bool;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v1149: R<1>;
	let mut v1176: R<1>;
	let mut v1177: R<1>;
	let mut v1178: R<1>;
	let mut v1179: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<2>;
	let mut v1245: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v623: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v997: R<1>;
	let mut v998: R<2>;
	let mut v1182: bool;
	let mut v1248: u32;
	let mut v592: R<1>;
	let mut v550: u32;
	let mut v551: u64;
	let mut v553: u32;
	let mut v554: bool;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v1002: u32;
	let mut v1004: R<1>;
	let mut v1005: u32;
	let mut v1008: R<2>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: bool;
	let mut v560: u32;
	let mut v561: R<1>;
	let mut v565: R<1>;
	let mut v563: R<1>;
	let mut v632: bool;
	let mut v1012: R<1>;
	let mut v1190: u32;
	let mut v1191: u32;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v1198: u32;
	let mut v1199: bool;
	let mut v1200: R<1>;
	let mut v1203: R<1>;
	let mut v569: bool;
	let mut v651: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v634: R<1>;
	let mut v637: u32;
	let mut v642: u32;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v1204: R<1>;
	let mut v1205: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v660: R<1>;
	let mut v672: bool;
	let mut v1211: u32;
	let mut v1212: R<1>;
	let mut v1213: u32;
	let mut v1218: R<1>;
	let mut v1219: u32;
	let mut v1221: u64;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<2>;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v1237: R<1>;
	let mut v1238: bool;
	let mut v684: u32;
	let mut v686: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: u32;
	let mut v693: u32;
	let mut v698: u32;
	let mut v699: R<1>;
	let mut v700: u32;
	let mut v704: u32;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v1241: R<1>;
	let mut v714: bool;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v727: bool;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v730: u32;
	let mut v731: u32;
	let mut v732: u32;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v737: bool;
	let mut v855: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v851: R<1>;
	let mut v750: u32;
	let mut v751: u32;
	let mut v752: R<1>;
	let mut v753: u32;
	let mut v754: u32;
	let mut v756: R<1>;
	let mut v761: u32;
	let mut v762: u64;
	let mut v764: u32;
	let mut v765: bool;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v771: u32;
	let mut v772: R<1>;
	let mut v776: R<1>;
	let mut v774: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v787: R<1>;
	let mut v789: R<2>;
	let mut v792: R<1>;
	let mut v796: R<1>;
	let mut v800: R<1>;
	let mut v802: R<2>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v838: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v823: R<1>;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v847: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v24, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v24, v132);
		v134 = bic_r(v24, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v182);
				v184 = (cx.fp as u64).wrapping_add(24064);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32);
				v186 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v186 as u64) as *const u8, (v184 as u64) as *mut u8, 48);
				core::ptr::copy((v184 as u64) as *const u8, (v177 as u64) as *mut u8, 48);
				(v191, v192, v193) = (v150, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v194 = any(&v191);
						if v194 {
							v207 = clt_r(v192, splat(v176 as u32));
							v208 = and_r(v191, v207);
							v209 = any(&v208);
							if v209 {
								'b23: {
									v212 = (words1(v192)[first(&v208) & 7] as u32);
									v213 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172, v174);
									v214 = (v213 != 4294967295u32);
									if v214 {
										v217 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v208, v156, v165, v168, v212, v172);
										v218 = bsl_r(v208, splat(if v217 { u32::MAX } else { 0 }), splat(if v214 { u32::MAX } else { 0 }));
										v221 = v218;
										break 'b23;
									} else {
										v221 = splat(if v214 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v222 = v221;
								v223 = and_r(v208, v222);
								v225 = bsl_r(v223, add_r(v193, splat(1u32 as u32)), v193);
								v226 = bic_r(v208, v149);
								v227 = any(&v226);
								if v227 {
									v230 = bsl_r(v226, add_r(v192, splat(1u32 as u32)), v192);
									(v191, v192, v193) = (v226, v230, v225);
									continue 'l13;
								} else {
									v196 = v225;
									break 'b18;
								}
							} else {
								v196 = v193;
								break 'b18;
							}
						} else {
							v196 = v193;
							break 'b18;
						}
					}
					'b24: {
						v197 = (((v178 as u64)) as *const u32).read_unaligned();
						v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, v87, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = cgt_r(v196, splat(0u32 as u32));
						v202 = v201;
						v203 = and_r(v150, v202);
						v204 = any(&v203);
						if v204 {
							v237 = (l64(cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v200 as u32), v196))), R([vdupq_n_u32(0); 1])))[first(&v203) & 7] as u64);
							v238 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v203, v112, 14u32, v237);
							v240 = bsl_r(v203, splat(if ((!v238)) { u32::MAX } else { 0 }), v201);
							v243 = v240;
							break 'b24;
						} else {
							v243 = v201;
							break 'b24;
						}
					}
					v244 = v243;
					v245 = and_r(v150, v244);
					v246 = orr_r(v149, v245);
					v247 = bic_r(v150, v246);
					v248 = any(&v247);
					if v248 {
						'b31: {
							v250 = (((v178 as u64)) as *const u32).read_unaligned();
							v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v247, v87, v250);
							v253 = (((v251.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v254 = (v253 != 0u32);
							if v254 {
								v258 = (((v251.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v259 = (v258 == 0u32);
								v262 = v259;
								break 'b31;
							} else {
								v262 = v254;
								break 'b31;
							}
						}
						'b36: {
							v263 = splat(if v262 { u32::MAX } else { 0 });
							v264 = and_r(v247, v263);
							v265 = any(&v264);
							if v265 {
								'b38: {
									if v265 {
										(v273, v274, v275, v276, v277, v278) = (v264, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b47: {
												v280 = add_r(splat(v174.wrapping_mul(8u32) as u32), v274);
												v282 = (((base_on(&v273, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v285 = add_r(add_r(splat(v282 as u32), mul_r(splat(128u32 as u32), v280)), splat(8u32 as u32));
												v288 = ld_u32(base_on(&v273, 0u64.wrapping_add((v165 as u64))), ix_on(v273, v285), 1);
												v290 = bsl_r(v273, cne_r(v288, splat(0u32 as u32)), v275);
												v291 = (words1(v290)[first(&v273) & 7] != 0);
												if ((!v291)) {
													(v301, v302, v303) = (v276, v277, v278);
													break 'b47;
												} else {
													v308 = any(&v273);
													if v308 {
														v310 = bsl_r(v273, splat(if true { u32::MAX } else { 0 }), v276);
														v311 = add_r(splat(5u32 as u32), v274);
														v315 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v273, v311), 4);
														v316 = (words1(v315)[first(&v273) & 7] as u32);
														v317 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v273, v87, v316);
														v319 = (((v317.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v320 = (v319 == 810440018u32);
														v321 = bsl_r(v273, splat(if v320 { u32::MAX } else { 0 }), v277);
														v322 = v320;
														if v322 {
															v326 = (((v317.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v328 = bsl_r(v273, add_r(v278, splat(v326 as u32)), v278);
															(v301, v302, v303) = (v310, v321, v328);
															break 'b47;
														} else {
															(v301, v302, v303) = (v310, v321, v278);
															break 'b47;
														}
													} else {
														(v301, v302, v303) = (v276, v277, v278);
														break 'b47;
													}
												}
											}
											v304 = bic_r(v273, v246);
											v305 = any(&v304);
											if v305 {
												v332 = bsl_r(v304, add_r(v274, splat(1u32 as u32)), v274);
												if v305 {
													v335 = (words1(v332)[first(&v304) & 7] as u32);
													if ((v335 < 8u32)) {
														(v273, v274, v275, v276, v277, v278) = (v304, v332, v290, v301, v302, v303);
														continue 'l37;
													} else {
														(v294, v295) = (v303, v301);
														break 'b38;
													}
												} else {
													(v294, v295) = (v303, v301);
													break 'b38;
												}
											} else {
												(v294, v295) = (v303, v301);
												break 'b38;
											}
										}
									} else {
										(v294, v295) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v296 = bic_r(v264, v246);
								v297 = any(&v296);
								if v297 {
									(v343, v344, v345, v346, v347, v348, v349) = (v296, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v294);
									'l50: loop {
										'b66: {
											v350 = any(&v343);
											if v350 {
												v359 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v360 = bsl_r(v343, splat(v359 as u32), v345);
												v361 = v359;
												v363 = clt_r(v344, splat(v361 as u32));
												v364 = and_r(v343, v363);
												v365 = any(&v364);
												if v365 {
													'b81: {
														v368 = mul_r(splat(8u32 as u32), v344);
														v371 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v368, splat(4u32 as u32))));
														v374 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v364, v371), 1);
														v375 = bsl_r(v364, v374, v346);
														v376 = (words1(v375)[first(&v364) & 7] as u32);
														v377 = (v376 != 4294967295u32);
														if v377 {
															v382 = bsl_r(v364, splat(if ((v376.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v377 { u32::MAX } else { 0 }));
															v385 = v382;
															break 'b81;
														} else {
															v385 = splat(if v377 { u32::MAX } else { 0 });
															break 'b81;
														}
													}
													'b102: {
														v386 = v385;
														v387 = and_r(v364, v386);
														v388 = any(&v387);
														if v388 {
															v391 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v397 = (((v165.wrapping_add(((v391.wrapping_add(128u32.wrapping_mul(v376)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v398 = (v397 != 0u32);
															v399 = bsl_r(v387, splat(if v398 { u32::MAX } else { 0 }), v347);
															v400 = v398;
															v401 = bsl_r(v387, splat(if v400 { u32::MAX } else { 0 }), v385);
															(v404, v405) = (v401, v399);
															break 'b102;
														} else {
															(v404, v405) = (v385, v347);
															break 'b102;
														}
													}
													'b125: {
														v406 = v404;
														v407 = and_r(v364, v406);
														v408 = any(&v407);
														if v408 {
															v412 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v368, splat(2u32 as u32))));
															v415 = ld_u32((0u64.wrapping_add((v165 as u64))) as *const u8, ix_on(v407, v412), 1);
															v416 = bsl_r(v407, v415, v348);
															v417 = (words1(v416)[first(&v407) & 7] as u32);
															v418 = i69c5c09260c75fb2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v407, v87, v417);
															v420 = bsl_r(v407, add_r(v349, splat(v418 as u32)), v349);
															(v423, v424) = (v416, v420);
															break 'b125;
														} else {
															(v423, v424) = (v348, v349);
															break 'b125;
														}
													}
													v425 = bic_r(v364, v246);
													v426 = any(&v425);
													if v426 {
														v429 = bsl_r(v425, add_r(v344, splat(1u32 as u32)), v344);
														(v343, v344, v345, v346, v347, v348, v349) = (v425, v429, v360, v375, v405, v423, v424);
														continue 'l50;
													} else {
														v352 = v424;
														break 'b66;
													}
												} else {
													v352 = v349;
													break 'b66;
												}
											} else {
												v352 = v349;
												break 'b66;
											}
										}
										v353 = bic_r(v296, v246);
										v354 = v295;
										v355 = and_r(v353, v354);
										v356 = any(&v355);
										if v356 {
											(v434, v435) = (v355, splat(16u32 as u32));
											'l82: loop {
												'b105: {
													v436 = any(&v434);
													if v436 {
														v449 = clt_r(v435, mul_r(splat(2u32 as u32), v352));
														v450 = and_r(v434, v449);
														v451 = any(&v450);
														if v451 {
															v455 = bsl_r(v450, mul_r(v435, splat(2u32 as u32)), v435);
															v456 = bic_r(v450, v246);
															(v434, v435) = (v456, v455);
															continue 'l82;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v438 = bic_r(v355, v246);
												v440 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v435));
												v441 = (words1(v440)[first(&v438) & 7] as u32);
												v443 = v441.wrapping_add(4u32).wrapping_add(160u32);
												v445 = (((base_on(&v438, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												(v459, v460, v461, v462, v463, v464, v465, v466) = (v438, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), splat(v443 as u32));
												'l116: loop {
													'b142: {
														v467 = any(&v459);
														if v467 {
															v475 = clt_r(v460, splat(v445 as u32));
															v476 = and_r(v459, v475);
															v477 = any(&v476);
															if v477 {
																v481 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																v483 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), v460));
																v486 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v476, v483), 1);
																v487 = bsl_r(v476, v486, v461);
																v488 = (words1(v487)[first(&v476) & 7] as u32);
																v490 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v495 = (((v156.wrapping_add(((v490.wrapping_add(4u32.wrapping_mul(v488)) as u64))) as u64)) as *const u32).read_unaligned();
																v496 = bsl_r(v476, splat(v495 as u32), v462);
																v497 = v495;
																v501 = (((v156.wrapping_add(((v497.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v504, v505, v506, v507, v508, v509) = (v476, splat(1u32 as u32), v463, v464, v465, v466);
																'l149: loop {
																	'b168: {
																		v510 = any(&v504);
																		if v510 {
																			v520 = clt_r(v505, splat(v501 as u32));
																			v521 = and_r(v504, v520);
																			v522 = any(&v521);
																			if v522 {
																				'b188: {
																					v525 = (words1(v460)[first(&v521) & 7] as u32);
																					v526 = (words1(v505)[first(&v521) & 7] as u32);
																					v527 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v156, v165, v174, v525, v526);
																					if ((v527 == 0u32)) {
																						(v537, v538, v539, v540) = (v506, v507, v508, v509);
																						break 'b188;
																					} else {
																						v532 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v156, v165, v174, v525, v526, v527);
																						if ((!v532)) {
																							(v537, v538, v539, v540) = (v506, v507, v508, v509);
																							break 'b188;
																						} else {
																							if v522 {
																								'b218: {
																									v550 = (((v101.wrapping_add((((5u32.wrapping_add(((v527.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v551 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v521, v87, v550);
																									v553 = (((v551.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									v554 = (v553 == 810440018u32);
																									v555 = bsl_r(v521, splat(if v554 { u32::MAX } else { 0 }), v506);
																									v556 = v554;
																									if v556 {
																										v560 = (((v551.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v561 = bsl_r(v521, splat(v560 as u32), v507);
																										v565 = v561;
																										break 'b218;
																									} else {
																										v563 = bsl_r(v521, splat(0u32 as u32), v507);
																										v565 = v563;
																										break 'b218;
																									}
																								}
																								(v567, v568) = (v521, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v569 = any(&v567);
																										if v569 {
																											v581 = clt_r(v568, mul_r(splat(2u32 as u32), v565));
																											v582 = and_r(v567, v581);
																											v583 = any(&v582);
																											if v583 {
																												v587 = bsl_r(v582, mul_r(v568, splat(2u32 as u32)), v568);
																												v588 = bic_r(v582, v246);
																												(v567, v568) = (v588, v587);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v571 = bic_r(v521, v246);
																									v573 = bsl_r(v571, add_r(v508, splat(1u32 as u32)), v508);
																									v577 = bsl_r(v571, add_r(v509, mul_r(splat(4u32 as u32), add_r(v568, v565))), v509);
																									(v537, v538, v539, v540) = (v555, v565, v573, v577);
																									break 'b188;
																								}
																							} else {
																								(v537, v538, v539, v540) = (v506, v507, v508, v509);
																								break 'b188;
																							}
																						}
																					}
																				}
																				v541 = bic_r(v521, v246);
																				v542 = any(&v541);
																				if v542 {
																					v592 = bsl_r(v541, add_r(v505, splat(1u32 as u32)), v505);
																					(v504, v505, v506, v507, v508, v509) = (v541, v592, v537, v538, v539, v540);
																					continue 'l149;
																				} else {
																					(v512, v513, v514, v515) = (v537, v538, v539, v540);
																					break 'b168;
																				}
																			} else {
																				(v512, v513, v514, v515) = (v506, v507, v508, v509);
																				break 'b168;
																			}
																		} else {
																			(v512, v513, v514, v515) = (v506, v507, v508, v509);
																			break 'b168;
																		}
																	}
																	v516 = bic_r(v476, v246);
																	v517 = any(&v516);
																	if v517 {
																		v596 = bsl_r(v516, add_r(v460, splat(1u32 as u32)), v460);
																		(v459, v460, v461, v462, v463, v464, v465, v466) = (v516, v596, v487, v496, v512, v513, v514, v515);
																		continue 'l116;
																	} else {
																		(v469, v470) = (v514, v515);
																		break 'b142;
																	}
																}
															} else {
																(v469, v470) = (v465, v466);
																break 'b142;
															}
														} else {
															(v469, v470) = (v465, v466);
															break 'b142;
														}
													}
													v471 = bic_r(v438, v246);
													v472 = any(&v471);
													if v472 {
														'b169: {
															v600 = cgt_r(v469, splat(8u32 as u32));
															v601 = and_r(v471, v600);
															v602 = any(&v601);
															if v602 {
																{ let a = [(v251.wrapping_add(324u64) as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v601); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v607 = v112.wrapping_add(360u64);
																(((v607 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v610 = orr_r(v246, v601);
																v613 = v610;
																break 'b169;
															} else {
																v613 = v246;
																break 'b169;
															}
														}
														v614 = bic_r(v471, v613);
														v615 = any(&v614);
														if v615 {
															v618 = (l64(cat_w(v470, R([vdupq_n_u32(0); 1])))[first(&v614) & 7] as u64);
															v619 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v614, v112, 15u32, v618);
															if ((!v619)) {
																v623 = orr_r(v613, v614);
																v269 = v623;
																break 'b36;
															} else {
																if v615 {
																	v626 = (((v181 as u64)) as *const u32).read_unaligned();
																	v627 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v614, v87, v626);
																	(v630, v631) = (v614, splat(0u32 as u32));
																	'l213: loop {
																		'b226: {
																			v632 = any(&v630);
																			if v632 {
																				v645 = clt_r(v631, v435);
																				v646 = and_r(v630, v645);
																				v647 = any(&v646);
																				if v647 {
																					v651 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v631));
																					{ let i = words1(v651); stj_u32(v646, splat(0u32 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v655 = bic_r(v646, v613);
																					v656 = any(&v655);
																					if v656 {
																						v660 = bsl_r(v655, add_r(v631, splat(1u32 as u32)), v631);
																						(v630, v631) = (v655, v660);
																						continue 'l213;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		v634 = bic_r(v614, v613);
																		if any(&v634) { (((v627.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v435)[last(&v634)] as u32)); }
																		v637 = (words1(v440)[first(&v634) & 7] as u32);
																		if any(&v634) { (((v627.wrapping_add(((v637 as u64))) as u64)) as *mut u32).write_unaligned((words1(v469)[last(&v634)] as u32)); }
																		v642 = v637.wrapping_add(4u32).wrapping_add(160u32);
																		(v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v634, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(v642 as u32));
																		'l232: loop {
																			'b243: {
																				v672 = any(&v663);
																				if v672 {
																					v678 = clt_r(v664, splat(v445 as u32));
																					v679 = and_r(v663, v678);
																					v680 = any(&v679);
																					if v680 {
																						v684 = (((v156.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
																						v686 = add_r(splat(v684 as u32), mul_r(splat(4u32 as u32), v664));
																						v689 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v679, v686), 1);
																						v690 = bsl_r(v679, v689, v665);
																						v691 = (words1(v690)[first(&v679) & 7] as u32);
																						v693 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v698 = (((v156.wrapping_add(((v693.wrapping_add(4u32.wrapping_mul(v691)) as u64))) as u64)) as *const u32).read_unaligned();
																						v699 = bsl_r(v679, splat(v698 as u32), v666);
																						v700 = v698;
																						v704 = (((v156.wrapping_add(((v700.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v707, v708, v709, v710, v711, v712, v713) = (v679, splat(1u32 as u32), v667, v668, v669, v670, v671);
																						'l246: loop {
																							'b253: {
																								v714 = any(&v707);
																								if v714 {
																									v725 = clt_r(v708, splat(v704 as u32));
																									v726 = and_r(v707, v725);
																									v727 = any(&v726);
																									if v727 {
																										'b258: {
																											v730 = (words1(v664)[first(&v726) & 7] as u32);
																											v731 = (words1(v708)[first(&v726) & 7] as u32);
																											v732 = i00e2657134b7a0de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v156, v165, v174, v730, v731);
																											if ((v732 == 0u32)) {
																												(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																												break 'b258;
																											} else {
																												v737 = ica87b559975af0f4(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v156, v165, v174, v730, v731, v732);
																												if ((!v737)) {
																													(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																													break 'b258;
																												} else {
																													if v727 {
																														'b267: {
																															v750 = v732.wrapping_sub(1u32);
																															v751 = (v750 & 255u32);
																															v752 = bsl_r(v726, v440, v709);
																															v753 = (words1(v752)[first(&v726) & 7] as u32);
																															v754 = v753.wrapping_add(4u32);
																															v756 = add_r(splat(v754 as u32), mul_r(splat(20u32 as u32), v710));
																															v761 = (((v101.wrapping_add((((5u32.wrapping_add(v751) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v762 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v726, v87, v761);
																															v764 = (((v762.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															v765 = (v764 == 810440018u32);
																															v766 = bsl_r(v726, splat(if v765 { u32::MAX } else { 0 }), v711);
																															v767 = v765;
																															if v767 {
																																v771 = (((v762.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v772 = bsl_r(v726, splat(v771 as u32), v712);
																																v776 = v772;
																																break 'b267;
																															} else {
																																v774 = bsl_r(v726, splat(0u32 as u32), v712);
																																v776 = v774;
																																break 'b267;
																															}
																														}
																														(v778, v779) = (v726, splat(16u32 as u32));
																														'l268: loop {
																															'b273: {
																																v780 = any(&v778);
																																if v780 {
																																	v809 = clt_r(v779, mul_r(splat(2u32 as u32), v776));
																																	v810 = and_r(v778, v809);
																																	v811 = any(&v810);
																																	if v811 {
																																		v815 = bsl_r(v810, mul_r(v779, splat(2u32 as u32)), v779);
																																		v816 = bic_r(v810, v613);
																																		(v778, v779) = (v816, v815);
																																		continue 'l268;
																																	} else {
																																		break 'b273;
																																	}
																																} else {
																																	break 'b273;
																																}
																															}
																															v782 = bic_r(v726, v613);
																															v783 = add_r(v756, splat(0u32 as u32));
																															{ let i = words1(v783); stj_u32(v782, splat(v751 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v787 = add_r(v756, splat(4u32 as u32));
																															v789 = add64(splat64(v627 as u64), cat_w(v787, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v787); stj_u32(v782, splat(v750.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v792 = add_r(v756, splat(8u32 as u32));
																															{ let i = words1(v792); stj_u32(v782, v779, |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v796 = add_r(v756, splat(12u32 as u32));
																															{ let i = words1(v796); stj_u32(v782, v713, |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v800 = add_r(v756, splat(16u32 as u32));
																															v802 = add64(splat64(v627 as u64), cat_w(v800, R([vdupq_n_u32(0); 1])));
																															{ let i = words1(v800); stj_u32(v782, add_r(v713, mul_r(splat(4u32 as u32), v779)), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v819, v820) = (v782, splat(0u32 as u32));
																															'l274: loop {
																																'b279: {
																																	v821 = any(&v819);
																																	if v821 {
																																		v832 = clt_r(v820, v779);
																																		v833 = and_r(v819, v832);
																																		v834 = any(&v833);
																																		if v834 {
																																			v838 = add_r(v713, mul_r(splat(4u32 as u32), v820));
																																			{ let i = words1(v838); stj_u32(v833, splat(0u32 as u32), |j| ((0u64.wrapping_add((v627 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v842 = bic_r(v833, v613);
																																			v843 = any(&v842);
																																			if v843 {
																																				v847 = bsl_r(v842, add_r(v820, splat(1u32 as u32)), v820);
																																				(v819, v820) = (v842, v847);
																																				continue 'l274;
																																			} else {
																																				break 'b279;
																																			}
																																		} else {
																																			break 'b279;
																																		}
																																	} else {
																																		break 'b279;
																																	}
																																}
																																v823 = bic_r(v782, v613);
																																v827 = bsl_r(v823, add_r(v713, mul_r(splat(4u32 as u32), add_r(v779, v776))), v713);
																																v829 = bsl_r(v823, add_r(v710, splat(1u32 as u32)), v710);
																																(v742, v743, v744, v745, v746) = (v752, v829, v766, v776, v827);
																																break 'b258;
																															}
																														}
																													} else {
																														(v742, v743, v744, v745, v746) = (v709, v710, v711, v712, v713);
																														break 'b258;
																													}
																												}
																											}
																										}
																										v747 = bic_r(v726, v613);
																										v748 = any(&v747);
																										if v748 {
																											v851 = bsl_r(v747, add_r(v708, splat(1u32 as u32)), v708);
																											(v707, v708, v709, v710, v711, v712, v713) = (v747, v851, v742, v743, v744, v745, v746);
																											continue 'l246;
																										} else {
																											(v716, v717, v718, v719, v720) = (v742, v743, v744, v745, v746);
																											break 'b253;
																										}
																									} else {
																										(v716, v717, v718, v719, v720) = (v709, v710, v711, v712, v713);
																										break 'b253;
																									}
																								} else {
																									(v716, v717, v718, v719, v720) = (v709, v710, v711, v712, v713);
																									break 'b253;
																								}
																							}
																							v721 = bic_r(v679, v613);
																							v722 = any(&v721);
																							if v722 {
																								v855 = bsl_r(v721, add_r(v664, splat(1u32 as u32)), v664);
																								(v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v721, v855, v690, v699, v716, v717, v718, v719, v720);
																								continue 'l232;
																							} else {
																								break 'b243;
																							}
																						}
																					} else {
																						break 'b243;
																					}
																				} else {
																					break 'b243;
																				}
																			}
																			v674 = bic_r(v634, v613);
																			v675 = any(&v674);
																			if v675 {
																				(((v251.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v435)[last(&v674)] as u32));
																				v269 = v613;
																				break 'b36;
																			} else {
																				v269 = v613;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v269 = v613;
																	break 'b36;
																}
															}
														} else {
															v269 = v613;
															break 'b36;
														}
													} else {
														v269 = v246;
														break 'b36;
													}
												}
											}
										} else {
											v269 = v246;
											break 'b36;
										}
									}
								} else {
									v269 = v246;
									break 'b36;
								}
							} else {
								v269 = v246;
								break 'b36;
							}
						}
						v270 = bic_r(v247, v269);
						v271 = any(&v270);
						if v271 {
							'b52: {
								if v271 {
									(v864, v865, v866, v867) = (v270, splat(0u32 as u32), splat(v54 as u32), splat64(0u64 as u64));
									'l51: loop {
										(v875, v876, v877) = (v864, splat(0u32 as u32), splat(0u32 as u32));
										'l59: loop {
											'b78: {
												v878 = any(&v875);
												if v878 {
													v890 = clt_r(v876, splat(v176 as u32));
													v891 = and_r(v875, v890);
													v892 = any(&v891);
													if v892 {
														'b94: {
															v895 = (words1(v876)[first(&v891) & 7] as u32);
															v896 = i097160dc53e7b96d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v891, v87, v156, v159, v162, v165, v177, v168, v171, v895, v172, v174);
															v897 = (v896 != 4294967295u32);
															if v897 {
																v900 = i94fdf94bb93cd8d8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v891, v156, v165, v168, v895, v172);
																v902 = bsl_r(v891, ceq_r(splat(v900 as u32), v865), splat(if v897 { u32::MAX } else { 0 }));
																v905 = v902;
																break 'b94;
															} else {
																v905 = splat(if v897 { u32::MAX } else { 0 });
																break 'b94;
															}
														}
														'b117: {
															v906 = v905;
															v907 = and_r(v891, v906);
															v908 = any(&v907);
															if v908 {
																v910 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v907, v171, v896);
																v912 = bsl_r(v907, add_r(v877, splat(v910 as u32)), v877);
																v915 = v912;
																break 'b117;
															} else {
																v915 = v877;
																break 'b117;
															}
														}
														v916 = bic_r(v891, v269);
														v917 = any(&v916);
														if v917 {
															v920 = bsl_r(v916, add_r(v876, splat(1u32 as u32)), v876);
															(v875, v876, v877) = (v916, v920, v915);
															continue 'l59;
														} else {
															v880 = v915;
															break 'b78;
														}
													} else {
														v880 = v877;
														break 'b78;
													}
												} else {
													v880 = v877;
													break 'b78;
												}
											}
											'b97: {
												v881 = bic_r(v864, v269);
												v883 = ceq_r(v880, splat(0u32 as u32));
												v884 = and_r(v881, v883);
												v885 = bic_r(v881, v884);
												v886 = bic_r(v885, v269);
												v887 = any(&v886);
												if v887 {
													'b108: {
														v923 = add_r(splat(5u32 as u32), v865);
														v927 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v886, v923), 4);
														v928 = (words1(v927)[first(&v886) & 7] as u32);
														v929 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v886, v87, v928);
														v930 = (words1(v880)[first(&v886) & 7] as u32);
														v931 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v886, v929, v930);
														if ((v931 == 4294967295u32)) {
															v939 = bsl_r(v886, splat(268435455u32 as u32), v866);
															v943 = v939;
															break 'b108;
														} else {
															v941 = bsl_r(v886, splat(v931 as u32), v866);
															v943 = v941;
															break 'b108;
														}
													}
													(v945, v946, v947, v948) = (v886, splat(0u32 as u32), v943, v867);
													'l118: loop {
														v949 = any(&v945);
														if v949 {
															v952 = clt_r(v946, splat(v176 as u32));
															v953 = and_r(v945, v952);
															v954 = any(&v953);
															if v954 {
																'b161: {
																	v957 = (words1(v946)[first(&v953) & 7] as u32);
																	v958 = i097160dc53e7b96d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v953, v87, v156, v159, v162, v165, v177, v168, v171, v957, v172, v174);
																	v959 = (v958 == 4294967295u32);
																	if v959 {
																		v967 = splat(if v959 { u32::MAX } else { 0 });
																		break 'b161;
																	} else {
																		v963 = i94fdf94bb93cd8d8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v953, v156, v165, v168, v957, v172);
																		v965 = bsl_r(v953, cne_r(splat(v963 as u32), v865), splat(if v959 { u32::MAX } else { 0 }));
																		v967 = v965;
																		break 'b161;
																	}
																}
																'b182: {
																	v968 = v967;
																	v969 = bic_r(v953, v968);
																	v970 = any(&v969);
																	if v970 {
																		v972 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v969, v171, v958);
																		v974 = bsl_r(v969, splat(if ((v972 == 0u32)) { u32::MAX } else { 0 }), v967);
																		v977 = v974;
																		break 'b182;
																	} else {
																		v977 = v967;
																		break 'b182;
																	}
																}
																'b206: {
																	v978 = v977;
																	v979 = and_r(v953, v978);
																	v980 = bic_r(v953, v979);
																	v981 = bic_r(v980, v269);
																	v982 = any(&v981);
																	if v982 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v958).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v947)[last(&v981)] as u32));
																		v992 = cne_r(v947, splat(268435455u32 as u32));
																		v993 = and_r(v981, v992);
																		v994 = any(&v993);
																		if v994 {
																			v1002 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v171, v958);
																			v1004 = bsl_r(v993, add_r(v947, splat(v1002 as u32)), v947);
																			v1005 = icecd4b974ad6b926(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v171, v958);
																			v1008 = bsl_w(v993, add64(v948, splat64(((v1005 as u64)) as u64)), v948);
																			(v997, v998) = (v1004, v1008);
																			break 'b206;
																		} else {
																			(v997, v998) = (v947, v948);
																			break 'b206;
																		}
																	} else {
																		(v997, v998) = (v947, v948);
																		break 'b206;
																	}
																}
																v999 = bic_r(v953, v269);
																v1000 = any(&v999);
																if v1000 {
																	v1012 = bsl_r(v999, add_r(v946, splat(1u32 as u32)), v946);
																	(v945, v946, v947, v948) = (v999, v1012, v997, v998);
																	continue 'l118;
																} else {
																	(v935, v936) = (v943, v998);
																	break 'b97;
																}
															} else {
																(v935, v936) = (v943, v948);
																break 'b97;
															}
														} else {
															(v935, v936) = (v943, v948);
															break 'b97;
														}
													}
												} else {
													(v935, v936) = (v866, v867);
													break 'b97;
												}
											}
											v937 = any(&v881);
											if v937 {
												v1016 = bsl_r(v881, add_r(v865, splat(1u32 as u32)), v865);
												if v937 {
													v1019 = (words1(v1016)[first(&v881) & 7] as u32);
													if ((v1019 < 8u32)) {
														(v864, v865, v866, v867) = (v881, v1016, v935, v936);
														continue 'l51;
													} else {
														v869 = v936;
														break 'b52;
													}
												} else {
													v869 = v936;
													break 'b52;
												}
											} else {
												v869 = v936;
												break 'b52;
											}
										}
									}
								} else {
									v869 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							v870 = bic_r(v270, v269);
							v871 = any(&v870);
							if v871 {
								(v1027, v1028, v1029, v1030, v1031) = (v870, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v200 as u32));
								'l69: loop {
									'b89: {
										v1032 = any(&v1027);
										if v1032 {
											v1039 = clt_r(v1028, splat(v176 as u32));
											v1040 = and_r(v1027, v1039);
											v1041 = any(&v1040);
											if v1041 {
												'b111: {
													v1044 = (words1(v1028)[first(&v1040) & 7] as u32);
													v1045 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1040, v156, v165, v168, v1044, v172, v174);
													v1046 = (v1045 == 4294967295u32);
													if v1046 {
														v1054 = splat(if v1046 { u32::MAX } else { 0 });
														break 'b111;
													} else {
														v1050 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1040, v156, v165, v168, v1044, v172);
														v1052 = bsl_r(v1040, splat(if ((!v1050)) { u32::MAX } else { 0 }), splat(if v1046 { u32::MAX } else { 0 }));
														v1054 = v1052;
														break 'b111;
													}
												}
												'b134: {
													v1055 = v1054;
													v1056 = and_r(v1040, v1055);
													v1057 = bic_r(v1040, v1056);
													v1058 = bic_r(v1057, v269);
													v1059 = any(&v1058);
													if v1059 {
														v1062 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v1063 = bsl_r(v1058, splat(v1062 as u32), v1029);
														v1064 = v1062;
														v1069 = bsl_r(v1058, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1064 as u32), v1028), splat(3u32 as u32)))), v1030);
														v1070 = (words1(v1069)[first(&v1058) & 7] as u32);
														v1072 = v168.wrapping_add(((v1070 as u64)));
														(((v1072 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1031))[last(&v1058)] as u32));
														v1076 = bsl_r(v1058, add_r(v1031, splat(1u32 as u32)), v1031);
														(v1079, v1080, v1081) = (v1063, v1069, v1076);
														break 'b134;
													} else {
														(v1079, v1080, v1081) = (v1029, v1030, v1031);
														break 'b134;
													}
												}
												v1082 = bic_r(v1040, v269);
												v1083 = any(&v1082);
												if v1083 {
													v1086 = bsl_r(v1082, add_r(v1028, splat(1u32 as u32)), v1028);
													(v1027, v1028, v1029, v1030, v1031) = (v1082, v1086, v1079, v1080, v1081);
													continue 'l69;
												} else {
													v1034 = v1081;
													break 'b89;
												}
											} else {
												v1034 = v1031;
												break 'b89;
											}
										} else {
											v1034 = v1031;
											break 'b89;
										}
									}
									v1035 = bic_r(v870, v269);
									v1036 = any(&v1035);
									if v1036 {
										'b124: {
											(((v251.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v1034)[last(&v1035)] as u32));
											if v1036 {
												(v1093, v1094, v1095, v1096, v1097, v1098) = (v1035, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v869);
												'l123: loop {
													(v1106, v1107, v1108) = (v1093, splat(0u32 as u32), splat(0u32 as u32));
													'l135: loop {
														'b156: {
															v1109 = any(&v1106);
															if v1109 {
																v1121 = clt_r(v1107, splat(v176 as u32));
																v1122 = and_r(v1106, v1121);
																v1123 = any(&v1122);
																if v1123 {
																	'b172: {
																		v1126 = (words1(v1107)[first(&v1122) & 7] as u32);
																		v1127 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1122, v156, v165, v168, v1126, v172, v174);
																		v1128 = ceq_r(splat(v1127 as u32), v1094);
																		v1129 = v1128;
																		v1130 = and_r(v1122, v1129);
																		v1131 = any(&v1130);
																		if v1131 {
																			v1134 = (words1(v1107)[first(&v1130) & 7] as u32);
																			v1135 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1130, v156, v165, v168, v1134, v172);
																			v1137 = bsl_r(v1130, splat(if ((!v1135)) { u32::MAX } else { 0 }), v1128);
																			v1140 = v1137;
																			break 'b172;
																		} else {
																			v1140 = v1128;
																			break 'b172;
																		}
																	}
																	v1141 = v1140;
																	v1142 = and_r(v1122, v1141);
																	v1144 = bsl_r(v1142, add_r(v1108, splat(1u32 as u32)), v1108);
																	v1145 = bic_r(v1122, v269);
																	v1146 = any(&v1145);
																	if v1146 {
																		v1149 = bsl_r(v1145, add_r(v1107, splat(1u32 as u32)), v1107);
																		(v1106, v1107, v1108) = (v1145, v1149, v1144);
																		continue 'l135;
																	} else {
																		v1111 = v1144;
																		break 'b156;
																	}
																} else {
																	v1111 = v1108;
																	break 'b156;
																}
															} else {
																v1111 = v1108;
																break 'b156;
															}
														}
														'b175: {
															v1112 = bic_r(v1093, v269);
															v1114 = ceq_r(v1111, splat(0u32 as u32));
															v1115 = and_r(v1112, v1114);
															v1116 = bic_r(v1112, v1115);
															v1117 = bic_r(v1116, v269);
															v1118 = any(&v1117);
															if v1118 {
																'b185: {
																	v1152 = add_r(splat(5u32 as u32), v1094);
																	v1156 = ld_u32((0u64.wrapping_add((v101 as u64))) as *const u8, ix_on(v1117, v1152), 4);
																	v1157 = (words1(v1156)[first(&v1117) & 7] as u32);
																	v1158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1117, v87, v1157);
																	v1159 = (words1(v1111)[first(&v1117) & 7] as u32);
																	v1160 = i3d9de2e8f4eaa255(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1117, v1158, v1159);
																	if ((v1160 == 4294967295u32)) {
																		v1170 = bsl_r(v1117, splat(268435455u32 as u32), v1095);
																		v1174 = v1170;
																		break 'b185;
																	} else {
																		v1172 = bsl_r(v1117, splat(v1160 as u32), v1095);
																		v1174 = v1172;
																		break 'b185;
																	}
																}
																(v1176, v1177, v1178, v1179, v1180, v1181) = (v1117, splat(0u32 as u32), v1096, v1097, v1174, v1098);
																'l195: loop {
																	v1182 = any(&v1176);
																	if v1182 {
																		v1185 = clt_r(v1177, splat(v176 as u32));
																		v1186 = and_r(v1176, v1185);
																		v1187 = any(&v1186);
																		if v1187 {
																			'b227: {
																				v1190 = (words1(v1177)[first(&v1186) & 7] as u32);
																				v1191 = i62748fc48f4a8930(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1186, v156, v165, v168, v1190, v172, v174);
																				v1192 = cne_r(splat(v1191 as u32), v1094);
																				v1193 = v1192;
																				v1194 = bic_r(v1186, v1193);
																				v1195 = any(&v1194);
																				if v1195 {
																					v1198 = (words1(v1177)[first(&v1194) & 7] as u32);
																					v1199 = i5c8b56ad46329ba5(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1194, v156, v165, v168, v1198, v172);
																					v1200 = bsl_r(v1194, splat(if v1199 { u32::MAX } else { 0 }), v1192);
																					v1203 = v1200;
																					break 'b227;
																				} else {
																					v1203 = v1192;
																					break 'b227;
																				}
																			}
																			'b240: {
																				v1204 = v1203;
																				v1205 = and_r(v1186, v1204);
																				v1206 = bic_r(v1186, v1205);
																				v1207 = bic_r(v1206, v269);
																				v1208 = any(&v1207);
																				if v1208 {
																					v1211 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1212 = bsl_r(v1207, splat(v1211 as u32), v1178);
																					v1213 = v1211;
																					v1218 = bsl_r(v1207, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1213 as u32), v1177), splat(3u32 as u32)))), v1179);
																					v1219 = (words1(v1218)[first(&v1207) & 7] as u32);
																					v1221 = v168.wrapping_add(((v1219 as u64)));
																					(((v1221 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1180))[last(&v1207)] as u32));
																					v1225 = cne_r(v1180, splat(268435455u32 as u32));
																					v1226 = and_r(v1207, v1225);
																					v1228 = bsl_r(v1226, add_r(v1180, splat(1u32 as u32)), v1180);
																					v1230 = bsl_w(v1226, add64(v1181, splat64(1u64 as u64)), v1181);
																					(v1233, v1234, v1235, v1236) = (v1212, v1218, v1228, v1230);
																					break 'b240;
																				} else {
																					(v1233, v1234, v1235, v1236) = (v1178, v1179, v1180, v1181);
																					break 'b240;
																				}
																			}
																			v1237 = bic_r(v1186, v269);
																			v1238 = any(&v1237);
																			if v1238 {
																				v1241 = bsl_r(v1237, add_r(v1177, splat(1u32 as u32)), v1177);
																				(v1176, v1177, v1178, v1179, v1180, v1181) = (v1237, v1241, v1233, v1234, v1235, v1236);
																				continue 'l195;
																			} else {
																				(v1164, v1165, v1166, v1167) = (v1174, v1233, v1234, v1236);
																				break 'b175;
																			}
																		} else {
																			(v1164, v1165, v1166, v1167) = (v1174, v1178, v1179, v1181);
																			break 'b175;
																		}
																	} else {
																		(v1164, v1165, v1166, v1167) = (v1174, v1178, v1179, v1181);
																		break 'b175;
																	}
																}
															} else {
																(v1164, v1165, v1166, v1167) = (v1095, v1096, v1097, v1098);
																break 'b175;
															}
														}
														v1168 = any(&v1112);
														if v1168 {
															v1245 = bsl_r(v1112, add_r(v1094, splat(1u32 as u32)), v1094);
															if v1168 {
																v1248 = (words1(v1245)[first(&v1112) & 7] as u32);
																if ((v1248 < 8u32)) {
																	(v1093, v1094, v1095, v1096, v1097, v1098) = (v1112, v1245, v1164, v1165, v1166, v1167);
																	continue 'l123;
																} else {
																	v1100 = v1167;
																	break 'b124;
																}
															} else {
																v1100 = v1167;
																break 'b124;
															}
														} else {
															v1100 = v1167;
															break 'b124;
														}
													}
												}
											} else {
												v1100 = v869;
												break 'b124;
											}
										}
										v1101 = bic_r(v1035, v269);
										v1102 = any(&v1101);
										if v1102 {
											v1254 = v251.wrapping_add(344u64);
											v1255 = (((v1254 as u64)) as *const u64).read_unaligned();
											(((v1254 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1255 as u64), v1100))[last(&v1101)] as u64));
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
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab844ef5ce820fd(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v23: bool;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v145: R<2>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v159: bool;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v188: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v161: R<2>;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v184: R<1>;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v23 = false;
		v24 = (l64(a0)[first(&v8) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
			v31 = add64(v30, splat64(432u64 as u64));
			v33 = lda_u32(add64(v31, splat64(24u64 as u64)), v8);
			(v39, v40, v41, v42, v43) = (v8, splat(0u32 as u32), splat(v13 as u32), v11, splat(if v23 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, v33);
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							v58 = add_r(splat(64u32 as u32), mul_r(v40, splat(16u32 as u32)));
							v62 = lda_u32(add64(v31, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v53);
							v67 = lda_u64(add64(v30, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v40)), R([vdupq_n_u32(0); 1]))), v53);
							v70 = lda_u32(add64(v31, cat_w(v58, R([vdupq_n_u32(0); 1]))), v53);
							v72 = cne_r(and_r(v70, splat(16u32 as u32)), splat(0u32 as u32));
							v73 = v72;
							v74 = and_r(v53, v73);
							v75 = add64(a0, splat64(300u64 as u64));
							v76 = lda_u32(v75, v74);
							v78 = and_r(v72, ceq_r(v62, v76));
							v80 = and_r(v78, ne64(v67, splat64(0u64 as u64)));
							(v83, v84, v85, v86) = (v53, splat(0u32 as u32), v80, v41);
							'l10: loop {
								'b15: {
									v87 = any(&v83);
									if v87 {
										v101 = and_r(clt_r(v84, v62), v85);
										v102 = and_r(v83, v101);
										v103 = any(&v102);
										if v103 {
											v110 = lda_u8(add64(v31, cat_w(add_r(add_r(v58, splat(8u32 as u32)), v84), R([vdupq_n_u32(0); 1]))), v102);
											v111 = v110;
											v113 = lda_u64(add64(a0, splat64(280u64 as u64)), v102);
											v119 = bsl_r(v102, and_r((lo::<1, 2>(shrv64(v113, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v84), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v86);
											v121 = bsl_r(v102, ceq_r(v111, v119), v85);
											v122 = bic_r(v102, v42);
											v123 = any(&v122);
											if v123 {
												v127 = bsl_r(v122, add_r(v84, splat(1u32 as u32)), v84);
												(v83, v84, v85, v86) = (v122, v127, v121, v119);
												continue 'l10;
											} else {
												(v89, v90) = (v121, v119);
												break 'b15;
											}
										} else {
											(v89, v90) = (v85, v86);
											break 'b15;
										}
									} else {
										(v89, v90) = (v85, v86);
										break 'b15;
									}
								}
								'b22: {
									v91 = bic_r(v53, v42);
									v93 = ceq_r(v89, R([vdupq_n_u32(0); 1]));
									v94 = and_r(v91, v93);
									v95 = bic_r(v91, v94);
									v96 = bic_r(v95, v42);
									v97 = any(&v96);
									if v97 {
										'b24: {
											v130 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, a0, 0u32);
											v131 = lda_u32(v75, v96);
											v133 = cgt_r(v131, splat(1u32 as u32));
											v134 = and_r(v96, v133);
											v135 = any(&v134);
											if v135 {
												(v156, v157, v158) = (v134, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v159 = any(&v156);
														if v159 {
															v167 = lda_u32(v75, v156);
															v169 = clt_r(v157, v167);
															v170 = and_r(v156, v169);
															v171 = any(&v170);
															if v171 {
																v174 = (words1(v157)[first(&v170) & 7] as u32);
																v175 = i2c3e85ff0a42e956(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, a0, v174);
																v177 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v170, 0u64, 0u32, v158, v175);
																v178 = bsl_w(v170, v177, v158);
																v179 = bic_r(v170, v42);
																v180 = any(&v179);
																if v180 {
																	v184 = bsl_r(v179, add_r(v157, splat(1u32 as u32)), v157);
																	(v156, v157, v158) = (v179, v184, v178);
																	continue 'l23;
																} else {
																	v161 = v178;
																	break 'b31;
																}
															} else {
																v161 = v158;
																break 'b31;
															}
														} else {
															v161 = v158;
															break 'b31;
														}
													}
													v162 = bic_r(v134, v42);
													v163 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, 0u64, 0u32, v161, 24301u64);
													v165 = bsl_w(v162, v163, v130);
													v145 = v165;
													break 'b24;
												}
											} else {
												v145 = v130;
												break 'b24;
											}
										}
										v146 = lo::<1, 2>(v67);
										v148 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, 0u64, 0u32, v145);
										v149 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v96, v30, v146, v148);
										v151 = ceq_r(v149, splat(0u32 as u32));
										v152 = and_r(v96, v151);
										v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v43);
										v154 = orr_r(v42, v152);
										(v138, v139) = (v154, v153);
										break 'b22;
									} else {
										(v138, v139) = (v42, v43);
										break 'b22;
									}
								}
								v140 = bic_r(v53, v138);
								v141 = any(&v140);
								if v141 {
									v188 = bsl_r(v140, add_r(v40, splat(1u32 as u32)), v40);
									(v39, v40, v41, v42, v43) = (v140, v188, v90, v138, v139);
									continue 'l3;
								} else {
									(v46, v47) = (v138, v139);
									break 'b9;
								}
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v8, v46);
				v49 = bsl_r(v48, splat(if true { u32::MAX } else { 0 }), v47);
				v37 = v49;
				break 'b4;
			}
		} else {
			v35 = i88bc9c8f299f0660(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v24, a1);
			v37 = v35;
			break 'b4;
		}
	}
	return v37;
}

/// `wave_retract_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab41d1c39d636f5b(cx: Cx) {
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
	i7f1ddcea656f1552(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab86a3d8f4a6e1c3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v50: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v60: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v84: R<1>;
	'b5: {
		v2 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v2) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = (l64(a1)[first(&v2) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v2, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v27 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
				v31 = lda_u32(add64(a1, cat_w(add_r(v27, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v32 = add_r(v27, splat(8u32 as u32));
				v36 = lda_u8(add64(a1, cat_w(add_r(v32, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v38 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v36);
				v40 = cgt_r(v31, splat(1u32 as u32));
				v41 = and_r(v2, v40);
				v42 = any(&v41);
				if v42 {
					(v54, v55, v56, v57) = (v41, splat(0u32 as u32), splat64(2611923443488327891u64 as u64), splat(v10 as u32));
					'l6: loop {
						'b12: {
							v58 = any(&v54);
							if v58 {
								v66 = clt_r(v55, v31);
								v67 = and_r(v54, v66);
								v68 = any(&v67);
								if v68 {
									v74 = lda_u8(add64(a1, cat_w(add_r(v32, v55), R([vdupq_n_u32(0); 1]))), v67);
									v76 = bsl_r(v67, v74, v57);
									v77 = i6daa17e88e9a596a(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, a0, a3, v76);
									v79 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v67, 0u64, 0u32, v56, v77);
									v80 = bsl_w(v67, v79, v56);
									if v68 {
										v84 = bsl_r(v67, add_r(v55, splat(1u32 as u32)), v55);
										(v54, v55, v56, v57) = (v67, v84, v80, v76);
										continue 'l6;
									} else {
										v60 = v80;
										break 'b12;
									}
								} else {
									v60 = v56;
									break 'b12;
								}
							} else {
								v60 = v56;
								break 'b12;
							}
						}
						v61 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v41, 0u64, 0u32, v60, 24301u64);
						v63 = bsl_w(v41, v61, v38);
						v50 = v63;
						break 'b7;
					}
				} else {
					v50 = v38;
					break 'b7;
				}
			}
			v52 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v50);
			v46 = v52;
			break 'b5;
		} else {
			v44 = i11d945cd3fd94dbd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, v19, a2, a3);
			v46 = v44;
			break 'b5;
		}
	}
	return v46;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabcb4032627364bb(cx: Cx) {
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
	i3acd6b45beb7c874(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabe9aee5fa842d7a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, a1, splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v25 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v20, 80);
					v30 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v31 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

