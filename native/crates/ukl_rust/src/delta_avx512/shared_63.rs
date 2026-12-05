//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbfbc6af1b40a1ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ib36b652607c40689(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbfd2cba6d34a586(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v244: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v219: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v114: R<1>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v17 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v18 = i1f7b57b71432d249(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v19 = icdf0945c257108bd(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v20 = v19;
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v27 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				if v23 {
					if ((0u32 < v17)) {
						(v32, v33, v34, v35) = (0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
						'l9: loop {
							'b16: {
								v36 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v38 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v40 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v42 = ceq_r(splat(v32 as u32), a2);
								v43 = (v32 as u64);
								v47 = orr_r(v42, ne64(and_r(shr64(a3, (v43 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v48 = v47;
								v49 = bic_r(v22, v48);
								v50 = any(&v49);
								if v50 {
									v61 = i2ff7843c7ccfec50(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v49, a0, a1, v32);
									v63 = bsl_r(v49, ceq_r(v61, R([vdupq_n_u32(0); 1])), v47);
									v66 = v63;
									break 'b16;
								} else {
									v66 = v47;
									break 'b16;
								}
							}
							'b20: {
								v67 = v66;
								v68 = bic_r(v22, v67);
								v69 = any(&v68);
								if v69 {
									v71 = ice97d16814c4c2aa(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v68, a0, a1, v32);
									v72 = bsl_r(v68, v71, v66);
									v75 = v72;
									break 'b20;
								} else {
									v75 = v66;
									break 'b20;
								}
							}
							'b23: {
								v76 = v75;
								v77 = bic_r(v22, v76);
								v78 = any(&v77);
								if v78 {
									v80 = if2099b42b2ac75b2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v77, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v36, v38);
									v82 = bsl_r(v77, ceq_r(v80, splat(4294967295u32 as u32)), v75);
									v85 = v82;
									break 'b23;
								} else {
									v85 = v75;
									break 'b23;
								}
							}
							'b28: {
								v86 = v85;
								v87 = and_r(v22, v86);
								v88 = bic_r(v22, v87);
								v89 = bic_r(v88, v21);
								v90 = any(&v89);
								if v90 {
									v92 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v89, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v27, v40);
									v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(16 * r))));
									v95 = ceq_r(v93, splat(0u32 as u32));
									v96 = and_r(v89, v95);
									v97 = orr_r(v87, v96);
									v98 = bic_r(v89, v97);
									v99 = bic_r(v98, v21);
									v100 = any(&v99);
									if v100 {
										(v109, v110, v111) = (v99, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b38: {
												v112 = any(&v109);
												if v112 {
													v124 = clt_r(v110, v18);
													v125 = and_r(v109, v124);
													v126 = any(&v125);
													if v126 {
														'b45: {
															v129 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words1(iota(0)); stj_u64(v125, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v131 = (words1(v110)[first(&v125) & 15] as u32);
															v132 = i7ae7806ada3973be(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v125, splat64(a0 as u64), splat64(a1 as u64), a2, v131, v129);
															v133 = ceq_r(v132, splat(1u32 as u32));
															v134 = v133;
															v135 = and_r(v125, v134);
															v136 = any(&v135);
															if v136 {
																v139 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v140 = i5d6725ff2fa745c3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v135, a0, a1, v139, a3);
																v142 = bsl_r(v135, ceq_r(v140, R([vdupq_n_u32(0); 1])), v133);
																v145 = v142;
																break 'b45;
															} else {
																v145 = v133;
																break 'b45;
															}
														}
														'b52: {
															v146 = v145;
															v147 = and_r(v125, v146);
															v148 = any(&v147);
															if v148 {
																v150 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v151 = i2564ff7d3461a189(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v147, a0, a1, v32, v150);
																v153 = bsl_r(v147, ceq_r(v151, R([vdupq_n_u32(0); 1])), v145);
																v156 = v153;
																break 'b52;
															} else {
																v156 = v145;
																break 'b52;
															}
														}
														v157 = v156;
														v158 = and_r(v125, v157);
														v159 = bsl_r(v158, splat(1u32 as u32), v111);
														v160 = bic_r(v125, v21);
														v161 = any(&v160);
														if v161 {
															v164 = bsl_r(v160, add_r(v110, splat(1u32 as u32)), v110);
															(v109, v110, v111) = (v160, v164, v159);
															continue 'l29;
														} else {
															v114 = v159;
															break 'b38;
														}
													} else {
														v114 = v111;
														break 'b38;
													}
												} else {
													v114 = v111;
													break 'b38;
												}
											}
											v116 = cne_r(v114, splat(0u32 as u32));
											v117 = and_r(v99, v116);
											v118 = orr_r(v97, v117);
											v119 = bic_r(v99, v118);
											v120 = bic_r(v119, v21);
											v121 = any(&v120);
											if v121 {
												v167 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
												v169 = cne_r(v167, splat(4294967295u32 as u32));
												v170 = and_r(v120, v169);
												v171 = bic_r(v120, v169);
												v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
												v173 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
												v174 = bsl_r(v171, v173, v172);
												v176 = ceq_r(v174, splat(4294967295u32 as u32));
												v177 = and_r(v120, v176);
												v178 = orr_r(v118, v177);
												v179 = bic_r(v120, v178);
												v180 = bic_r(v179, v21);
												v181 = any(&v180);
												if v181 {
													v184 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v180, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), a3, v40);
													v186 = ceq_r(v184, splat(0u32 as u32));
													v187 = and_r(v180, v186);
													v188 = orr_r(v178, v187);
													v189 = bic_r(v180, v188);
													v190 = bic_r(v189, v21);
													v191 = any(&v190);
													if v191 {
														v194 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v196 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words1(iota(0)); stj_u32(v190, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v198 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words1(iota(0)); stj_u64(v190, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v200 = i8d566679f380de6d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, a1, v32);
														v201 = i7ddcc91b6e47382e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, v200, v184, v194);
														v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
														v203 = i3427b49031168236(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), v174, v201, v202, v198);
														v204 = i136f634c74aeb3cb(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, a0, v174, 0u64, 0u32);
														v205 = ia7de270bd0a9c174(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v190, splat64(a0 as u64), splat64(a1 as u64), splat(v32 as u32), v174, v184, v204, v196);
														v207 = lt64(v205, v33);
														v208 = and_r(v190, v207);
														v209 = bsl_w(v208, v205, v33);
														v210 = add64(v34, v203);
														v212 = lt64(v210, v34);
														v213 = bic_r(v190, v212);
														v215 = bsl_w(v190, bsl_w(v213, v210, splat64(18446744073709551615u64 as u64)), v34);
														v216 = bsl_r(v190, splat(1u32 as u32), v35);
														(v103, v104, v105) = (v209, v215, v216);
														break 'b28;
													} else {
														(v103, v104, v105) = (v33, v34, v35);
														break 'b28;
													}
												} else {
													(v103, v104, v105) = (v33, v34, v35);
													break 'b28;
												}
											} else {
												(v103, v104, v105) = (v33, v34, v35);
												break 'b28;
											}
										}
									} else {
										(v103, v104, v105) = (v33, v34, v35);
										break 'b28;
									}
								} else {
									(v103, v104, v105) = (v33, v34, v35);
									break 'b28;
								}
							}
							if v23 {
								v219 = v32.wrapping_add(1u32);
								if v23 {
									if ((v219 < v17)) {
										(v32, v33, v34, v35) = (v219, v103, v104, v105);
										continue 'l9;
									} else {
										(v52, v53, v54) = (v105, v103, v104);
										break 'b8;
									}
								} else {
									(v52, v53, v54) = (v105, v103, v104);
									break 'b8;
								}
							} else {
								(v52, v53, v54) = (v105, v103, v104);
								break 'b8;
							}
						}
					} else {
						(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
						break 'b8;
					}
				} else {
					(v52, v53, v54) = (splat(0u32 as u32), a4, splat64(0u64 as u64));
					break 'b8;
				}
			}
			if v23 {
				'b17: {
					v228 = cne_r(v52, splat(0u32 as u32));
					v229 = and_r(v22, v228);
					v230 = bic_r(v22, v228);
					v231 = any(&v229);
					if v231 {
						v234 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v54, 65536u64);
						v235 = add64(v53, v234);
						v237 = lt64(v235, v53);
						v238 = bic_r(v229, v237);
						v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
						v242 = v239;
						break 'b17;
					} else {
						v242 = splat64(v12 as u64);
						break 'b17;
					}
				}
				v244 = bsl_w(v22, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
				v30 = v244;
				break 'b5;
			} else {
				v30 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v30 = splat64(18446744073709551615u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc054a14076d660d(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v255: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v312: R<2>;
	let mut v313: i64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v360: R<1>;
	let mut v529: bool;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v367: bool;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v511: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v408: R<1>;
	let mut v425: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v507: R<1>;
	let mut v491: u32;
	let mut v475: R<2>;
	let mut v468: R<2>;
	let mut v469: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v485: u32;
	let mut v489: R<1>;
	let mut v470: R<2>;
	let mut v471: i64;
	let mut v473: R<2>;
	let mut v497: u32;
	let mut v500: u32;
	'b3: {
		v13 = k;
		v43 = fla((cx.fp as u64).wrapping_add(512), 80);
		v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
		i77743c81b79a9cf7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 15] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		v53 = a0.wrapping_add(316u64);
		v54 = fla((cx.fp as u64).wrapping_add(564), 80);
		v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla((cx.fp as u64).wrapping_add(556), 80);
		v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla((cx.fp as u64).wrapping_add(560), 80);
		v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla((cx.fp as u64).wrapping_add(576), 80);
			v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v151 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = i3158ec20bd1798bd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v175 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
					v178 = v175;
					break 'b20;
				} else {
					v178 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v179 = v178;
				v180 = and_r(v101, v179);
				v181 = any(&v180);
				if v181 {
					v183 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v183);
					v185 = orr_r(v100, v180);
					v188 = v185;
					break 'b25;
				} else {
					v188 = v100;
					break 'b25;
				}
			}
			v189 = bic_r(v101, v188);
			v190 = any(&v189);
			if v190 {
				v192 = i636b15ed0b3b9863(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v189, splat64(a0 as u64), v43);
				v193 = v192;
				v194 = and_r(v189, v193);
				v195 = orr_r(v188, v194);
				v196 = bic_r(v189, v195);
				v197 = any(&v196);
				if v197 {
					v200 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v200 == 0u32)) {
						return ;
					} else {
						if v197 {
							(v208, v209) = (v196, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v210 = any(&v208);
									if v210 {
										'b40: {
											v212 = (((v72 as u64)) as *const u32).read_unaligned();
											v213 = clt_r(v209, splat(v212 as u32));
											v214 = v213;
											v215 = and_r(v208, v214);
											v216 = fla((cx.fp as u64).wrapping_add(568), 80);
											v217 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v219 = and_r(v213, clt_r(v209, v217));
											v220 = v219;
											v221 = and_r(v208, v220);
											v222 = any(&v221);
											if v222 {
												v225 = fla((cx.fp as u64).wrapping_add(536), 80);
												v226 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v229 = lda_u8(add64(v226, cat_w(v209, R([vdupq_n_u32(0); 1]))), v221);
												v230 = v229;
												v232 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v239 = bsl_r(v221, ceq_r(v230, and_r((lo::<1, 2>(shrv64(splat64(v232 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v209), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v219);
												v242 = v239;
												break 'b40;
											} else {
												v242 = v219;
												break 'b40;
											}
										}
										v243 = v242;
										v244 = and_r(v208, v243);
										v245 = any(&v244);
										if v245 {
											v248 = bsl_r(v244, add_r(v209, splat(1u32 as u32)), v209);
											v249 = bic_r(v244, v195);
											(v208, v209) = (v249, v248);
											continue 'l34;
										} else {
											(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
											break 'b39;
										}
									} else {
										(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v255 = any(&v252);
										if v255 {
											v261 = clt_r(v253, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v252, v262);
											v264 = (((base_on(&v263, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v267 = and_r(v261, clt_r(v209, splat(v264 as u32)));
											v268 = and_r(v252, v267);
											v269 = any(&v268);
											if v269 {
												'b54: {
													v272 = ceq_r(v253, splat(1u32 as u32));
													v273 = v272;
													v274 = and_r(v268, v273);
													v275 = (((base_on(&v274, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v277 = and_r(v272, splat(if ((v275 == 1u32)) { u32::MAX } else { 0 }));
													v278 = v277;
													v279 = and_r(v268, v278);
													v280 = fla((cx.fp as u64).wrapping_add(544), 80);
													v281 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v283 = and_r(v277, ne64(v281, splat64(0u64 as u64)));
													v284 = v283;
													v285 = and_r(v268, v284);
													v286 = fla((cx.fp as u64).wrapping_add(552), 80);
													v287 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v290 = and_r(v283, cne_r(v287, splat(2u32 as u32)));
													v291 = and_r(v268, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v301 = ie0d73d43b57738e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v291, v295, splat(((((v297.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v303 = ne64(v301, splat64(0u64 as u64));
														v304 = and_r(v291, v303);
														v305 = any(&v304);
														if v305 {
															'b62: {
																v312 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v313 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, a0, 0u32);
																v314 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v315 = (l64(v301)[first(&v304) & 15] as u64);
																v317 = eq64(v301, splat64(v315 as u64));
																v318 = bic_r(v304, v317);
																v319 = any(&v318);
																if v319 {
																	ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v301, splat64(v313 as u64));
																	v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																} else {
																	ib82ce47e77774709(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v315, v313);
																	v327 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v304, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v332 = a0.wrapping_add(340u64);
															v334 = add64(v301, splat64(136u64 as u64));
															v335 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v337 = sub64(v334, v335);
															(((v332 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v337); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v304)] as u32));
															v341 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v341)[last(&v304)] as u32));
															v343 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v344 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v344)[last(&v304)] as u32));
															v346 = orr_r(v254, v304);
															v308 = v346;
															break 'b54;
														} else {
															v308 = v254;
															break 'b54;
														}
													} else {
														v308 = v254;
														break 'b54;
													}
												}
												'b64: {
													v309 = bic_r(v268, v308);
													v310 = any(&v309);
													if v310 {
														v348 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v309, 80);
														v350 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v351 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v352 = v351;
														v353 = bic_r(v309, v352);
														v354 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v356 = lda_u32(add64(v354, splat64(36u64 as u64)), v353);
														v357 = bsl_r(v353, v356, splat(0u32 as u32));
														(v364, v365, v366) = (v309, splat(0u32 as u32), v308);
														'l63: loop {
															v367 = any(&v364);
															if v367 {
																v370 = clt_r(v365, v357);
																v371 = and_r(v364, v370);
																v372 = any(&v371);
																if v372 {
																	v375 = (words1(v365)[first(&v371) & 15] as u32);
																	v376 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v371, v43, v375);
																	v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v371);
																	v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v371);
																	v382 = ceq_r(v253, splat(0u32 as u32));
																	v383 = and_r(v371, v382);
																	v384 = bic_r(v371, v382);
																	v385 = ceq_r(v380, splat(2u32 as u32));
																	v386 = v385;
																	v387 = and_r(v383, v386);
																	v388 = (((base_on(&v387, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v391 = and_r(and_r(v385, cge_r(v378, splat(v388 as u32))), splat(1));
																	v392 = ceq_r(v380, splat(0u32 as u32));
																	v393 = v392;
																	v394 = and_r(v384, v393);
																	v395 = (((base_on(&v394, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v400 = cne_r(bsl_r(v384, and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1)), v391), R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v371, splat(0u32 as u32), v400);
																	'l76: loop {
																		'b81: {
																			v406 = any(&v403);
																			if v406 {
																				v417 = (((v72 as u64)) as *const u32).read_unaligned();
																				v420 = and_r(clt_r(v404, splat(v417 as u32)), v405);
																				v421 = and_r(v403, v420);
																				v422 = any(&v421);
																				if v422 {
																					v425 = add64(v376, splat64(8u64 as u64));
																					v429 = lda_u16(add64(v425, cat_w(mul_r(splat(2u32 as u32), v404), R([vdupq_n_u32(0); 1]))), v421);
																					v430 = v429;
																					v432 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v439 = bsl_r(v421, ceq_r(v430, and_r((lo::<1, 2>(shrv64(splat64(v432 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v404), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v405);
																					v440 = bic_r(v421, v366);
																					v441 = any(&v440);
																					if v441 {
																						v445 = bsl_r(v440, add_r(v404, splat(1u32 as u32)), v404);
																						(v403, v404, v405) = (v440, v445, v439);
																						continue 'l76;
																					} else {
																						v408 = v439;
																						break 'b81;
																					}
																				} else {
																					v408 = v405;
																					break 'b81;
																				}
																			} else {
																				v408 = v405;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v409 = bic_r(v371, v366);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v366);
																			v415 = any(&v414);
																			if v415 {
																				'b89: {
																					v448 = and_r(v414, v382);
																					v449 = any(&v448);
																					if v449 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i523fbc6dd85233b7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v448, splat64(a0 as u64), v376);
																						v458 = orr_r(v366, v448);
																						v461 = v458;
																						break 'b89;
																					} else {
																						v461 = v366;
																						break 'b89;
																					}
																				}
																				v462 = bic_r(v414, v412);
																				v463 = bic_r(v462, v461);
																				v464 = any(&v463);
																				if v464 {
																					'b98: {
																						if v464 {
																							v491 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v491)) {
																								(v468, v469) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v471 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, a0, v469);
																									v473 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v470, 0u32, v468, splat64(((v471 as u64)) as u64));
																									if v464 {
																										v497 = v469.wrapping_add(1u32);
																										if v464 {
																											v500 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v497 < v500)) {
																												(v468, v469) = (v473, v497);
																												continue 'l99;
																											} else {
																												v475 = v473;
																												break 'b98;
																											}
																										} else {
																											v475 = v473;
																											break 'b98;
																										}
																									} else {
																										v475 = v473;
																										break 'b98;
																									}
																								}
																							} else {
																								v475 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v475 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v476 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																					v477 = (words1(v365)[first(&v463) & 15] as u32);
																					v478 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v476, 0u32, v477, v475);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v365)[last(&v463)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64))))[last(&v463)] as u32));
																					v485 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v485 as u32), (lo::<1, 2>(v478))))[last(&v463)] as u32));
																					v489 = orr_r(v461, v463);
																					v452 = v489;
																					break 'b88;
																				} else {
																					v452 = v461;
																					break 'b88;
																				}
																			} else {
																				v452 = v366;
																				break 'b88;
																			}
																		}
																		v453 = bic_r(v371, v452);
																		v454 = any(&v453);
																		if v454 {
																			v507 = bsl_r(v453, add_r(v365, splat(1u32 as u32)), v365);
																			(v364, v365, v366) = (v453, v507, v452);
																			continue 'l63;
																		} else {
																			v360 = v452;
																			break 'b64;
																		}
																	}
																} else {
																	v360 = v366;
																	break 'b64;
																}
															} else {
																v360 = v366;
																break 'b64;
															}
														}
													} else {
														v360 = v308;
														break 'b64;
													}
												}
												v361 = bic_r(v268, v360);
												v362 = any(&v361);
												if v362 {
													v511 = bsl_r(v361, add_r(v253, splat(1u32 as u32)), v253);
													(v252, v253, v254) = (v361, v511, v360);
													continue 'l39;
												} else {
													v257 = v360;
													break 'b47;
												}
											} else {
												v257 = v254;
												break 'b47;
											}
										} else {
											v257 = v254;
											break 'b47;
										}
									}
									v258 = bic_r(v196, v257);
									v259 = any(&v258);
									if v259 {
										v515 = ceq_r(v209, splat(0u32 as u32));
										v516 = and_r(v258, v515);
										v517 = orr_r(v257, v516);
										v518 = bic_r(v258, v517);
										v519 = any(&v518);
										if v519 {
											v522 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v523 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v526, v527, v528) = (v518, v522, v523);
											'l61: loop {
												'b73: {
													v529 = any(&v526);
													if v529 {
														v537 = clt_r(v527, v528);
														v538 = and_r(v526, v537);
														v539 = any(&v538);
														if v539 {
															v543 = R(core::array::from_fn(|r| vshlq_u32(add_r(v527, v528).0[r], vdupq_n_s32(-1))));
															v544 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v538, splat64(a0 as u64), v43, v543, v209);
															v546 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v544.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v547 = and_r(v538, v546);
															v548 = bic_r(v538, v546);
															v550 = bsl_r(v547, add_r(v543, splat(1u32 as u32)), v527);
															v551 = bsl_r(v548, v543, v528);
															v552 = bic_r(v538, v517);
															(v526, v527, v528) = (v552, v550, v551);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v518)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v527)[last(&v518)] as u32));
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
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc269af1f0a0141b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = id44d09c2ee8ed04f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(32u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(28u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i99159d69acd85455(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc4a5fbeeda64121(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i6c46e9e51d324aca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i8161bbe5cdebe789(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i6c46e9e51d324aca(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i8161bbe5cdebe789(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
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
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `consolidate_encplan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc7de59fd8fb5b7b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = ifffa2730f467ddf5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc8b2f8be4c6c881(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v60: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 1]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i1e12054e54028215(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, splat(0u32 as u32), v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(v29, v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 1])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v45); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i3288323494a7beb2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v46); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v98 = bsl_r(v94, add_r(v29, splat(1u32 as u32)), v29);
					(v28, v29, v30, v31) = (v94, v98, v93, v88);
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

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc9fe9b5bf3a43fe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccae0c473c01a2d6(cx: Cx) {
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
	i2906f74d1edeea6e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccb9d53608db0f82(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd18889870472ba8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = idd32661e37b5f4f1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i347640353c02c353(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd497796896c8c85(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	v1 = k;
	v9 = (cx.fp as u64).wrapping_add(6912);
	v10 = (cx.fp as u64).wrapping_add(18688);
	if7c352d87358cce1(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 368);
	v15 = (cx.fp as u64).wrapping_add(7216);
	(((v15 as u64)) as *mut u32).write_unaligned(2u32);
	v17 = (cx.fp as u64).wrapping_add(7192);
	v18 = (a2 as u64);
	(((v17 as u64)) as *mut u64).write_unaligned(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v23 = (cx.fp as u64).wrapping_add(7176);
	(((v23 as u64)) as *mut i64).write_unaligned(a3);
	v25 = (cx.fp as u64).wrapping_add(7184);
	(((v25 as u64)) as *mut i64).write_unaligned(a5);
	v27 = (cx.fp as u64).wrapping_add(30720);
	core::ptr::copy((v9 as u64) as *const u8, (v27 as u64) as *mut u8, 368);
	return ;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8bbc82fb020b47(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: i32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10240);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(10272);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10276);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i3c36ca03f44db9be(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wv_value`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdc35de459cc3c02(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 15] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a3)[first(&v1) & 15] as u64);
		v26 = eq64(a3, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = and_r(a5, splat(255u32 as u32));
			v33 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v35 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
			v37 = ceq_r(v33, splat(255u32 as u32));
			v38 = and_r(v1, v37);
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v46 = ceq_r(v33, splat(6u32 as u32));
					v49 = orr_r(v46, ceq_r(v31, splat(255u32 as u32)));
					v50 = bic_r(v39, v49);
					v51 = any(&v50);
					if v51 {
						v54 = add_r(splat(4u32 as u32), v31);
						v56 = lda_u32(add64(a3, splat64(324u64 as u64)), v50);
						v63 = lda_u32(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v56, a4), v54))), R([vdupq_n_u32(0); 1]))), v50);
						v64 = bsl_r(v50, v63, splat(0u32 as u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = splat(0u32 as u32);
						break 'b8;
					}
				}
				v68 = i00d4b519153827d8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a1, a2, v33, v67, v35);
				v69 = bsl_w(v39, v68, a2);
				v44 = v69;
				break 'b5;
			} else {
				v44 = a2;
				break 'b5;
			}
		} else {
			v42 = i44d17b2085893910(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, v24, a4, a5);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icddca18c82971a30(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i17b19e8ed5ca1ddc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i635a76e1b04422ac(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdf0945c257108bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i1f7b57b71432d249(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20) & 15] as u32);
					v27 = i7ae7806ada3973be(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), a2, v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice3c31dfb920f549(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i12805b776a30313e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ifebaca6dd4b2876d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = icddca18c82971a30(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice97d16814c4c2aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i8d566679f380de6d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20) & 15] as u32);
					v27 = i7ae7806ada3973be(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `merge_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceb1b7fa83cfd613(cx: Cx) {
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
	i9523e791e7d8f4cb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceca89d506c0c5e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v9: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v178: u64;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v195: R<1>;
	v9 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v9, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v9, v88);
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
		v99 = and_r(v9, v98);
		v100 = bic_r(v9, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v113 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v67, v70, true);
				v115 = fla((cx.fp as u64).wrapping_add(58880), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v100, 216);
				v118 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v119 = v67.wrapping_add(4u64);
				v120 = (((v119 as u64)) as *const u32).read_unaligned();
				v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v120);
				v122 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v123 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v124 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v121, v123);
				v126 = fla((cx.fp as u64).wrapping_add(41984), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v100, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v100, 64);
				v129 = (((v119 as u64)) as *const u32).read_unaligned();
				v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v129);
				v131 = fla((cx.fp as u64).wrapping_add(20144), 216);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(20144)) as *const u8, iota(0), 216);
				v134 = lda_u32(add64(v132, splat64(340u64 as u64)), v100);
				v136 = cne_r(v134, splat(0u32 as u32));
				v137 = and_r(v100, v136);
				v138 = any(&v137);
				if v138 {
					v141 = fla((cx.fp as u64).wrapping_add(38912), 64);
					cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v137, 64);
					v143 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
					{ let a = l64(add64(v143, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v137); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v148 = fla((cx.fp as u64).wrapping_add(38912), 64);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v152 = lda_u32(add64(v150, splat64(8u64 as u64)), v100);
				v155 = ceq_r(cne_r(v152, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v156 = and_r(v100, v155);
				v157 = any(&v156);
				if v157 {
					i56b3799b5e88c8a9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v156, v112, v130);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v163 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v53, v163);
				ie1aab73dbca39947(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v100, v112, v118, v130, v164);
				cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
				v167 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
				v169 = lda_u32(add64(v167, splat64(8u64 as u64)), v100);
				v172 = ceq_r(cne_r(v169, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
				v173 = and_r(v100, v172);
				v174 = any(&v173);
				if v174 {
					v176 = v78.wrapping_add(372u64);
					v178 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v176 as u64)) as *mut u32).write_unaligned(((v178 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(38912), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v184 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 64);
			v186 = lda_u32(add64(v184, splat64(8u64 as u64)), v100);
			v188 = cne_r(v186, splat(0u32 as u32));
			v189 = and_r(v100, v188);
			v190 = any(&v189);
			if v190 {
				v192 = v78.wrapping_add(360u64);
				v193 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v195 = lda_u32(add64(v193, splat64(8u64 as u64)), v189);
				(((v192 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v195))[last(&v189)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cand_id`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceebd3d1cf76cd4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v28: R<1>;
	let mut v20: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b3: {
		v0 = k;
		v10 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v12 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1 as u64)) as *const u32).read_unaligned();
		if v10 {
			v28 = a2;
			break 'b3;
		} else {
			v20 = v12.wrapping_sub(v14);
			v22 = clt_r(a2, splat(v20 as u32));
			v23 = and_r(v0, v22);
			v24 = add_r(splat(v14 as u32), a2);
			v25 = bic_r(v0, v23);
			v26 = any(&v25);
			if v26 {
				v30 = sub_r(a2, splat(v20 as u32));
				(v33, v34, v35, v36, v37) = (v25, splat(v16 as u32), v30, v24, v23);
				'l6: loop {
					'b11: {
						v38 = any(&v33);
						if v38 {
							v43 = cne_r(v34, splat(v17 as u32));
							v46 = and_r(v43, cne_r(v34, splat(4294967295u32 as u32)));
							v47 = and_r(v33, v46);
							v48 = any(&v47);
							if v48 {
								'b14: {
									v51 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v52 = fla((cx.fp as u64).wrapping_add(9472), 80);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v47, a0, v34);
									v54 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v47, 80);
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v47, 80);
									v57 = i38850196adb9f787(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v47, v51);
									v59 = clt_r(v35, v57);
									v60 = and_r(v47, v59);
									v61 = any(&v60);
									if v61 {
										v64 = iefa09becd5c621e0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v60, splat64(a0 as u64), v51, v35);
										v66 = clt_r(v64, splat(v14 as u32));
										v67 = bic_r(v60, v66);
										v69 = bsl_r(v60, bsl_r(v67, splat(4294967295u32 as u32), v64), v36);
										v70 = orr_r(v37, v60);
										(v73, v74) = (v70, v69);
										break 'b14;
									} else {
										(v73, v74) = (v37, v36);
										break 'b14;
									}
								}
								v75 = bic_r(v47, v73);
								v77 = bsl_r(v75, sub_r(v35, v57), v35);
								v78 = fla((cx.fp as u64).wrapping_add(6964), 80);
								v79 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
								v80 = bsl_r(v75, v79, v34);
								(v33, v34, v35, v36, v37) = (v75, v80, v77, v74, v73);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v40 = bic_r(v25, v37);
					v41 = bsl_r(v40, splat(4294967295u32 as u32), v36);
					v28 = v41;
					break 'b3;
				}
			} else {
				v28 = v24;
				break 'b3;
			}
		}
	}
	return v28;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef323da7af5f139(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v29: u64;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v20: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, splat(32u32 as u32), splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = cgt_r(v13, splat(0u32 as u32));
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = a0.wrapping_add(51536u64);
					v32 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), v13), splat(1u32 as u32));
					v36 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v25, v32), 4);
					v38 = cgt_r(v36, splat(0u32 as u32));
					v39 = and_r(v25, v38);
					v41 = bsl_r(v39, and_r(v13, splat(0xff)), v14);
					v42 = orr_r(v15, v39);
					v43 = bic_r(v25, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, sub_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14, v15) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v18, v19) = (v42, v41);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v1, v18);
		return bsl_r(v20, splat(0u8 as u32), v19);
	}
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icefd704256446d0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = ic07d1fd66eb049a2(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i6c620c548f488c2b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf31ded31f345563(cx: Cx) {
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
	if1704e7e1154da45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf4b386c694f1739(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = if76ff275e43a7095(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf5e8ad8e45f6dd7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: u64;
	let mut v31: i64;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i20a12fe39083d452(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = id5e732c64a8b9c4a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = (v30 as i64);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb96d3f19a061c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = ibede4b076f8735b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

