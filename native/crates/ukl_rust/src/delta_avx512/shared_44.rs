//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcac1157f299e3c9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v15: i64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: u32;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v24: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v15 = 0i64;
	(v17, v18, v19, v20, v21) = (v1, splat(12u32 as u32), splat(v7 as u32), v8, splat64(v15 as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v17);
			if v22 {
				v28 = clt_r(v18, a2);
				v29 = and_r(v17, v28);
				v30 = any(&v29);
				if v30 {
					v35 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
					v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v35), 1);
					(v41, v42, v43, v44, v45) = (v29, 0u32, v19, v20, v21);
					'l7: loop {
						'b12: {
							v46 = any(&v41);
							if v46 {
								v58 = clt_r(splat(v42 as u32), v38);
								v59 = and_r(v41, v58);
								v60 = any(&v59);
								if v60 {
									'b17: {
										v63 = add_r(v18, splat(8u32 as u32));
										v65 = add_r(v63, splat(4u32.wrapping_mul(v42) as u32));
										v67 = cge_r(v65, a2);
										v68 = and_r(v59, v67);
										v69 = bsl_r(v68, splat(4294967295u32 as u32), v43);
										v70 = orr_r(v44, v68);
										v71 = bic_r(v59, v70);
										v72 = any(&v71);
										if v72 {
											'b18: {
												v76 = add_r(a1, mul_r(splat(4u32 as u32), v65));
												v79 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v76), 1);
												v80 = ceq_r(v79, splat(1u32 as u32));
												v81 = v80;
												v82 = and_r(v71, v81);
												v83 = any(&v82);
												if v83 {
													v94 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v65, splat(2u32 as u32))));
													v97 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v94), 1);
													v98 = cat_w(v97, R([vdupq_n_u32(0); 1]));
													v99 = add_r(v94, splat(4u32 as u32));
													v102 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
													v107 = bsl_w(v82, orr_r(v98, shl64(cat_w(v102, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v45);
													v109 = bsl_r(v82, eq64(v107, a3), v80);
													(v112, v113) = (v109, v107);
													break 'b18;
												} else {
													(v112, v113) = (v80, v45);
													break 'b18;
												}
											}
											v114 = v112;
											v115 = and_r(v71, v114);
											v116 = bsl_r(v115, v65, v69);
											v117 = orr_r(v70, v115);
											(v86, v87, v88) = (v117, v116, v113);
											break 'b17;
										} else {
											(v86, v87, v88) = (v70, v69, v45);
											break 'b17;
										}
									}
									v89 = bic_r(v59, v86);
									v90 = any(&v89);
									if v90 {
										v119 = v42.wrapping_add(1u32);
										(v41, v42, v43, v44, v45) = (v89, v119, v87, v86, v88);
										continue 'l7;
									} else {
										(v48, v49, v50) = (v86, v87, v88);
										break 'b12;
									}
								} else {
									(v48, v49, v50) = (v44, v43, v45);
									break 'b12;
								}
							} else {
								(v48, v49, v50) = (v44, v43, v45);
								break 'b12;
							}
						}
						v51 = bic_r(v29, v48);
						v55 = bsl_r(v51, add_r(v18, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v38))), v18);
						(v17, v18, v19, v20, v21) = (v51, v55, v49, v48, v50);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v24 = bic_r(v1, v20);
		return bsl_r(v24, splat(4294967295u32 as u32), v19);
	}
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibccd7eebfb79327e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v50: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u64;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: R<1>;
	v10 = k;
	v50 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v10, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(16u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v10, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v10, v106);
		v108 = bic_r(v10, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v61, v146);
				v148 = i23c5ff05234d88b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v141, v122, v147, v125, v89, v135, 2u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v168 = (cx.fp as u64).wrapping_add(22784);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v75, v160, v163, 8u32, v165, v167);
						v170 = (cx.fp as u64).wrapping_add(28160);
						core::ptr::copy((v170 as u64) as *const u8, (v168 as u64) as *mut u8, 48);
						core::ptr::copy((v168 as u64) as *const u8, (v157 as u64) as *mut u8, 48);
						v173 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v122, v125, v89, v135);
						v174 = v173;
						v175 = and_r(v153, v174);
						v176 = bic_r(v153, v174);
						v177 = any(&v175);
						if v177 {
							v181 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v175, v61, v181);
							v185 = v182;
							break 'b17;
						} else {
							v185 = v50;
							break 'b17;
						}
					}
					'b20: {
						v186 = any(&v176);
						if v186 {
							v189 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v176, v61, v189);
							v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
							v194 = v191;
							break 'b20;
						} else {
							v194 = splat64(v185 as u64);
							break 'b20;
						}
					}
					v196 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v197 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v196);
					v199 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v199);
					v201 = (((v145 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v201);
					v203 = (((v158 as u64)) as *const u32).read_unaligned();
					v204 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, v61, v203);
					v206 = i77985988b741acc1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v197 as u64), splat64(v200 as u64), splat64(v202 as u64), splat64(v204 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 2u32, v194, and_r(v134, splat(268435455u32 as u32)));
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

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcec67fc4740c49a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i8959e1e072dcf390(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf754e960ddb900(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ifdca3be6c4edccc0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i9253a6faae75c185(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd416fc2529d4948(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words1(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words1(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words1(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words1(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `consolidate_pscan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd4fe779afd31cab(cx: Cx) {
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
	if2c76bb3c81df32c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd5eebd98ce7edce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i086bffa662bc231e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i91d4443f42724310(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v128, v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i7bdb8cecaed25c2f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v124, v125);
			v141 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v94, 352);
			i58274c114832b024(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd779f6dbb644542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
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

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd84c6eacd6b073d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe8c850931b00e3d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v28: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v53: R<1>;
	let mut v56: u32;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, 0u32, splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(splat(v23 as u32), v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = i0ddd6d2c58c73fe3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
					v44 = v43;
					v48 = bsl_r(v39, mul_r(eor_r(v25, (lo::<1, 2>(v44))), splat(2246822519u32 as u32)), v25);
					v53 = bsl_r(v39, mul_r(eor_r(v48, (lo::<1, 2>(shr64(v44, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v56 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v39, v56, v36, v53);
						continue 'l1;
					} else {
						v28 = v53;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `sk_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibebb5cfbfea26198(cx: Cx, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf48efb0361e7749(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, a5, a3, v58);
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
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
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
			i086bffa662bc231e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(65536), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(65536), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49152), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(49152), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(38656), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46080), 64);
			cpyb((cx.fp as u64).wrapping_add(46080), (cx.fp as u64).wrapping_add(34304), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(41984), 104);
			i91d4443f42724310(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v143, v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(71680), 104);
			cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(71680), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(41984), &v7, 104);
			iac450a45a0080d0b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v127, v139, a30, a31, a27, v77);
			i7786a6e3a5457fae(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v7, v127, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibf88dfe84470fd33(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i7fc16b1b05f9c199(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i840f804e51114fdd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibfb4215cfd795124(cx: Cx) {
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
	i21ec368b6352f2a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic017daad5cd740ed(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	v0 = k;
	v11 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v12 = 4u32.wrapping_mul(a3);
	return and_r(R(core::array::from_fn(|r| vshlq_u32(v11.0[r], vdupq_n_s32(-(((v12 as u32) % 32) as i32))))), splat(15u32 as u32));
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic048e803b008091c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u32;
	let mut v80: u32;
	let mut v84: u32;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: u32;
	'b3: {
		v2 = k;
		v14 = (cx.fp as u64).wrapping_add(7424);
		v15 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v17 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 208);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(7628);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v23, v25);
		v28 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (cx.fp as u64).wrapping_add(25088);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v14);
				v47 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 216);
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (cx.fp as u64).wrapping_add(32000);
				i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v14);
				core::ptr::copy((v47 as u64) as *const u8, (v50 as u64) as *mut u8, 216);
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = (cx.fp as u64).wrapping_add(7608);
				v69 = (((v68 as u64)) as *const u64).read_unaligned();
				v70 = id71bf637ff8772eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v69);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v72 = (((v33 as u64)) as *const u64).read_unaligned();
				v74 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v77 = v74.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v77)) {
					v80 = 1u32;
					'l9: loop {
						v81 = v80.wrapping_mul(2u32);
						v82 = any(&v2);
						if v82 {
							if ((v81 < v77)) {
								v80 = v81;
								continue 'l9;
							} else {
								v84 = v81;
								break 'b10;
							}
						} else {
							v84 = v81;
							break 'b10;
						}
					}
				} else {
					v84 = 1u32;
					break 'b10;
				}
			}
			v85 = v70.wrapping_mul(v84);
			if ((v67 > v85)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v85;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic118256139741625(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b5: {
		v1 = k;
		v6 = (cx.fp as u64).wrapping_add(3072);
		v7 = (cx.fp as u64).wrapping_add(11008);
		i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, 32u32);
		v9 = (cx.fp as u64).wrapping_add(40960);
		core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 248);
		v12 = iae5b9bdb2c3ebdca(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
		if ((v12 >= 2u64)) {
			if ((((a1 as u64)) <= v12)) {
				v19 = (cx.fp as u64).wrapping_add(19200);
				v20 = (cx.fp as u64).wrapping_add(21248);
				i1755e7fe17d6c244(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6, a1);
				v22 = (cx.fp as u64).wrapping_add(38912);
				core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
				v25 = (((v19 as u64)) as *const u32).read_unaligned();
				if ((v25 == 5u32)) {
					v36 = (cx.fp as u64).wrapping_add(23552);
					core::ptr::copy((v19 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v29 = (cx.fp as u64).wrapping_add(19200);
	ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v6);
	v31 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
	v33 = (cx.fp as u64).wrapping_add(23552);
	core::ptr::copy((v29 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
	return ;
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1fea6758bdca75f(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	ic3a81cba0448bb57(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2776bae7043fc29(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<2>;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v77: R<2>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v160: R<2>;
	let mut v155: u64;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: R<2>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: u64;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v94: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: R<2>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v165: i64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v177: R<2>;
	let mut v179: i64;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<2>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<2>;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v143: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v297: u64;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v334: R<2>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v404: R<2>;
	let mut v406: u64;
	let mut v409: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 1]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = lo::<1, 2>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<1, 2>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<1, 2>(cat_w(v59, R([vdupq_n_u32(0); 1]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = iaf50a313f1e82a51(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 1]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<1, 2>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<1, 2>(cat_w(v125, R([vdupq_n_u32(0); 1]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 1]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = lo::<1, 2>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<1, 2>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<1, 2>(cat_w(v191, R([vdupq_n_u32(0); 1]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v173 = shl64(mul64(v169, splat64(v165.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v177 = add64(splat64(v36 as u64), add64(v173, shr64(v168, (16u64 as u32) % 64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = add64(v177, splat64(v179 as u64));
						v182 = add64(v180, v160);
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 1]));
								v228 = mul64(v227, splat64(v220 as u64));
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = lo::<1, 2>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<1, 2>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<1, 2>(cat_w(v244, R([vdupq_n_u32(0); 1]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v240 as u64));
								v261 = (v34 as u64);
								v263 = add64(splat64(v225 as u64), mul64(v227, splat64(v261 as u64)));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v340 = (!0u64);
										v274 = v340;
										break 'b50;
									} else {
										v343 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v343;
										break 'b50;
									}
								}
							}
							v276 = lo::<1, 2>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<1, 2>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<1, 2>(cat_w(v278, R([vdupq_n_u32(0); 1]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<1, 2>(and_r(v294, splat64(127u64 as u64)));
							v297 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 1]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<1, 2>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<1, 2>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<1, 2>(cat_w(v318, R([vdupq_n_u32(0); 1]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 1]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v233 = (v34 as u64);
								v234 = mul64(v232, splat64(v233 as u64));
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = lo::<1, 2>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<1, 2>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<1, 2>(cat_w(v352, R([vdupq_n_u32(0); 1]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v348 as u64));
								v369 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = mul64(v368, splat64(v370 as u64));
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = lo::<1, 2>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<1, 2>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<1, 2>(cat_w(v386, R([vdupq_n_u32(0); 1]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v382 as u64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `wv_map_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic27c89da3c3d5328(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v31: R<1>;
	let mut v38: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: u32;
	'b4: {
		v1 = k;
		v17 = lda_u64(add64(a2, splat64(8u64 as u64)), v1);
		v19 = lda_u32(add64(v17, splat64(360u64 as u64)), v1);
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = sub_r(v19, splat(1u32 as u32));
			v27 = id2e214ecad0983db(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v23, a3, a4, a5);
			v28 = and_r(v27, v26);
			(v33, v34, v35, v36, v37) = (v23, 0u32, v28, splat(0u32 as u32), v22);
			'l3: loop {
				'b9: {
					v38 = any(&v33);
					if v38 {
						v46 = cle_r(splat(v34 as u32), v26);
						v47 = and_r(v33, v46);
						v48 = any(&v47);
						if v48 {
							'b14: {
								v52 = lda_u64(add64(a2, splat64(16u64 as u64)), v47);
								v57 = lda_u32(add64(v52, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v35)), R([vdupq_n_u32(0); 1]))), v47);
								v59 = ceq_r(v57, splat(0u32 as u32));
								v60 = and_r(v47, v59);
								v61 = bsl_r(v60, splat(0u32 as u32), v36);
								v62 = orr_r(v37, v60);
								v63 = bic_r(v47, v62);
								v64 = any(&v63);
								if v64 {
									'b15: {
										v69 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a3);
										v70 = v69;
										v71 = and_r(v63, v70);
										v72 = any(&v71);
										if v72 {
											v81 = i9d6dfb02638c7cba(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v71, a0, a1, a2, a3, v57, a4, a5);
											v82 = bsl_r(v71, v81, v69);
											v85 = v82;
											break 'b15;
										} else {
											v85 = v69;
											break 'b15;
										}
									}
									v86 = v85;
									v87 = and_r(v63, v86);
									v88 = bsl_r(v87, v57, v61);
									v89 = orr_r(v62, v87);
									v90 = bic_r(v63, v89);
									v93 = bsl_r(v90, and_r(add_r(v35, splat(1u32 as u32)), v26), v35);
									(v75, v76, v77) = (v89, v93, v88);
									break 'b14;
								} else {
									(v75, v76, v77) = (v62, v35, v61);
									break 'b14;
								}
							}
							v78 = bic_r(v47, v75);
							v79 = any(&v78);
							if v79 {
								v95 = v34.wrapping_add(1u32);
								(v33, v34, v35, v36, v37) = (v78, v95, v76, v77, v75);
								continue 'l3;
							} else {
								(v40, v41) = (v75, v77);
								break 'b9;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b9;
						}
					} else {
						(v40, v41) = (v37, v36);
						break 'b9;
					}
				}
				v42 = bic_r(v23, v40);
				v43 = bsl_r(v42, splat(0u32 as u32), v41);
				v31 = v43;
				break 'b4;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic38cde4992d0599b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = i73f775e444c5575b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = id56d12c72f2a883f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `replace_rows_replace_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3a81cba0448bb57(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			ifba1744218a3b349(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3da18a88b423117(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: bool;
	let mut v11: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: bool;
	let mut v35: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v11);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v35, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v35, v34);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v59, v58);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v11, v10);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic405f94366092729(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = if049e1b0fd98f8d0(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = i60b04c7ba4e5b3a5(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4488d9f2a93ea91(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic47be5b03d509a22(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = i8d88fb77e1ac95b6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v34, a0, v40, add_r(v41, a2));
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v56 = add_r(v19, splat(1u32 as u32));
						(v18, v19, v20, v21) = (v28, v56, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

