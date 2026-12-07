//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_is_test`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i77e942089bba9cda(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>, a7: R<2>, a8: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v206: u64;
	let mut v48: R<4>;
	let mut v207: u64;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v208: u64;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v73: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v179: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v188: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v197: R<2>;
	let mut v204: R<2>;
	'b5: {
		v5 = k;
		v21 = id950aed209097514(cx, fp.wrapping_add(13824), v5, a0, a1, a2, splat(a5 as u32));
		v22 = i80a906e62e490b48(cx, fp.wrapping_add(13824), v5, a0, a1, a2, v21, a3, a4);
		v24 = cne_r(v22, splat(2u32 as u32));
		v25 = and_r(v5, v24);
		v26 = ceq_r(v22, splat(1u32 as u32));
		v27 = bic_r(v5, v25);
		v28 = any(&v27);
		if v28 {
			'b8: {
				v30 = ic923507f7b8385cd(cx, fp.wrapping_add(13824), v27, a0, a1, a2, v21);
				v31 = iebb98c627fedaf8b(cx, fp.wrapping_add(13824), v27, a0, a1, a2, v21);
				v32 = i9c961d3c076c2a42(cx, fp.wrapping_add(13824), v27, a0, a1, a2, v21);
				v34 = lda_u32(add64(a1, splat64(428u64 as u64)), v27);
				v37 = eq64(v30, cat_w(v34, R([vdupq_n_u32(0); 2])));
				v38 = and_r(v27, v37);
				v39 = any(&v38);
				if v39 {
					v44 = lda_u64(a2, v38);
					v46 = lda_u64(add64(a2, splat64(8u64 as u64)), v38);
					v47 = fla((fp as u64).wrapping_add(11776), 4);
					v206 = (fp as u64).wrapping_add(11776);
					v48 = fla((fp as u64).wrapping_add(12032), 4);
					v207 = (fp as u64).wrapping_add(12032);
					v49 = i509ff6ecd5bdb8ec(cx, fp.wrapping_add(13824), v38, a0, a1, a3, a4, v44, v46, v21, v32, v206, v207);
					v51 = ceq_r(v49, R([vdupq_n_u32(0); 2]));
					v52 = and_r(v38, v51);
					v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v26);
					v54 = orr_r(v25, v52);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v64 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v65 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v66 = fla((fp as u64).wrapping_add(12288), 4);
						v208 = (fp as u64).wrapping_add(12288);
						v67 = i27a868151a1995ed(cx, fp.wrapping_add(13824), v55, a1, v31, v32, v64, v65, v208);
						v69 = bsl_r(v55, cne_r(v67, splat(4294967295u32 as u32)), v53);
						v70 = orr_r(v54, v55);
						(v59, v60) = (v70, v69);
						break 'b8;
					} else {
						(v59, v60) = (v54, v53);
						break 'b8;
					}
				} else {
					(v59, v60) = (v25, v26);
					break 'b8;
				}
			}
			v61 = bic_r(v27, v59);
			v62 = any(&v61);
			if v62 {
				v73 = fla((fp as u64).wrapping_add(12288), 4);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v61, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v77, v78, v79, v80, v81) = (v61, v60, v59, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l11: loop {
					'b16: {
						v82 = any(&v77);
						if v82 {
							v91 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v93 = clt_r(v91, v32);
							v94 = and_r(v77, v93);
							v95 = any(&v94);
							if v95 {
								'b23: {
									v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v99 = fla((fp as u64).wrapping_add(12544), 8);
									v100 = i285796cfc1dd7dbc(cx, fp.wrapping_add(13824), v94, a0, a1, a2, v21, v98, v99);
									v102 = ceq_r(v100, splat(0u32 as u32));
									v103 = and_r(v94, v102);
									v104 = bsl_r(v103, splat(if false { u32::MAX } else { 0 }), v78);
									v105 = orr_r(v79, v103);
									v106 = bic_r(v94, v105);
									v107 = any(&v106);
									if v107 {
										'b26: {
											v110 = ceq_r(v100, splat(1u32 as u32));
											v111 = v110;
											v112 = and_r(v106, v111);
											v113 = any(&v112);
											if v113 {
												v119 = ld64n((fp as u64).wrapping_add(12544) as u64);
												v120 = id5de4cdd8c4f9c18(cx, fp.wrapping_add(13824), v112, a1, a3, a4, v119);
												v122 = bsl_r(v112, ceq_r(v120, splat(4294967295u32 as u32)), v110);
												v125 = v122;
												break 'b26;
											} else {
												v125 = v110;
												break 'b26;
											}
										}
										v126 = v125;
										v127 = and_r(v106, v126);
										v128 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v80);
										v130 = ceq_r(v100, splat(6u32 as u32));
										v131 = and_r(v106, v130);
										v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v81);
										(v116, v117) = (v128, v132);
										break 'b23;
									} else {
										(v116, v117) = (v80, v81);
										break 'b23;
									}
								}
								if v107 {
									v134 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v134, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v77, v78, v79, v80, v81) = (v106, v104, v105, v116, v117);
									continue 'l11;
								} else {
									(v84, v85, v86, v87) = (v105, v116, v104, v117);
									break 'b16;
								}
							} else {
								(v84, v85, v86, v87) = (v79, v80, v78, v81);
								break 'b16;
							}
						} else {
							(v84, v85, v86, v87) = (v79, v80, v78, v81);
							break 'b16;
						}
					}
					v88 = bic_r(v61, v84);
					v89 = any(&v88);
					if v89 {
						v139 = v85;
						v140 = and_r(v88, v139);
						v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v86);
						v142 = orr_r(v84, v140);
						v143 = bic_r(v88, v142);
						v144 = any(&v143);
						if v144 {
							v148 = lda_u32(add64(a1, splat64(424u64 as u64)), v143);
							v151 = eq64(v30, cat_w(v148, R([vdupq_n_u32(0); 2])));
							v152 = and_r(v143, v151);
							v154 = bsl_r(v152, ceq_r(v87, R([vdupq_n_u32(0); 2])), v141);
							v155 = orr_r(v142, v152);
							v156 = bic_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b35: {
									v161 = lda_u32(add64(a1, splat64(420u64 as u64)), v156);
									v163 = eq64(v30, cat_w(v161, R([vdupq_n_u32(0); 2])));
									v164 = v163;
									v165 = bic_r(v156, v164);
									v166 = any(&v165);
									if v166 {
										'b38: {
											v169 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
											v170 = and_r(v87, v169);
											v172 = and_r(v170, ceq_r(a7, R([vdupq_n_u32(0); 2])));
											v173 = v172;
											v174 = bic_r(v165, v173);
											v175 = any(&v174);
											if v175 {
												'b41: {
													v181 = v169;
													v182 = and_r(v174, v181);
													v183 = any(&v182);
													if v183 {
														'b42: {
															v190 = eq64(v31, a8);
															v191 = v190;
															v192 = bic_r(v182, v191);
															v193 = any(&v192);
															if v193 {
																v199 = i7b8ba39c8aded01f(cx, fp.wrapping_add(13824), v192, a0, v31);
																v200 = bsl_r(v192, v199, v190);
																v203 = v200;
																break 'b42;
															} else {
																v203 = v190;
																break 'b42;
															}
														}
														v204 = bsl_r(v182, v203, v169);
														v196 = v204;
														break 'b41;
													} else {
														v196 = v169;
														break 'b41;
													}
												}
												v197 = bsl_r(v174, v196, v172);
												v186 = v197;
												break 'b38;
											} else {
												v186 = v172;
												break 'b38;
											}
										}
										v188 = bsl_r(v165, ceq_r(v186, R([vdupq_n_u32(0); 2])), v163);
										v178 = v188;
										break 'b35;
									} else {
										v178 = v163;
										break 'b35;
									}
								}
								v179 = bsl_r(v156, v178, v154);
								v42 = v179;
								break 'b5;
							} else {
								v42 = v154;
								break 'b5;
							}
						} else {
							v42 = v141;
							break 'b5;
						}
					} else {
						v42 = v86;
						break 'b5;
					}
				}
			} else {
				v42 = v60;
				break 'b5;
			}
		} else {
			v42 = v26;
			break 'b5;
		}
	}
	return v42;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78011a369977b97f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i11722694dbd53e5b(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `text_utf8`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i785d6566d5fa0da2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: u64) -> u32 {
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

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78702b2b2dad92b2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: bool, a3: R<4>, a4: R<2>, a5: bool) -> R<2> {
	let mut v3: R<2>;
	let mut v17: u32;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<4>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v377: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v386: R<2>;
	let mut v387: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v395: bool;
	let mut v454: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v474: R<4>;
	let mut v475: R<2>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v199: R<4>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v495: R<4>;
	let mut v496: u64;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v503: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v418: R<2>;
	let mut v525: R<4>;
	let mut v529: R<4>;
	let mut v504: R<4>;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v226: R<4>;
	let mut v230: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v430: R<4>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v552: R<4>;
	let mut v553: R<4>;
	let mut v554: u64;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v242: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v562: R<4>;
	let mut v566: R<4>;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v451: R<2>;
	let mut v570: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v645: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v577: bool;
	let mut v648: R<4>;
	let mut v649: u64;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: bool;
	let mut v646: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v657: R<4>;
	let mut v661: R<4>;
	let mut v673: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v596: bool;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: bool;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v599: R<2>;
	let mut v601: R<2>;
	let mut v604: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v694: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v303: R<4>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v325: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v622: R<2>;
	let mut v625: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v703: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v762: bool;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v769: R<2>;
	let mut v772: R<2>;
	let mut v773: R<2>;
	let mut v774: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v777: R<4>;
	let mut v778: u64;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: bool;
	let mut v786: R<4>;
	let mut v790: R<4>;
	let mut v798: R<2>;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v813: bool;
	let mut v804: R<2>;
	let mut v805: bool;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v942: R<2>;
	let mut v943: u32;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v745: R<2>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v827: u64;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v947: bool;
	let mut v835: R<4>;
	let mut v839: R<4>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v958: bool;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: u32;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v853: bool;
	let mut v968: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: R<2>;
	let mut v971: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: bool;
	let mut v868: R<2>;
	let mut v869: R<2>;
	let mut v870: bool;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v981: R<2>;
	let mut v874: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v984: bool;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v883: bool;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v991: R<2>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v890: R<2>;
	let mut v992: R<2>;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v996: R<2>;
	let mut v998: R<2>;
	let mut v1001: R<2>;
	let mut v895: R<2>;
	let mut v897: R<2>;
	let mut v900: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: R<2>;
	let mut v1005: R<2>;
	let mut v1006: bool;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v1008: R<2>;
	let mut v1009: R<2>;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v905: R<2>;
	let mut v907: R<2>;
	let mut v910: R<2>;
	let mut v1019: R<2>;
	let mut v1022: R<2>;
	let mut v1015: R<2>;
	let mut v1016: bool;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: R<2>;
	let mut v1028: u32;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v928: R<2>;
	let mut v931: R<2>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v937: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v34 = add64(a0, splat64(184u64 as u64));
		v35 = lda_u64(v34, v3);
		v36 = add64(a0, splat64(176u64 as u64));
		v37 = lda_u64(v36, v3);
		v41 = lda_u32_o(add64(v37, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v42 = i7baeab61bf5819cd(cx, fp.wrapping_add(38912), v3, v35, v41);
		if a5 {
			v44 = lda_u64(v36, v3);
			v48 = lda_u32_o(add64(v44, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = sub_r(v48, splat(1u32 as u32));
			v52 = v49;
			break 'b3;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v54 = ceq_r(v42, splat(4294967295u32 as u32));
		v55 = and_r(v3, v54);
		v56 = bic_r(v3, v55);
		v57 = any(&v56);
		if v57 {
			'b11: {
				v59 = lda_u64(v36, v56);
				v61 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
				v63 = lda_u32_o(add64(v59, v61), v56);
				v67 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v68 = and_r(v56, v67);
				v69 = any(&v68);
				if v69 {
					'b14: {
						v74 = lda_u64(v36, v68);
						v76 = lda_u32_o(add64(v74, v61), v68);
						v78 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v79 = add64(a0, splat64(192u64 as u64));
						v80 = lda_u64(v79, v68);
						v81 = lda_u64(v79, v68);
						v82 = add64(a0, splat64(200u64 as u64));
						v83 = lda_u32(v82, v68);
						v85 = lda_u32_o(add64(v81, splat64(324u64 as u64)), v68);
						v92 = lda_u32_o(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v68);
						v94 = i278157603036c9f3(cx, fp.wrapping_add(38912), v68, a0, v42, v78, v92);
						v95 = lda_u64(v34, v68);
						v96 = add64(a0, splat64(208u64 as u64));
						v97 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(38912), v68, v95, v96, v42);
						v99 = ceq_r(v94, splat(4294967295u32 as u32));
						v100 = and_r(v68, v99);
						v101 = any(&v100);
						if v101 {
							'b17: {
								v111 = cne_r(v97, splat(4294967295u32 as u32));
								v112 = and_r(v100, v111);
								v113 = bic_r(v100, v111);
								v114 = any(&v112);
								if v114 {
									v122 = i557e2a7a6c47fcab(cx, fp.wrapping_add(38912), v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
									v125 = v122;
									break 'b17;
								} else {
									v125 = splat(v17 as u32);
									break 'b17;
								}
							}
							v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
							v128 = orr_r(v55, v100);
							(v117, v118) = (v128, v127);
							break 'b14;
						} else {
							(v117, v118) = (v55, splat(0u32 as u32));
							break 'b14;
						}
					}
					v119 = bic_r(v68, v117);
					v120 = any(&v119);
					if v120 {
						v130 = lda_u64(v36, v119);
						v132 = lda_u32_o(add64(v130, v61), v119);
						v135 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v136 = lda_u64(v34, v119);
						v143 = lda_u32_o(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v119);
						v144 = ceq_r(v143, splat(4294967295u32 as u32));
						v146 = and_r(v135, v144);
						v147 = and_r(v119, v146);
						v148 = bsl_r(v147, splat(0u32 as u32), v118);
						v149 = orr_r(v117, v147);
						v150 = bic_r(v119, v149);
						v151 = any(&v150);
						if v151 {
							'b34: {
								v154 = v135;
								v155 = and_r(v150, v154);
								v156 = bic_r(v150, v154);
								v157 = any(&v155);
								if v157 {
									v160 = v144;
									v161 = bic_r(v155, v160);
									v162 = any(&v161);
									if v162 {
										'b48: {
											v179 = fla((fp as u64).wrapping_add(44800), 80);
											v180 = (l64(a0)[first(&v161) & 7] as u64);
											v182 = eq64(a0, splat64(v180 as u64));
											v183 = bic_r(v161, v182);
											v184 = any(&v183);
											if v184 {
												i84134519602428a4(cx, fp.wrapping_add(48128), v161, a0, v143);
												v188 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											} else {
												i0815234aaab6cd3b(cx, fp.wrapping_add(48128), v161, v180, v143);
												v192 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v161, 80);
												break 'b48;
											}
										}
										v196 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v197 = bsl_r(v161, v196, splat(0u32 as u32));
										v165 = v197;
										break 'b34;
									} else {
										v165 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v165 = splat(v17 as u32);
									break 'b34;
								}
							}
							'b49: {
								v166 = bsl_r(v156, splat(0u32 as u32), v165);
								v167 = lda_u64(v34, v150);
								v168 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(38912), v150, v167, v96, v42);
								v169 = lda_u64(v36, v150);
								v171 = lda_u32_o(add64(v169, v61), v150);
								v174 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v171.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v175 = v174;
								v176 = and_r(v150, v175);
								v177 = any(&v176);
								if v177 {
									v199 = lda_u64(v79, v176);
									v200 = lda_u64(v79, v176);
									v201 = lda_u32(v82, v176);
									v203 = lda_u32_o(add64(v200, splat64(324u64 as u64)), v176);
									v210 = lda_u32_o(add64(v199, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v203, v201), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v176);
									v213 = bsl_r(v176, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v210.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v174);
									v216 = v213;
									break 'b49;
								} else {
									v216 = v174;
									break 'b49;
								}
							}
							'b61: {
								v217 = fla((fp as u64).wrapping_add(13056), 384);
								v218 = fla((fp as u64).wrapping_add(25344), 384);
								v219 = (l64(a0)[first(&v150) & 7] as u64);
								v221 = eq64(a0, splat64(v219 as u64));
								v222 = bic_r(v150, v221);
								v223 = any(&v222);
								if v223 {
									i5f494faccb92f400(cx, fp.wrapping_add(38912), v150, a0, a1, v42, v94);
									v226 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								} else {
									ibab703dbf9a6ea19(cx, fp.wrapping_add(38912), v150, v219, a1, v42, v94);
									v230 = fla((fp as u64).wrapping_add(74752), 384);
									cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(74752), &v150, 384);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25344), &v150, 384);
							i5e407a20951fcd50(cx, fp.wrapping_add(38912), v150, a0, v217, a1, v42, v168);
							v235 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(38912), v150, v217);
							(v237, v238, v239, v240, v241) = (v150, v235, v149, splat(0u32 as u32), v148);
							'l67: loop {
								'b84: {
									v242 = any(&v237);
									if v242 {
										v251 = cne_r(v238, splat(4294967295u32 as u32));
										v252 = and_r(v237, v251);
										v253 = any(&v252);
										if v253 {
											'b100: {
												v256 = and_r(v252, v154);
												v257 = any(&v256);
												if v257 {
													'b109: {
														v260 = cge_r(v238, v166);
														v261 = v260;
														v262 = bic_r(v256, v261);
														v263 = any(&v262);
														if v263 {
															v273 = iec7eb6c3704fd513(cx, fp.wrapping_add(38912), v262, a0, v143, v238);
															v275 = bsl_r(v262, ceq_r(v273, R([vdupq_n_u32(0); 2])), v260);
															v278 = v275;
															break 'b109;
														} else {
															v278 = v260;
															break 'b109;
														}
													}
													v279 = bsl_r(v256, v278, v135);
													v266 = v279;
													break 'b100;
												} else {
													v266 = v135;
													break 'b100;
												}
											}
											'b120: {
												v267 = v266;
												v268 = and_r(v252, v267);
												v269 = bic_r(v252, v268);
												v270 = bic_r(v269, v239);
												v271 = any(&v270);
												if v271 {
													v281 = i876bf4b0eb082c54(cx, fp.wrapping_add(49664), v270, a0, a1, v42, v94, v238, splat(4294967295u32 as u32));
													v283 = ceq_r(v281, R([vdupq_n_u32(0); 2]));
													v284 = and_r(v270, v283);
													v285 = orr_r(v268, v284);
													v286 = bic_r(v270, v285);
													v287 = bic_r(v286, v239);
													v288 = any(&v287);
													if v288 {
														'b135: {
															v297 = cne_r(v168, splat(4294967295u32 as u32));
															v298 = v297;
															v299 = and_r(v287, v298);
															v300 = any(&v299);
															if v300 {
																v303 = lda_u64(v34, v299);
																v304 = i698c8c7fa72db30b(cx, fp.wrapping_add(38912), v299, a0, v303, v96, v42, v168, v94, v238, v216);
																v306 = bsl_r(v299, ceq_r(v304, R([vdupq_n_u32(0); 2])), v297);
																v309 = v306;
																break 'b135;
															} else {
																v309 = v297;
																break 'b135;
															}
														}
														v310 = v309;
														v311 = and_r(v287, v310);
														v312 = orr_r(v285, v311);
														v313 = bic_r(v287, v312);
														v314 = bic_r(v313, v239);
														v315 = any(&v314);
														if v315 {
															v317 = ie259242a20ae1836(cx, fp.wrapping_add(38912), v314, a0, a1, v238, splat((1i64 as i32) as u32), a3, a4, v240);
															v318 = bsl_r(v314, v317, v240);
															if a2 {
																v321 = bsl_r(v314, v317, v241);
																v322 = orr_r(v239, v314);
																(v291, v292, v293) = (v322, v318, v321);
																break 'b120;
															} else {
																(v291, v292, v293) = (v239, v318, v241);
																break 'b120;
															}
														} else {
															(v291, v292, v293) = (v239, v240, v241);
															break 'b120;
														}
													} else {
														(v291, v292, v293) = (v239, v240, v241);
														break 'b120;
													}
												} else {
													(v291, v292, v293) = (v239, v240, v241);
													break 'b120;
												}
											}
											v294 = bic_r(v252, v291);
											v295 = any(&v294);
											if v295 {
												v325 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(38912), v294, v217);
												(v237, v238, v239, v240, v241) = (v294, v325, v291, v292, v293);
												continue 'l67;
											} else {
												(v244, v245, v246) = (v291, v292, v293);
												break 'b84;
											}
										} else {
											(v244, v245, v246) = (v239, v240, v241);
											break 'b84;
										}
									} else {
										(v244, v245, v246) = (v239, v240, v241);
										break 'b84;
									}
								}
								v247 = bic_r(v150, v244);
								v248 = any(&v247);
								if v248 {
									'b112: {
										v329 = cne_r(v168, splat(4294967295u32 as u32));
										v330 = and_r(v247, v329);
										v331 = bic_r(v247, v329);
										v332 = any(&v330);
										if v332 {
											v335 = i557e2a7a6c47fcab(cx, fp.wrapping_add(38912), v330, a0, a1, v168, a2, a3, a4, v245);
											v338 = v335;
											break 'b112;
										} else {
											v338 = splat(v17 as u32);
											break 'b112;
										}
									}
									v340 = bsl_r(v247, bsl_r(v331, v245, v338), v246);
									v341 = orr_r(v244, v247);
									(v104, v105, v106) = (v341, v340, v245);
									break 'b11;
								} else {
									(v104, v105, v106) = (v244, v246, v245);
									break 'b11;
								}
							}
						} else {
							(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v104, v105, v106) = (v55, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v107 = bic_r(v56, v104);
			v108 = any(&v107);
			if v108 {
				'b26: {
					v343 = lda_u64(v34, v107);
					v344 = add64(a0, splat64(208u64 as u64));
					v345 = i5ca7bb0157efcb52(cx, fp.wrapping_add(38912), v107, v343, v344, v42);
					v347 = cne_r(v345, splat(4294967295u32 as u32));
					v348 = and_r(v107, v347);
					v349 = any(&v348);
					if v349 {
						v352 = fla((fp as u64).wrapping_add(38912), 56);
						cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v348, 56);
						v354 = fla((fp as u64).wrapping_add(38920), 56);
						v355 = ld_u64(((fp as u64).wrapping_add(38920)) as *const u8, iota(0), 56);
						v360 = lda_u32_o(add64(v355, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v345)), R([vdupq_n_u32(0); 2]))), v348);
						v361 = i82055329e95bfa85(cx, fp.wrapping_add(38912), v348, v344, v345);
						v363 = cge_r(v360, v361);
						v364 = and_r(v348, v363);
						v365 = bsl_r(v364, splat(0u32 as u32), v105);
						v366 = orr_r(v104, v364);
						v367 = bic_r(v348, v366);
						v368 = any(&v367);
						if v368 {
							v377 = fla((fp as u64).wrapping_add(44544), 56);
							cpy(at((fp as u64).wrapping_add(44544), iota(0), 56), l64(v344), &v367, 56);
							v379 = ld_u64(((fp as u64).wrapping_add(44544)) as *const u8, iota(0), 56);
							v380 = fla((fp as u64).wrapping_add(44576), 56);
							v381 = ld_u32(((fp as u64).wrapping_add(44576)) as *const u8, iota(0), 56);
							v386 = lda_u32_o(add64(v379, mul64(cat_w(add_r(v381, v345), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v367);
							v387 = if7c502eb9662b5bd(cx, fp.wrapping_add(47104), v367, a0, v386);
							(v390, v391, v392, v393, v394) = (v367, v360, v366, v106, v365);
							'l29: loop {
								'b45: {
									v395 = any(&v390);
									if v395 {
										v405 = clt_r(v391, v361);
										v406 = and_r(v390, v405);
										v407 = any(&v406);
										if v407 {
											'b57: {
												v410 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(38912), v406, a0);
												v412 = ne64(v410, splat64(0u64 as u64));
												v413 = and_r(v406, v412);
												v414 = any(&v413);
												if v414 {
													{ let mut b = bits(&v413); if b != 0 { let a = l64(add64(v410, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v421 = ie601b42a3d90adc3(cx, fp.wrapping_add(38912), v406, a0, a1, v387, v391);
												v423 = ceq_r(v421, R([vdupq_n_u32(0); 2]));
												v424 = and_r(v406, v423);
												v425 = bic_r(v406, v424);
												v426 = bic_r(v425, v392);
												v427 = any(&v426);
												if v427 {
													v430 = lda_u64(add64(v387, splat64(600u64 as u64)), v426);
													v436 = lda_u32(add64(v387, add64(v430, mul64(splat64(4u64 as u64), cat_w(v391, R([vdupq_n_u32(0); 2]))))), v426);
													v437 = ie259242a20ae1836(cx, fp.wrapping_add(38912), v426, a0, a1, v391, v436, a3, a4, v393);
													v438 = bsl_r(v426, v437, v393);
													if a2 {
														v447 = bsl_r(v426, v437, v394);
														v448 = orr_r(v392, v426);
														(v441, v442, v443) = (v448, v438, v447);
														break 'b70;
													} else {
														(v441, v442, v443) = (v392, v438, v394);
														break 'b70;
													}
												} else {
													(v441, v442, v443) = (v392, v393, v394);
													break 'b70;
												}
											}
											v444 = bic_r(v406, v441);
											v445 = any(&v444);
											if v445 {
												v451 = add_r(v391, splat(1u32 as u32));
												(v390, v391, v392, v393, v394) = (v444, v451, v441, v442, v443);
												continue 'l29;
											} else {
												(v397, v398, v399) = (v441, v442, v443);
												break 'b45;
											}
										} else {
											(v397, v398, v399) = (v392, v393, v394);
											break 'b45;
										}
									} else {
										(v397, v398, v399) = (v392, v393, v394);
										break 'b45;
									}
								}
								v400 = bic_r(v367, v397);
								v401 = bsl_r(v400, v398, v399);
								v402 = orr_r(v397, v400);
								(v371, v372, v373) = (v402, v401, v398);
								break 'b26;
							}
						} else {
							(v371, v372, v373) = (v366, v365, v106);
							break 'b26;
						}
					} else {
						(v371, v372, v373) = (v104, v105, v106);
						break 'b26;
					}
				}
				v374 = bic_r(v107, v371);
				v375 = any(&v374);
				if v375 {
					v454 = fla((fp as u64).wrapping_add(38912), 56);
					cpy(at((fp as u64).wrapping_add(38912), iota(0), 56), l64(v344), &v374, 56);
					v456 = fla((fp as u64).wrapping_add(38952), 56);
					v457 = ld_u32(((fp as u64).wrapping_add(38952)) as *const u8, iota(0), 56);
					v458 = cle_r(v457, splat(1u32 as u32));
					v459 = v458;
					v460 = bic_r(v374, v459);
					v461 = fla((fp as u64).wrapping_add(38956), 56);
					v462 = ld_u32(((fp as u64).wrapping_add(38956)) as *const u8, iota(0), 56);
					v466 = ceq_r(orr_r(v458, ceq_r(v462, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v467 = and_r(v374, v466);
					v468 = bsl_r(v467, splat(0u32 as u32), v372);
					v469 = orr_r(v371, v467);
					v470 = bic_r(v374, v469);
					v471 = any(&v470);
					if v471 {
						'b54: {
							v474 = lda_u64(v34, v470);
							v475 = mul_r(splat(8u32 as u32), v42);
							v481 = lda_u32_o(add64(v474, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v482 = lda_u64(v34, v470);
							v488 = lda_u32_o(add64(v482, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v475, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v470);
							v489 = ceq_r(v481, splat(4294967295u32 as u32));
							v490 = v489;
							v491 = bic_r(v470, v490);
							v492 = any(&v491);
							if v492 {
								'b58: {
									v495 = fla((fp as u64).wrapping_add(44800), 80);
									v496 = (l64(a0)[first(&v491) & 7] as u64);
									v498 = eq64(a0, splat64(v496 as u64));
									v499 = bic_r(v491, v498);
									v500 = any(&v499);
									if v500 {
										i84134519602428a4(cx, fp.wrapping_add(48128), v491, a0, v481);
										v525 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									} else {
										i0815234aaab6cd3b(cx, fp.wrapping_add(48128), v491, v496, v481);
										v529 = fla((fp as u64).wrapping_add(56832), 80);
										cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v491, 80);
										break 'b58;
									}
								}
								v533 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v534 = bsl_r(v491, v533, splat(0u32 as u32));
								v503 = v534;
								break 'b54;
							} else {
								v503 = splat(0u32 as u32);
								break 'b54;
							}
						}
						'b66: {
							v504 = lda_u64(v36, v470);
							v506 = lda_u32_o(add64(v504, v61), v470);
							v510 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v506.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v511 = bic_r(v470, v510);
							v513 = bsl_r(v511, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v514 = i91795f945d57406d(cx, fp.wrapping_add(38912), v470, a0);
							v515 = v513;
							v516 = i18ad3cf20d21b8d5(cx, fp.wrapping_add(38912), v470, v344, v515, v514);
							v517 = sub_r(R([vdupq_n_u32(0); 2]), v515);
							v518 = i18ad3cf20d21b8d5(cx, fp.wrapping_add(38912), v470, v344, v517, v514);
							v520 = ceq_r(v488, splat(4294967295u32 as u32));
							v521 = and_r(v470, v520);
							v522 = any(&v521);
							if v522 {
								v538 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
								v539 = and_r(v521, v538);
								v540 = bsl_r(v539, splat(0u32 as u32), v468);
								v541 = orr_r(v469, v539);
								v542 = bic_r(v521, v541);
								v543 = any(&v542);
								if v543 {
									'b79: {
										v552 = fla((fp as u64).wrapping_add(13312), 384);
										v553 = fla((fp as u64).wrapping_add(25600), 384);
										v554 = (l64(a0)[first(&v542) & 7] as u64);
										v556 = eq64(a0, splat64(v554 as u64));
										v557 = bic_r(v542, v556);
										v558 = any(&v557);
										if v558 {
											i158a0d803a716f05(cx, fp.wrapping_add(38912), v542, a0, v481);
											v562 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										} else {
											idff2b70122c071c7(cx, fp.wrapping_add(38912), v542, v554, v481);
											v566 = fla((fp as u64).wrapping_add(57344), 384);
											cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(57344), &v542, 384);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25600), &v542, 384);
									v570 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(38912), v542, v552);
									(v572, v573, v574, v575, v576) = (v542, v570, v541, v373, v540);
									'l85: loop {
										'b105: {
											v577 = any(&v572);
											if v577 {
												v587 = cne_r(v573, splat(4294967295u32 as u32));
												v588 = and_r(v572, v587);
												v589 = any(&v588);
												if v589 {
													'b121: {
														v592 = i876bf4b0eb082c54(cx, fp.wrapping_add(38912), v588, a0, a1, v42, v481, v573, v52);
														v593 = ceq_r(v592, R([vdupq_n_u32(0); 2]));
														v594 = v593;
														v595 = bic_r(v588, v594);
														v596 = any(&v595);
														if v596 {
															v599 = i4de6851039450585(cx, fp.wrapping_add(38912), v595, a0, a1, v42, v573, (-1i64 as i32));
															v601 = bsl_r(v595, ceq_r(v599, R([vdupq_n_u32(0); 2])), v593);
															v604 = v601;
															break 'b121;
														} else {
															v604 = v593;
															break 'b121;
														}
													}
													'b138: {
														v605 = v604;
														v606 = and_r(v588, v605);
														v607 = bic_r(v588, v606);
														v608 = bic_r(v607, v574);
														v609 = any(&v608);
														if v609 {
															'b144: {
																v611 = i6ba0e65c8fe84906(cx, fp.wrapping_add(38912), v608, a0, a1, v42, a5, v573, v517, v481, a3, a4, v575);
																v612 = bsl_r(v608, v611, v575);
																if a2 {
																	v622 = bsl_r(v608, cgt_r(v612, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																	v625 = v622;
																	break 'b144;
																} else {
																	v625 = splat(if a2 { u32::MAX } else { 0 });
																	break 'b144;
																}
															}
															v626 = v625;
															v627 = and_r(v608, v626);
															v628 = bsl_r(v627, v612, v576);
															v629 = orr_r(v574, v627);
															(v615, v616, v617) = (v629, v612, v628);
															break 'b138;
														} else {
															(v615, v616, v617) = (v574, v575, v576);
															break 'b138;
														}
													}
													v618 = bic_r(v588, v615);
													v619 = any(&v618);
													if v619 {
														v631 = i6bfe5e267ebafbc7(cx, fp.wrapping_add(38912), v618, v552);
														(v572, v573, v574, v575, v576) = (v618, v631, v615, v616, v617);
														continue 'l85;
													} else {
														(v579, v580, v581) = (v615, v616, v617);
														break 'b105;
													}
												} else {
													(v579, v580, v581) = (v574, v575, v576);
													break 'b105;
												}
											} else {
												(v579, v580, v581) = (v574, v575, v576);
												break 'b105;
											}
										}
										v582 = bic_r(v542, v579);
										v583 = bsl_r(v582, v580, v581);
										v584 = orr_r(v579, v582);
										(v546, v547, v548) = (v584, v580, v583);
										break 'b66;
									}
								} else {
									(v546, v547, v548) = (v541, v373, v540);
									break 'b66;
								}
							} else {
								(v546, v547, v548) = (v469, v373, v468);
								break 'b66;
							}
						}
						v549 = bic_r(v470, v546);
						v550 = any(&v549);
						if v550 {
							'b88: {
								v634 = i8f34ca7bb06c4b77(cx, fp.wrapping_add(38912), v549, a0);
								v635 = v516;
								v636 = and_r(v549, v635);
								v637 = bic_r(v549, v635);
								v638 = any(&v636);
								if v638 {
									v641 = bic_r(v636, v520);
									v642 = any(&v641);
									if v642 {
										'b106: {
											v648 = fla((fp as u64).wrapping_add(44800), 80);
											v649 = (l64(a0)[first(&v641) & 7] as u64);
											v651 = eq64(a0, splat64(v649 as u64));
											v652 = bic_r(v641, v651);
											v653 = any(&v652);
											if v653 {
												i84134519602428a4(cx, fp.wrapping_add(48128), v641, a0, v488);
												v657 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											} else {
												i0815234aaab6cd3b(cx, fp.wrapping_add(48128), v641, v649, v488);
												v661 = fla((fp as u64).wrapping_add(56832), 80);
												cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(56832), &v641, 80);
												break 'b106;
											}
										}
										v665 = ld_u32(((fp as u64).wrapping_add(44800).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v666 = bsl_r(v641, v665, splat(0u32 as u32));
										v645 = v666;
										break 'b88;
									} else {
										v645 = splat(0u32 as u32);
										break 'b88;
									}
								} else {
									v645 = splat(v17 as u32);
									break 'b88;
								}
							}
							v646 = bsl_r(v637, v503, v645);
							(v668, v669, v670, v671, v672) = (v549, v503, v546, v547, v548);
							'l97: loop {
								'b117: {
									v673 = any(&v668);
									if v673 {
										v682 = clt_r(v669, v646);
										v683 = and_r(v668, v682);
										v684 = any(&v683);
										if v684 {
											'b132: {
												v688 = ne64(v634, splat64(0u64 as u64));
												v689 = and_r(v683, v688);
												v690 = any(&v689);
												if v690 {
													{ let mut b = bits(&v689); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v697 = iec7eb6c3704fd513(cx, fp.wrapping_add(38912), v683, a0, v488, v669);
												v698 = ceq_r(v697, R([vdupq_n_u32(0); 2]));
												v699 = v698;
												v700 = bic_r(v683, v699);
												v701 = any(&v700);
												if v701 {
													v703 = i876bf4b0eb082c54(cx, fp.wrapping_add(38912), v700, a0, a1, v42, v488, v669, v52);
													v705 = bsl_r(v700, ceq_r(v703, R([vdupq_n_u32(0); 2])), v698);
													v708 = v705;
													break 'b147;
												} else {
													v708 = v698;
													break 'b147;
												}
											}
											'b157: {
												v709 = v708;
												v710 = bic_r(v683, v709);
												v711 = any(&v710);
												if v711 {
													v713 = i4de6851039450585(cx, fp.wrapping_add(38912), v710, a0, a1, v42, v669, (1i64 as i32));
													v715 = bsl_r(v710, ceq_r(v713, R([vdupq_n_u32(0); 2])), v708);
													v718 = v715;
													break 'b157;
												} else {
													v718 = v708;
													break 'b157;
												}
											}
											'b169: {
												v719 = v718;
												v720 = and_r(v683, v719);
												v721 = bic_r(v683, v720);
												v722 = bic_r(v721, v670);
												v723 = any(&v722);
												if v723 {
													'b174: {
														v725 = i6ba0e65c8fe84906(cx, fp.wrapping_add(38912), v722, a0, a1, v42, a5, v669, v515, v488, a3, a4, v671);
														v726 = bsl_r(v722, v725, v671);
														if a2 {
															v736 = bsl_r(v722, cgt_r(v726, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
															v739 = v736;
															break 'b174;
														} else {
															v739 = splat(if a2 { u32::MAX } else { 0 });
															break 'b174;
														}
													}
													v740 = v739;
													v741 = and_r(v722, v740);
													v742 = bsl_r(v741, v726, v672);
													v743 = orr_r(v670, v741);
													(v729, v730, v731) = (v743, v726, v742);
													break 'b169;
												} else {
													(v729, v730, v731) = (v670, v671, v672);
													break 'b169;
												}
											}
											v732 = bic_r(v683, v729);
											v733 = any(&v732);
											if v733 {
												v745 = add_r(v669, splat(1u32 as u32));
												(v668, v669, v670, v671, v672) = (v732, v745, v729, v730, v731);
												continue 'l97;
											} else {
												(v675, v676, v677) = (v729, v730, v731);
												break 'b117;
											}
										} else {
											(v675, v676, v677) = (v670, v671, v672);
											break 'b117;
										}
									} else {
										(v675, v676, v677) = (v670, v671, v672);
										break 'b117;
									}
								}
								v678 = bic_r(v549, v675);
								v679 = any(&v678);
								if v679 {
									v750 = orr_r(v489, ceq_r(v518, R([vdupq_n_u32(0); 2])));
									v751 = and_r(v678, v750);
									v752 = bsl_r(v751, v676, v677);
									v753 = orr_r(v675, v751);
									v754 = bic_r(v678, v753);
									v755 = any(&v754);
									if v755 {
										(v760, v761) = (v754, v488);
										'l141: loop {
											'b156: {
												v762 = any(&v760);
												if v762 {
													v769 = cne_r(v761, splat(4294967295u32 as u32));
													v772 = and_r(v769, cne_r(v761, v481));
													v773 = and_r(v760, v772);
													v774 = any(&v773);
													if v774 {
														'b164: {
															v777 = fla((fp as u64).wrapping_add(13824), 80);
															v778 = (l64(a0)[first(&v773) & 7] as u64);
															v780 = eq64(a0, splat64(v778 as u64));
															v781 = bic_r(v773, v780);
															v782 = any(&v781);
															if v782 {
																i84134519602428a4(cx, fp.wrapping_add(38912), v773, a0, v761);
																v786 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															} else {
																i0815234aaab6cd3b(cx, fp.wrapping_add(38912), v773, v778, v761);
																v790 = fla((fp as u64).wrapping_add(47616), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47616), &v773, 80);
																break 'b164;
															}
														}
														v794 = ld_u32(((fp as u64).wrapping_add(13824).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v795 = bsl_r(v773, v794, v761);
														v796 = bic_r(v773, v753);
														(v760, v761) = (v796, v795);
														continue 'l141;
													} else {
														break 'b156;
													}
												} else {
													break 'b156;
												}
											}
											'b166: {
												v765 = ceq_r(v761, v481);
												v766 = and_r(v754, v765);
												v767 = any(&v766);
												if v767 {
													v798 = bsl_r(v766, v488, v761);
													(v807, v808, v809, v810, v811, v812) = (v766, v798, splat(v17 as u32), v753, v676, v752);
													'l165: loop {
														'b179: {
															v813 = any(&v807);
															if v813 {
																v820 = cne_r(v808, v481);
																v821 = and_r(v807, v820);
																v822 = any(&v821);
																if v822 {
																	'b185: {
																		v825 = fla((fp as u64).wrapping_add(13824), 80);
																		v826 = fla((fp as u64).wrapping_add(16384), 80);
																		v827 = (l64(a0)[first(&v821) & 7] as u64);
																		v829 = eq64(a0, splat64(v827 as u64));
																		v830 = bic_r(v821, v829);
																		v831 = any(&v830);
																		if v831 {
																			i84134519602428a4(cx, fp.wrapping_add(38912), v821, a0, v808);
																			v835 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		} else {
																			i0815234aaab6cd3b(cx, fp.wrapping_add(38912), v821, v827, v808);
																			v839 = fla((fp as u64).wrapping_add(47616), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47616), &v821, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v821, 80);
																	v844 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v845 = bsl_r(v821, v844, v809);
																	v846 = ib43c08829b080cd1(cx, fp.wrapping_add(38912), v821, v825);
																	(v848, v849, v850, v851, v852) = (v821, 0u32, v810, v811, v812);
																	'l189: loop {
																		'b197: {
																			v853 = any(&v848);
																			if v853 {
																				v862 = clt_r(splat(v849 as u32), v846);
																				v863 = and_r(v848, v862);
																				v864 = any(&v863);
																				if v864 {
																					'b203: {
																						v868 = ne64(v634, splat64(0u64 as u64));
																						v869 = and_r(v863, v868);
																						v870 = any(&v869);
																						if v870 {
																							{ let mut b = bits(&v869); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v877 = i40ad3f85f446f80f(cx, fp.wrapping_add(38912), v863, a0, v825, splat(v849 as u32));
																						v878 = ceq_r(v877, splat(4294967295u32 as u32));
																						v880 = orr_r(v878, cge_r(v877, v503));
																						v881 = v880;
																						v882 = bic_r(v863, v881);
																						v883 = any(&v882);
																						if v883 {
																							v885 = iec7eb6c3704fd513(cx, fp.wrapping_add(38912), v882, a0, v845, v877);
																							v887 = bsl_r(v882, ceq_r(v885, R([vdupq_n_u32(0); 2])), v880);
																							v890 = v887;
																							break 'b209;
																						} else {
																							v890 = v880;
																							break 'b209;
																						}
																					}
																					'b215: {
																						v891 = v890;
																						v892 = bic_r(v863, v891);
																						v893 = any(&v892);
																						if v893 {
																							v895 = i876bf4b0eb082c54(cx, fp.wrapping_add(38912), v892, a0, a1, v42, v481, v877, v52);
																							v897 = bsl_r(v892, ceq_r(v895, R([vdupq_n_u32(0); 2])), v890);
																							v900 = v897;
																							break 'b215;
																						} else {
																							v900 = v890;
																							break 'b215;
																						}
																					}
																					'b223: {
																						v901 = v900;
																						v902 = bic_r(v863, v901);
																						v903 = any(&v902);
																						if v903 {
																							v905 = i4de6851039450585(cx, fp.wrapping_add(38912), v902, a0, a1, v42, v877, (-1i64 as i32));
																							v907 = bsl_r(v902, ceq_r(v905, R([vdupq_n_u32(0); 2])), v900);
																							v910 = v907;
																							break 'b223;
																						} else {
																							v910 = v900;
																							break 'b223;
																						}
																					}
																					'b231: {
																						v911 = v910;
																						v912 = and_r(v863, v911);
																						v913 = bic_r(v863, v912);
																						v914 = bic_r(v913, v850);
																						v915 = any(&v914);
																						if v915 {
																							'b232: {
																								v917 = i6ba0e65c8fe84906(cx, fp.wrapping_add(38912), v914, a0, a1, v42, a5, v877, v517, v481, a3, a4, v851);
																								v918 = bsl_r(v914, v917, v851);
																								if a2 {
																									v928 = bsl_r(v914, cgt_r(v918, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																									v931 = v928;
																									break 'b232;
																								} else {
																									v931 = splat(if a2 { u32::MAX } else { 0 });
																									break 'b232;
																								}
																							}
																							v932 = v931;
																							v933 = and_r(v914, v932);
																							v934 = bsl_r(v933, v918, v852);
																							v935 = orr_r(v850, v933);
																							(v921, v922, v923) = (v935, v918, v934);
																							break 'b231;
																						} else {
																							(v921, v922, v923) = (v850, v851, v852);
																							break 'b231;
																						}
																					}
																					v924 = bic_r(v863, v921);
																					v925 = any(&v924);
																					if v925 {
																						v937 = v849.wrapping_add(1u32);
																						(v848, v849, v850, v851, v852) = (v924, v937, v921, v922, v923);
																						continue 'l189;
																					} else {
																						(v855, v856, v857) = (v921, v922, v923);
																						break 'b197;
																					}
																				} else {
																					(v855, v856, v857) = (v850, v851, v852);
																					break 'b197;
																				}
																			} else {
																				(v855, v856, v857) = (v850, v851, v852);
																				break 'b197;
																			}
																		}
																		v858 = bic_r(v821, v855);
																		v859 = bsl_r(v858, v845, v808);
																		(v807, v808, v809, v810, v811, v812) = (v858, v859, v845, v855, v856, v857);
																		continue 'l165;
																	}
																} else {
																	break 'b179;
																}
															} else {
																break 'b179;
															}
														}
														v815 = bic_r(v766, v810);
														v816 = bsl_r(v815, v811, v812);
														v817 = orr_r(v810, v815);
														(v801, v802, v803) = (v817, v811, v816);
														break 'b166;
													}
												} else {
													(v801, v802, v803) = (v753, v676, v752);
													break 'b166;
												}
											}
											v804 = bic_r(v754, v801);
											v805 = any(&v804);
											if v805 {
												(v942, v943, v944, v945, v946) = (v804, 0u32, v801, v802, v803);
												'l180: loop {
													'b188: {
														v947 = any(&v942);
														if v947 {
															v956 = clt_r(splat(v943 as u32), v503);
															v957 = and_r(v942, v956);
															v958 = any(&v957);
															if v958 {
																'b194: {
																	v962 = ne64(v634, splat64(0u64 as u64));
																	v963 = and_r(v957, v962);
																	v964 = any(&v963);
																	if v964 {
																		{ let mut b = bits(&v963); if b != 0 { let a = l64(add64(v634, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v971 = iec7eb6c3704fd513(cx, fp.wrapping_add(38912), v957, a0, v481, splat(v943 as u32));
																	v972 = ceq_r(v971, R([vdupq_n_u32(0); 2]));
																	v973 = v972;
																	v974 = bic_r(v957, v973);
																	v975 = any(&v974);
																	if v975 {
																		v977 = iec7eb6c3704fd513(cx, fp.wrapping_add(38912), v974, a0, v488, splat(v943 as u32));
																		v978 = bsl_r(v974, v977, v972);
																		v981 = v978;
																		break 'b202;
																	} else {
																		v981 = v972;
																		break 'b202;
																	}
																}
																'b208: {
																	v982 = v981;
																	v983 = bic_r(v957, v982);
																	v984 = any(&v983);
																	if v984 {
																		v986 = i876bf4b0eb082c54(cx, fp.wrapping_add(38912), v983, a0, a1, v42, v481, splat(v943 as u32), v52);
																		v988 = bsl_r(v983, ceq_r(v986, R([vdupq_n_u32(0); 2])), v981);
																		v991 = v988;
																		break 'b208;
																	} else {
																		v991 = v981;
																		break 'b208;
																	}
																}
																'b214: {
																	v992 = v991;
																	v993 = bic_r(v957, v992);
																	v994 = any(&v993);
																	if v994 {
																		v996 = i4de6851039450585(cx, fp.wrapping_add(38912), v993, a0, a1, v42, splat(v943 as u32), (-1i64 as i32));
																		v998 = bsl_r(v993, ceq_r(v996, R([vdupq_n_u32(0); 2])), v991);
																		v1001 = v998;
																		break 'b214;
																	} else {
																		v1001 = v991;
																		break 'b214;
																	}
																}
																'b222: {
																	v1002 = v1001;
																	v1003 = and_r(v957, v1002);
																	v1004 = bic_r(v957, v1003);
																	v1005 = bic_r(v1004, v944);
																	v1006 = any(&v1005);
																	if v1006 {
																		'b224: {
																			v1008 = i6ba0e65c8fe84906(cx, fp.wrapping_add(38912), v1005, a0, a1, v42, a5, splat(v943 as u32), v517, v481, a3, a4, v945);
																			v1009 = bsl_r(v1005, v1008, v945);
																			if a2 {
																				v1019 = bsl_r(v1005, cgt_r(v1009, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																				v1022 = v1019;
																				break 'b224;
																			} else {
																				v1022 = splat(if a2 { u32::MAX } else { 0 });
																				break 'b224;
																			}
																		}
																		v1023 = v1022;
																		v1024 = and_r(v1005, v1023);
																		v1025 = bsl_r(v1024, v1009, v946);
																		v1026 = orr_r(v944, v1024);
																		(v1012, v1013, v1014) = (v1026, v1009, v1025);
																		break 'b222;
																	} else {
																		(v1012, v1013, v1014) = (v944, v945, v946);
																		break 'b222;
																	}
																}
																v1015 = bic_r(v957, v1012);
																v1016 = any(&v1015);
																if v1016 {
																	v1028 = v943.wrapping_add(1u32);
																	(v942, v943, v944, v945, v946) = (v1015, v1028, v1012, v1013, v1014);
																	continue 'l180;
																} else {
																	(v949, v950, v951) = (v1012, v1013, v1014);
																	break 'b188;
																}
															} else {
																(v949, v950, v951) = (v944, v945, v946);
																break 'b188;
															}
														} else {
															(v949, v950, v951) = (v944, v945, v946);
															break 'b188;
														}
													}
													v952 = bic_r(v804, v949);
													v953 = bsl_r(v952, v950, v951);
													v72 = v953;
													break 'b8;
												}
											} else {
												v72 = v803;
												break 'b8;
											}
										}
									} else {
										v72 = v752;
										break 'b8;
									}
								} else {
									v72 = v677;
									break 'b8;
								}
							}
						} else {
							v72 = v548;
							break 'b8;
						}
					} else {
						v72 = v468;
						break 'b8;
					}
				} else {
					v72 = v372;
					break 'b8;
				}
			} else {
				v72 = v105;
				break 'b8;
			}
		} else {
			v72 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v72;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78b897c05e9bb656(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: u64;
	let mut v70: u64;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v178: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v56 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
				v70 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v62, v68);
				if ((v70 != 0u64)) {
					(((v70.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v70.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v83, v84, v85) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v83.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v83.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(34816);
								i7612cbf509523122(cx, fp.wrapping_add(46592), v115, v146, v142, v145, true);
								v150 = (fp as u64).wrapping_add(66560);
								core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
								v153 = (((v148.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v115, splat(v153 as u32), v84);
								v155 = v142.wrapping_add(4u64);
								v156 = (((v155 as u64)) as *const u32).read_unaligned();
								v157 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v115, v146, v156);
								v158 = v153;
								v159 = (fp as u64).wrapping_add(43776);
								ieb18acef1b9e67bd(cx, fp.wrapping_add(46592), v115, v157, v158);
								v161 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v161 as u64) as *const u8, (v159 as u64) as *mut u8, 64);
								v164 = (((v159.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v165 = bsl_r(v115, splat(v164 as u32), v85);
								v166 = (((v155 as u64)) as *const u32).read_unaligned();
								v167 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v115, v146, v166);
								v168 = v164;
								(v171, v172, v173) = (v168, v154, v165);
								break 'b25;
							} else {
								(v171, v172, v173) = (v45, v84, v85);
								break 'b25;
							}
						}
						v175 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v171 as u32)))[first(&v62) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v62, v92, v175);
						if v63 {
							v178 = v83.wrapping_add(1u32);
							if v63 {
								if ((v178 < v48)) {
									(v83, v84, v85) = (v178, v172, v173);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v62);
		return ;
	} else {
		return ;
	}
}

/// `phase_place`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78e4a176f4dbdb06(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>, a5: u32, a6: u64) {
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
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 2]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((fp as u64).wrapping_add(11776), 8);
			if24a9ae422b448ba(cx, fp.wrapping_add(14336), v3, v75, a4, a5, a6);
			v78 = fla((fp as u64).wrapping_add(17408), 8);
			cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(11776), &v3, 8);
			v81 = fla((fp as u64).wrapping_add(12032), 8);
			v82 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((fp as u64).wrapping_add(12288), 8);
			if24a9ae422b448ba(cx, fp.wrapping_add(14336), v3, v85, a4, a5, a6);
			cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(12288), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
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
									v192 = i79639fb68ad3d81e(cx, fp.wrapping_add(14336), v185, a0, v112, splat(v180 as u32));
									v193 = add_r(v191, splat(40u32 as u32));
									v195 = i348238718966d247(cx, fp.wrapping_add(16384), v185, a2, v193, v96, v180, v192);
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
		v150 = fla((fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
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

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i78e51d07fa00a125(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v21: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v55: u32;
	let mut v59: u64;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v69: bool;
	let mut v87: u32;
	let mut v90: u64;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v167: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v172: u32;
	let mut v176: u32;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v246: R<2>;
	let mut v249: u64;
	let mut v256: u64;
	let mut v254: u64;
	let mut v258: R<4>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v23 = 0u64;
		v31 = 4u32.wrapping_mul(a3);
		v37 = (((a1.wrapping_add((((44u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add((((60u32.wrapping_add(v31).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v45 = mul_r(v44, splat(4u32 as u32));
		v46 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v6, a0, v43, v45, 4u32);
		v47 = lo::<2, 4>(v46);
		v49 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v6, a0, v43, add_r(v45, splat(4u32 as u32)), 4u32);
		v50 = lo::<2, 4>(v49);
		v55 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v55 != 0u32)) {
			v59 = ((v37 as u64)).wrapping_add(8u64);
			if ((v59 > ((v55 as u64)))) {
				(v64, v65, v66, v67, v68) = (v13, 0u64, v6, v47, v50);
				break 'b5;
			} else {
				v73 = v55.wrapping_sub(v37).wrapping_sub(8u32);
				v75 = clt_r(v50, splat(v73 as u32));
				v76 = bic_r(v6, v75);
				v77 = bsl_r(v76, splat(v73 as u32), v50);
				v79 = clt_r(v47, v77);
				v80 = bic_r(v6, v79);
				v81 = bsl_r(v80, v77, v47);
				(v64, v65, v66, v67, v68) = (v6, v23, v13, v81, v77);
				break 'b5;
			}
		} else {
			(v64, v65, v66, v67, v68) = (v6, v23, v13, v47, v50);
			break 'b5;
		}
	}
	'b10: {
		v69 = any(&v64);
		if v69 {
			'b11: {
				v87 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v90 = (((v87 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v92 = mul64(cat_w(v44, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v94 = lt64(v92, splat64(v90 as u64));
				v95 = and_r(v64, v94);
				v96 = bic_r(v64, v94);
				v97 = any(&v95);
				if v97 {
					v102 = sub64(splat64(v90 as u64), v92);
					v104 = lt64(splat64(4u64 as u64), v102);
					v105 = bic_r(v95, v104);
					v107 = lo::<2, 4>(bsl_w(v105, v102, splat64(4u64 as u64)));
					v110 = v107;
					break 'b11;
				} else {
					v110 = splat(v21 as u32);
					break 'b11;
				}
			}
			v111 = bsl_r(v96, splat(0u32 as u32), v110);
			v113 = ceq_r(v111, splat(0u32 as u32));
			v114 = and_r(v64, v113);
			v115 = bsl_w(v114, splat64(0u64 as u64), splat64(v65 as u64));
			v116 = orr_r(v66, v114);
			v117 = bic_r(v64, v116);
			v118 = any(&v117);
			if v118 {
				'b16: {
					v120 = cat_w(v67, R([vdupq_n_u32(0); 2]));
					v121 = cat_w(v68, R([vdupq_n_u32(0); 2]));
					v123 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
					v125 = ceq_r(v123, splat(0u32 as u32));
					v126 = bic_r(v117, v125);
					v127 = any(&v126);
					if v127 {
						v133 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v123, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v135 = lt64(v133, v121);
						v136 = bic_r(v126, v135);
						v139 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v126, a0, v37, (lo::<2, 4>(bsl_w(v136, v121, v133))), 2u32);
						v141 = bsl_r(v126, (lo::<2, 4>(v139)), splat(0u32 as u32));
						v144 = v141;
						break 'b16;
					} else {
						v144 = splat(0u32 as u32);
						break 'b16;
					}
				}
				v147 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v123, R([vdupq_n_u32(0); 2]))));
				v149 = lt64(v147, v121);
				v150 = bic_r(v117, v149);
				v153 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v150, v121, v147))), 2u32);
				v154 = lo::<2, 4>(v153);
				v157 = add64(v120, mul64(splat64(2u64 as u64), cat_w(v111, R([vdupq_n_u32(0); 2]))));
				v160 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
				(v162, v163, v164) = (v117, v144, v144);
				'l17: loop {
					'b22: {
						v165 = any(&v162);
						if v165 {
							v203 = clt_r(v163, v154);
							v204 = and_r(v162, v203);
							v205 = any(&v204);
							if v205 {
								v209 = add64(v157, cat_w(v163, R([vdupq_n_u32(0); 2])));
								v211 = lt64(v209, v121);
								v212 = bic_r(v204, v211);
								v215 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v204, a0, v37, (lo::<2, 4>(bsl_w(v212, v121, v209))), 8u32);
								v216 = orr_r(v215, splat64(9259542123273814144u64 as u64));
								v219 = sub64(v216, and_r(v160, splat64(((!9259542123273814144u64)) as u64)));
								v221 = and_r(mvn_r(v215), v160);
								v223 = mvn_r(eor_r(v215, v160));
								v227 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v221, and_r(v223, mvn_r(v219))));
								v228 = sub_r(v154, v163);
								v230 = cge_r(v228, splat(8u32 as u32));
								v231 = bic_r(v204, v230);
								v237 = bsl_w(v231, and_r(v227, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v228), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v227);
								v238 = { let w0 = l64(v237); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
								v241 = bsl_r(v204, add_r(v164, (lo::<2, 4>(v238))), v164);
								v242 = bic_r(v204, v116);
								v243 = any(&v242);
								if v243 {
									v246 = add_r(v163, splat(8u32 as u32));
									(v162, v163, v164) = (v242, v246, v241);
									continue 'l17;
								} else {
									v167 = v241;
									break 'b22;
								}
							} else {
								v167 = v164;
								break 'b22;
							}
						} else {
							v167 = v164;
							break 'b22;
						}
					}
					'b27: {
						v172 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v176 = (v172.wrapping_shr(((v31.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v180 = add64(v120, mul64(splat64(2u64 as u64), cat_w(sub_r(v111, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))));
						v182 = lt64(v180, v121);
						v183 = bic_r(v117, v182);
						v186 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v183, v121, v180))), 2u32);
						v189 = add64(v157, cat_w((lo::<2, 4>(v186)), R([vdupq_n_u32(0); 2])));
						v190 = cat_w(v167, R([vdupq_n_u32(0); 2]));
						v193 = add64(v189, mul64(v190, splat64(((v176 as u64)) as u64)));
						v195 = lt64(v193, v121);
						v196 = bic_r(v117, v195);
						v199 = ia034b7bbbed71350(cx, fp.wrapping_add(10240), v117, a0, v37, (lo::<2, 4>(bsl_w(v196, v121, v193))), 8u32);
						if ((v176 >= 8u32)) {
							v249 = (!0u64);
							v256 = v249;
							break 'b27;
						} else {
							v254 = 1u64.wrapping_shl(((v176.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v256 = v254;
							break 'b27;
						}
					}
					v258 = bsl_w(v117, and_r(v199, splat64(v256 as u64)), v115);
					v100 = v258;
					break 'b10;
				}
			} else {
				v100 = v115;
				break 'b10;
			}
		} else {
			v100 = splat64(v65 as u64);
			break 'b10;
		}
	}
	return v100;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79016e19e282fd0d(cx: Cx) {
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
	i640699de38c89a69(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ix_rank`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i791b7cbd03517bf5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i4d6e230f53bb486b(cx, fp.wrapping_add(11264), v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `phase_segments`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i792e41e06c20146f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v103: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v136: R<2>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32_o(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32_o(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32_o(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v29);
			v45 = i209104ab4b708f09(cx, fp.wrapping_add(10752), v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32_o(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v94);
									v115 = i209104ab4b708f09(cx, fp.wrapping_add(10752), v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 2]))), v100);
						v129 = i420f74c275e8f2f8(cx, fp.wrapping_add(10752), v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v136 = add_r(v72, splat(1u32 as u32));
							(v71, v72, v73) = (v132, v136, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r])); r += 1; } R(_o) };
				v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r])); r += 1; } R(_o) };
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v139 = lda_u64(a1, v81);
					{ let mut b = bits(&v81); if b != 0 { let a = l64(add64(v139, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(1u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v144 = lda_u64(a1, v66);
			v146 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v150 = add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2])));
			v151 = v77;
			v152 = bic_r(v66, v151);
			v153 = v78;
			v154 = bic_r(v152, v153);
			sta_u32_o(v150, v66, bsl_r(v152, bsl_r(v154, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `src_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i79639fb68ad3d81e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: i64;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v59: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = i155d2e55ed3cadb3(cx, fp.wrapping_add(13824), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7936), 80);
				v26 = fla((fp as u64).wrapping_add(7424), 4);
				v59 = (fp as u64).wrapping_add(7424);
				v27 = fla((fp as u64).wrapping_add(7680), 1);
				v28 = fla((fp as u64).wrapping_add(10496), 80);
				iec7dd1695a2a0ecb(cx, fp.wrapping_add(13824), v22, a0, a1, v59, v27);
				v30 = fla((fp as u64).wrapping_add(30208), 80);
				cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(30208), &v22, 80);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(10496), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(200u64 as u64)), v35);
					v44 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v45 = i799d2afe8bc60e80(cx, fp.wrapping_add(13824), v35, a0, v43, v44, a2);
					v48 = v45;
					break 'b9;
				} else {
					v48 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v49 = any(&v36);
				if v49 {
					v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7424)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v52 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(13824), v36, v25, v51, a2);
					v53 = bsl_w(v36, v52, v48);
					v56 = v53;
					break 'b12;
				} else {
					v56 = v48;
					break 'b12;
				}
			}
			v57 = bsl_w(v22, v56, v21);
			v40 = v57;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

