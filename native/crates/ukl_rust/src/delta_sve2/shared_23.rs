//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_keep`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4f40f2d744add40b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: u64, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v19: u32;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v46: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v65: R<2>;
	let mut v82: bool;
	let mut v72: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v84: i64;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v147: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v165: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v234: R<2>;
	let mut v170: bool;
	let mut v238: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v212: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v283: u64;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v284: u64;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v240: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v272: R<2>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v209: u32;
	let mut v280: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v19 = 0u32;
	v38 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v39 = i70ba710c19b13bf8(cx, fp.wrapping_add(11776), v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v41, v42, v43) = (v3, v39, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v44 = any(&v41);
			if v44 {
				v53 = cne_r(v42, splat(4294967295u32 as u32));
				v54 = and_r(v41, v53);
				v55 = any(&v54);
				if v55 {
					'b10: {
						v59 = clt_r(v43, splat(64u32 as u32));
						v60 = and_r(v54, v59);
						v61 = any(&v60);
						if v61 {
							v65 = add_r(a5, mul_r(splat(4u32 as u32), v43));
							{ let i = words2(v65); stj_u32(v60, v42, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b10;
						} else {
							break 'b10;
						}
					}
					v72 = bsl_r(v54, add_r(v43, splat(1u32 as u32)), v43);
					if v55 {
						v74 = i874e253c314a16cf(cx, fp.wrapping_add(19456), v54, a0, splat(v38 as u32), v42, splat(2u32 as u32));
						v75 = i874e253c314a16cf(cx, fp.wrapping_add(19456), v54, a0, splat(v38 as u32), v42, splat(3u32 as u32));
						v76 = i1cbabbadab1b9b6c(cx, fp.wrapping_add(11776), v54, a0, a2, a3, false, v74, v75);
						(v41, v42, v43) = (v54, v76, v72);
						continue 'l1;
					} else {
						v46 = v72;
						break 'b6;
					}
				} else {
					v46 = v43;
					break 'b6;
				}
			} else {
				v46 = v43;
				break 'b6;
			}
		}
		v48 = clt_r(v46, splat(64u32 as u32));
		v49 = bic_r(v3, v48);
		v50 = bsl_r(v49, splat(64u32 as u32), v46);
		(v79, v80, v81) = (v3, 0u32, splat(0u32 as u32));
		'l9: loop {
			'b17: {
				v82 = any(&v79);
				if v82 {
					v92 = clt_r(splat(v80 as u32), v50);
					v93 = and_r(v79, v92);
					v94 = any(&v93);
					if v94 {
						'b22: {
							v97 = 4u32.wrapping_mul(v80);
							v98 = add_r(a5, splat(v97 as u32));
							v101 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v93, v98), 1);
							v102 = i874e253c314a16cf(cx, fp.wrapping_add(19456), v93, a0, splat(v38 as u32), v101, splat(2u32 as u32));
							v103 = i874e253c314a16cf(cx, fp.wrapping_add(19456), v93, a0, splat(v38 as u32), v101, splat(3u32 as u32));
							v104 = i2fa3ddc1036a1650(cx, fp.wrapping_add(11776), v93, a0, a2, a3, v102, v103);
							v105 = fla((fp as u64).wrapping_add(9728), 4);
							v106 = i19bff0384550b6c3(cx, fp.wrapping_add(11776), v93, a0, v38, v101, 5u32);
							{ let v: R<4> = v106; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v93, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v108 = add_r(a5, splat(1688u32 as u32));
							v109 = 8u32.wrapping_mul(v80);
							v110 = add_r(v108, splat(v109 as u32));
							v112 = add64(splat64(a4 as u64), cat_w(v110, R([vdupq_n_u32(0); 2])));
							v113 = i19bff0384550b6c3(cx, fp.wrapping_add(11776), v93, a0, v38, v101, 4u32);
							{ let i = words2(v110); stj_u64(v93, v113, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v116 = add_r(add_r(a5, splat(2200u32 as u32)), splat(v109 as u32));
							v118 = add64(splat64(a4 as u64), cat_w(v116, R([vdupq_n_u32(0); 2])));
							v119 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							{ let i = words2(v116); stj_u64(v93, v119, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v122 = add_r(add_r(a5, splat(2712u32 as u32)), splat(v80 as u32));
							v124 = add64(splat64(a4 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
							v125 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v126 = i3c9053c5bfdfed73(cx, fp.wrapping_add(11776), v93, a0, v125);
							v127 = v126;
							v128 = bic_r(v93, v127);
							{ let i = words2(v122); stj_u8(v93, and_r(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)), splat(0xff)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v134 = cgt_r(add_r(v81, v104), splat(128u32 as u32));
							v135 = and_r(v93, v134);
							v136 = any(&v135);
							if v136 {
								v140 = add_r(add_r(a5, splat(256u32 as u32)), splat(v80 as u32));
								v142 = add64(splat64(a4 as u64), cat_w(v140, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v140); stj_u8(v135, splat(((255u32 as u8)) as u32), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v147 = v135;
								break 'b22;
							} else {
								v147 = v11;
								break 'b22;
							}
						}
						'b29: {
							v148 = bic_r(v93, v147);
							v149 = any(&v148);
							if v149 {
								v152 = add_r(add_r(a5, splat(256u32 as u32)), splat(v80 as u32));
								v154 = add64(splat64(a4 as u64), cat_w(v152, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v152); stj_u8(v148, and_r(v104, splat(0xff)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v158 = add_r(add_r(a5, splat(320u32 as u32)), splat(v80 as u32));
								v160 = add64(splat64(a4 as u64), cat_w(v158, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v158); stj_u8(v148, and_r(v81, splat(0xff)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v167, v168, v169) = (v148, 0u32, v81);
								'l28: loop {
									v170 = any(&v167);
									if v170 {
										v173 = clt_r(splat(v168 as u32), v104);
										v174 = and_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											'b47: {
												v178 = i89a1aa793b6577a9(cx, fp.wrapping_add(11776), v174, a0, a1, a2, a3, v101, v168);
												v179 = fla((fp as u64).wrapping_add(10496), 4);
												v283 = (fp as u64).wrapping_add(10496);
												{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v174, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v174, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
												v182 = ceq_r(v178, splat(4294967295u32 as u32));
												v183 = bic_r(v174, v182);
												v184 = any(&v183);
												if v184 {
													v188 = i7ca3b65f258a106a(cx, fp.wrapping_add(11776), v183, splat64(a0 as u64), a2, cat_w(v178, R([vdupq_n_u32(0); 2])), v283);
													v189 = bsl_r(v183, v188, splat(254u32 as u32));
													v192 = v189;
													break 'b47;
												} else {
													v192 = splat(254u32 as u32);
													break 'b47;
												}
											}
											v194 = add_r(add_r(a5, splat(384u32 as u32)), v169);
											v196 = add64(splat64(a4 as u64), cat_w(v194, R([vdupq_n_u32(0); 2])));
											{ let i = words2(v194); stj_u8(v174, and_r(v192, splat(0xff)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v199 = add_r(a5, splat(512u32 as u32));
											v201 = add_r(v199, mul_r(splat(8u32 as u32), v169));
											v203 = add64(splat64(a4 as u64), cat_w(v201, R([vdupq_n_u32(0); 2])));
											v204 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											{ let i = words2(v201); stj_u64(v174, v204, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v207 = bsl_r(v174, add_r(v169, splat(1u32 as u32)), v169);
											if v175 {
												v209 = v168.wrapping_add(1u32);
												(v167, v168, v169) = (v174, v209, v207);
												continue 'l28;
											} else {
												v165 = v207;
												break 'b29;
											}
										} else {
											v165 = v169;
											break 'b29;
										}
									} else {
										v165 = v169;
										break 'b29;
									}
								}
							} else {
								v165 = v81;
								break 'b29;
							}
						}
						if v94 {
							v212 = v80.wrapping_add(1u32);
							(v79, v80, v81) = (v93, v212, v165);
							continue 'l9;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				v84 = ((-1i64 as i32) as i64);
				v85 = i2d2d4f6d1be02e70(cx, fp.wrapping_add(11776), v3, a0, a2, a3, v84, v84);
				v87 = cgt_r(v85, splat(16u32 as u32));
				v88 = and_r(v3, v87);
				v89 = any(&v88);
				if v89 {
					v215 = add_r(a5, splat(1536u32 as u32));
					v217 = add64(splat64(a4 as u64), cat_w(v215, R([vdupq_n_u32(0); 2])));
					stg_u8_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v215, 1, v88, splat(((255u32 as u8)) as u32));
					(v222, v223) = (v88, v46);
					break 'b23;
				} else {
					(v222, v223) = (v11, splat(v19 as u32));
					break 'b23;
				}
			}
			'b31: {
				v224 = bic_r(v3, v222);
				v225 = any(&v224);
				if v225 {
					v227 = add_r(a5, splat(1536u32 as u32));
					v229 = add64(splat64(a4 as u64), cat_w(v227, R([vdupq_n_u32(0); 2])));
					stg_u8_o((0u64.wrapping_add((a4 as u64))) as *mut u8, v227, 1, v224, and_r(v85, splat(0xff)));
					(v236, v237) = (v224, 0u32);
					'l30: loop {
						'b42: {
							v238 = any(&v236);
							if v238 {
								v243 = clt_r(splat(v237 as u32), v85);
								v244 = and_r(v236, v243);
								v245 = any(&v244);
								if v245 {
									'b48: {
										v249 = i0701759224a545af(cx, fp.wrapping_add(11776), v244, a0, a2, a3, v84, v84, ((v237 as i64)));
										v250 = fla((fp as u64).wrapping_add(9728), 4);
										v284 = (fp as u64).wrapping_add(9728);
										{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v244, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v244, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v253 = ceq_r(v249, splat(4294967295u32 as u32));
										v254 = bic_r(v244, v253);
										v255 = any(&v254);
										if v255 {
											v259 = i7ca3b65f258a106a(cx, fp.wrapping_add(11776), v254, splat64(a0 as u64), a2, cat_w(v249, R([vdupq_n_u32(0); 2])), v284);
											v260 = bsl_r(v254, v259, splat(254u32 as u32));
											v263 = v260;
											break 'b48;
										} else {
											v263 = splat(254u32 as u32);
											break 'b48;
										}
									}
									v265 = add_r(add_r(a5, splat(1544u32 as u32)), splat(v237 as u32));
									v267 = add64(splat64(a4 as u64), cat_w(v265, R([vdupq_n_u32(0); 2])));
									{ let i = words2(v265); stj_u8(v244, and_r(v263, splat(0xff)), |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v270 = add_r(a5, splat(1560u32 as u32));
									v271 = 8u32.wrapping_mul(v237);
									v272 = add_r(v270, splat(v271 as u32));
									v274 = add64(splat64(a4 as u64), cat_w(v272, R([vdupq_n_u32(0); 2])));
									v275 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									{ let i = words2(v272); stj_u64(v244, v275, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v277 = bic_r(v244, v222);
									v278 = any(&v277);
									if v278 {
										v280 = v237.wrapping_add(1u32);
										(v236, v237) = (v277, v280);
										continue 'l30;
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						}
						v240 = bsl_r(v224, v46, v223);
						v234 = v240;
						break 'b31;
					}
				} else {
					v234 = v223;
					break 'b31;
				}
			}
			return v234;
		}
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4f513d0975e60f20(cx: Cx) {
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
	i1dff4e5e7b8c22fb(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_built`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4f78e65e5165363a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v32: R<4>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v42: R<4>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v92: R<2>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i1c37fd5d36fce6bf(cx, fp.wrapping_add(12800), v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((fp as u64).wrapping_add(7168), 80);
								v51 = (l64(a0)[first(&v46) & 7] as u64);
								v53 = eq64(a0, splat64(v51 as u64));
								v54 = bic_r(v46, v53);
								v55 = any(&v54);
								if v55 {
									v58 = (fp as u64).wrapping_add(7168);
									v59 = (fp as u64).wrapping_add(21504);
									ibf84db66cec597e9(cx, fp.wrapping_add(12800), v46, a0, v35, v58.wrapping_sub(v59));
									break 'b15;
								} else {
									v63 = (fp as u64).wrapping_add(7168);
									v64 = (fp as u64).wrapping_add(21504);
									i65c45821d81e97ad(cx, fp.wrapping_add(12800), v46, v51, v35, v63.wrapping_sub(v64));
									break 'b15;
								}
							}
							'b18: {
								v69 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((fp as u64).wrapping_add(7168).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = ic4acd5676e2c5332(cx, fp.wrapping_add(12800), v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 2]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4f8d01f8f6daa6a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let mut b = bits(&v14); let mut o = [0; 8]; if b != 0 { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4fdd69b68eee31f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v23: u32;
	let mut v29: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v42: u32;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v76: bool;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v83: bool;
	let mut v78: R<2>;
	let mut v112: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v18)) {
			(v22, v23) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v24 = i3bbef617f0432588(cx, fp.wrapping_add(7680), v4, a1, a2, v23);
				v26 = if3a19ac111e31064(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v22, v24);
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v30 = icb712607ec6cc54d(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = and_r((lo::<2, 4>(v30)), splat(v36 as u32));
	(v50, v51, v52, v53) = (v4, v38, splat(v16 as u32), v10);
	'l7: loop {
		'b15: {
			v57 = { let mut b = bits(&v50); let mut o = [0; 8]; if b != 0 { let _ix = words2(v51); let _ab: u64 = 0u64.wrapping_add((v34 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v50, v59);
			v61 = bsl_r(v60, splat((0i64 as i32) as u32), v52);
			v62 = orr_r(v53, v60);
			v63 = bic_r(v50, v62);
			v64 = any(&v63);
			if v64 {
				(v73, v74, v75) = (v63, 0u32, splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v76 = any(&v73);
						if v76 {
							'b25: {
								v83 = (v74 < v18);
								if v83 {
									v86 = bsl_r(v73, v75, splat(if v83 { u32::MAX } else { 0 }));
									v89 = v86;
									break 'b25;
								} else {
									v89 = splat(if v83 { u32::MAX } else { 0 });
									break 'b25;
								}
							}
							v90 = v89;
							v91 = and_r(v73, v90);
							v92 = any(&v91);
							if v92 {
								v95 = i51bde785418e9ecf(cx, fp.wrapping_add(7680), v91, v19, sub_r(v57, splat(1u32 as u32)), splat(v74 as u32));
								v96 = i3bbef617f0432588(cx, fp.wrapping_add(7680), v91, a1, a2, v74);
								v98 = bsl_r(v91, eq64(v95, v96), v75);
								v99 = bic_r(v91, v62);
								v100 = any(&v99);
								if v100 {
									v103 = v74.wrapping_add(1u32);
									(v73, v74, v75) = (v99, v103, v98);
									continue 'l14;
								} else {
									v78 = v98;
									break 'b22;
								}
							} else {
								v78 = v75;
								break 'b22;
							}
						} else {
							v78 = v75;
							break 'b22;
						}
					}
					v79 = v78;
					v80 = and_r(v63, v79);
					v81 = any(&v80);
					if v81 {
						v106 = ife7cbc0e779cd77a(cx, fp.wrapping_add(7680), v80, v19, v51);
						v107 = bsl_r(v80, v106, v61);
						v108 = orr_r(v62, v80);
						(v68, v69) = (v108, v107);
						break 'b15;
					} else {
						(v68, v69) = (v62, v61);
						break 'b15;
					}
				}
			} else {
				(v68, v69) = (v62, v61);
				break 'b15;
			}
		}
		v70 = bic_r(v50, v68);
		v71 = any(&v70);
		if v71 {
			v112 = and_r(add_r(v51, splat(1u32 as u32)), splat(v36 as u32));
			if v71 {
				(v50, v51, v52, v53) = (v70, v112, v69, v68);
				continue 'l7;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4fdd7bf731b8e31e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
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

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5045d33b295cd0f7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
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
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<4>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<4>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<4>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	i9c8e94a77e689ade(cx, fp.wrapping_add(65536), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(65536), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(65536), v6, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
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
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v6, v104);
			v106 = bic_r(v6, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(85504);
					i9ed72104f9283721(cx, fp.wrapping_add(65536), v106, v56, v71, v74, false, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 7] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					i38313b6d2cd22a0f(cx, fp.wrapping_add(65536), v106, v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 7] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v130);
					v133 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = if4d177b29973b08b(cx, fp.wrapping_add(65536), v106, v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					ib9499d5681ff19f1(cx, fp.wrapping_add(65536), v106, v134, v109, v139, v140.wrapping_sub(v141));
					v144 = fla((fp as u64).wrapping_add(38144), 104);
					v145 = (l64(v144)[first(&v106) & 7] as u64);
					core::ptr::copy((v145 as u64) as *const u8, (v140 as u64) as *mut u8, 104);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v148 = (((v135 as u64)) as *const u64).read_unaligned();
					v150 = (((v148.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v152 = clt_r(v97, splat(v150 as u32));
					v153 = and_r(v106, v152);
					v154 = any(&v153);
					if v154 {
						ia655748a36a583d0(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						i053aaa0a443ac5c5(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					i617a369256cc3906(cx, fp.wrapping_add(65536), v106, v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 7] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					i617a369256cc3906(cx, fp.wrapping_add(65536), v106, v109, v169.wrapping_sub(v162));
					v172 = fla((fp as u64).wrapping_add(45568), 20);
					v173 = (l64(v172)[first(&v106) & 7] as u64);
					core::ptr::copy((v173 as u64) as *const u8, (v169 as u64) as *mut u8, 20);
					v176 = (((v169.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v177 = v168.wrapping_add(v176);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v179 = (((v135 as u64)) as *const u64).read_unaligned();
					v181 = (((v179.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v184 = clt_r(v97, splat(v177.wrapping_mul(v181) as u32));
					v185 = and_r(v106, v184);
					v186 = any(&v185);
					if v186 {
						v188 = (fp as u64).wrapping_add(46336);
						v189 = (fp as u64).wrapping_add(90624);
						ie56186a2b7da61d0(cx, fp.wrapping_add(65536), v185, v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 7] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						ie7d9c2c92720b412(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = i0f34bd395a4e6d7f(cx, fp.wrapping_add(65536), v106, v117);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v200 = (((v135 as u64)) as *const u64).read_unaligned();
					v202 = (((v200.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v205 = v202.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v107 {
						if ((1u32 < v205)) {
							v207 = 1u32;
							'l21: loop {
								v208 = v207.wrapping_mul(2u32);
								if v107 {
									if ((v208 < v205)) {
										v207 = v208;
										continue 'l21;
									} else {
										v210 = v208;
										break 'b20;
									}
								} else {
									v210 = v208;
									break 'b20;
								}
							}
						} else {
							v210 = 1u32;
							break 'b20;
						}
					} else {
						v210 = 1u32;
						break 'b20;
					}
				}
				v213 = clt_r(v97, splat(v198.wrapping_mul(v210) as u32));
				v214 = and_r(v106, v213);
				v215 = any(&v214);
				if v215 {
					v227 = (fp as u64).wrapping_add(55552);
					v228 = (fp as u64).wrapping_add(90624);
					ie56186a2b7da61d0(cx, fp.wrapping_add(65536), v214, v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 7] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					ie97e15e467d62ac5(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5051c270e22b62a4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v289: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i4c5e9a09f27d836d(cx, fp.wrapping_add(37376), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i1b99edaf618600c4(cx, fp.wrapping_add(37376), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 368);
					v141 = fla((fp as u64).wrapping_add(23552), 368);
					v142 = (fp as u64).wrapping_add(23552);
					v143 = (fp as u64).wrapping_add(55296);
					i37e4de58496ae7b5(cx, fp.wrapping_add(37376), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v32, 368);
					v147 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12056), 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v159 = i00c399487507e71c(cx, fp.wrapping_add(37376), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i1b99edaf618600c4(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i29472c46f86dadda(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i1b99edaf618600c4(cx, fp.wrapping_add(37376), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i1b99edaf618600c4(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i1b99edaf618600c4(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = i00c399487507e71c(cx, fp.wrapping_add(37376), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i506bb84fae36e798(cx: Cx) {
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
	i6d6ae6e89c932b7d(cx, fp.wrapping_add(8192), v1, splat64(v5 as u64), v64, v65);
	return;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5084e22cba87e612(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `member_kills`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5090cfe129b971bd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: bool;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i4fdd69b68eee31f9(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = ifd794dd21495e68f(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 2]));
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50c12c456c793a34(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<4>;
	let mut v52: u64;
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
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 7] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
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
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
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
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = i9cc0a3dd6ea48dbb(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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

/// `clif_rel_group`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50e831de74e2dee2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50ed30be989cbc2a(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<4>, a27: u32, a28: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v59: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: u64;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u64;
	let mut v226: u64;
	let mut v227: u32;
	let mut v228: u64;
	let mut v229: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v376: bool;
	let mut v308: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v395: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v401: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v410: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v543: R<2>;
	let mut v333: u32;
	let mut v356: u32;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v441: bool;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v455: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: bool;
	let mut v458: u64;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v456: bool;
	let mut v521: R<2>;
	let mut v522: u64;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v540: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v541: R<2>;
	let mut v482: u64;
	let mut v484: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v493: R<2>;
	let mut v494: R<4>;
	let mut v496: R<2>;
	let mut v498: R<4>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v59 = false;
	v71 = (fp as u64).wrapping_add(7936);
	v72 = (fp as u64).wrapping_add(50688);
	i9c8e94a77e689ade(cx, fp.wrapping_add(33792), v17, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(7936), 176);
	v76 = (l64(v75)[first(&v17) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = ifdfb7ef6cf0b2619(cx, fp.wrapping_add(33792), v17, a3, a27);
	v80 = ceq_r(v78, splat(4294967295u32 as u32));
	v81 = and_r(v17, v80);
	v82 = bic_r(v17, v81);
	v83 = any(&v82);
	if v83 {
		v85 = (words2(v78)[first(&v82) & 7] as u32);
		v86 = ic93f8619d93b61f5(cx, fp.wrapping_add(33792), v82, a3, v85);
		v88 = lda_u32(add64(a3, splat64(12u64 as u64)), v82);
		v89 = mul_r(v78, v88);
		v92 = add64(splat64(a1 as u64), mul64(cat_w(v89, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v94 = lda_u32(add64(a3, splat64(16u64 as u64)), v82);
		v95 = mul_r(v78, v94);
		v97 = add64(splat64(a2 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
		v101 = mul_r(v78, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
		v104 = add64(splat64(a4 as u64), v103);
		v105 = add64(splat64(a5 as u64), v103);
		v107 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v101.0[r], v82.0[r]); r += 1; } R(_o) };
		v108 = cne_r(v107, splat(0u32 as u32));
		v109 = v108;
		v110 = bic_r(v82, v109);
		v112 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v101.0[r], v110.0[r]); r += 1; } R(_o) };
		v115 = orr_r(v108, cne_r(v112, splat(0u32 as u32)));
		v116 = and_r(v82, v115);
		v117 = orr_r(v81, v116);
		v118 = bic_r(v82, v117);
		v119 = any(&v118);
		if v119 {
			v124 = add_r(mul_r(sub_r(splat(a27 as u32), v86), splat(8u32 as u32)), a28);
			v125 = lda_u32(a3, v118);
			v130 = lda_u32_o(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v125), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v118);
			v132 = cge_r(v124, v130);
			v133 = and_r(v118, v132);
			v134 = orr_r(v117, v133);
			v135 = bic_r(v118, v134);
			v136 = any(&v135);
			if v136 {
				v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v141 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v140);
				v143 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v144 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v143);
				v146 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(12u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v147 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v146);
				v149 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(52u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v150 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v149);
				v152 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v153 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v152);
				v155 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64)) as *const u32, v89.0[r], v135.0[r]); r += 1; } R(_o) };
				v156 = ie57194e366189d18(cx, fp.wrapping_add(33792), v135, v71, v155);
				v157 = add64(v153, splat64(324u64 as u64));
				v158 = lda_u32(v157, v135);
				v165 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v135);
				v168 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v165.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v169 = and_r(v135, v168);
				v170 = orr_r(v134, v169);
				v171 = bic_r(v135, v170);
				v172 = any(&v171);
				if v172 {
					'b11: {
						v175 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v171, v95), 1);
						v177 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v171, v95), 1);
						v178 = (words2(v175)[first(&v171) & 7] as u32);
						v179 = ic705dfdcf67fdde9(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
						v180 = lda_u32(v157, v171);
						v187 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v180, v124), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
						v188 = i15af50fa3127a620(cx, fp.wrapping_add(33792), v171, v141, v187, v175);
						v189 = add64(v156, splat64(320u64 as u64));
						v190 = lda_u32(v189, v171);
						v191 = sub_r(v190, splat(1u32 as u32));
						v193 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(56u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v194 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v193);
						v196 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(60u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v197 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v196);
						v199 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(64u64)) as *const u32, v89.0[r], v171.0[r]); r += 1; } R(_o) };
						v200 = ie57194e366189d18(cx, fp.wrapping_add(33792), v171, v71, v199);
						v201 = fla((fp as u64).wrapping_add(22784), 56);
						v202 = (l64(v194)[first(&v171) & 7] as u64);
						v204 = eq64(v194, splat64(v202 as u64));
						v205 = bic_r(v171, v204);
						v206 = (l64(v197)[first(&v171) & 7] as u64);
						v208 = eq64(v197, splat64(v206 as u64));
						v209 = bic_r(v171, v208);
						v210 = orr_r(v205, v209);
						v211 = (l64(v200)[first(&v171) & 7] as u64);
						v213 = eq64(v200, splat64(v211 as u64));
						v214 = bic_r(v171, v213);
						v215 = orr_r(v210, v214);
						v216 = any(&v215);
						if v216 {
							v219 = (l64(v92)[first(&v171) & 7] as u64);
							v220 = (words2(v177)[first(&v171) & 7] as u32);
							v221 = (fp as u64).wrapping_add(22784);
							v222 = (fp as u64).wrapping_add(37376);
							i41bf0eb8fe6d0836(cx, fp.wrapping_add(33792), v171, v219, v194, v197, 5u32, v220, 2u32, v200, v221.wrapping_sub(v222));
							break 'b11;
						} else {
							v226 = (l64(v92)[first(&v171) & 7] as u64);
							v227 = (words2(v177)[first(&v171) & 7] as u32);
							v228 = (fp as u64).wrapping_add(22784);
							v229 = (fp as u64).wrapping_add(37376);
							i1c573199502ecbeb(cx, fp.wrapping_add(33792), v171, v226, v202, v206, 5u32, v227, 2u32, v211, v228.wrapping_sub(v229));
							break 'b11;
						}
					}
					v234 = ld_u32(((fp as u64).wrapping_add(22784).wrapping_add(40u64)) as *const u8, iota(0), 56);
					v235 = lda_u32(v157, v171);
					v242 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v235, v124), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v171);
					v243 = v242;
					v244 = i5a47d9cbee868f34(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178);
					v245 = cne_r(v244, splat(4294967295u32 as u32));
					v246 = (words2(v177)[first(&v171) & 7] as u32);
					v247 = i67da7a9336211add(cx, fp.wrapping_add(33792), v171, v141, v150, v153, v124, v178, v246);
					v248 = i21478bae95f3cf9e(cx, fp.wrapping_add(33792), v171, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247);
					v249 = and_r(v248, v191);
					(v251, v252, v253, v254, v255) = (v171, 0u32, v249, splat(if false { u32::MAX } else { 0 }), v48);
					'l12: loop {
						'b17: {
							v256 = any(&v251);
							if v256 {
								v262 = cle_r(splat(v252 as u32), v191);
								v263 = and_r(v251, v262);
								v264 = any(&v263);
								if v264 {
									'b22: {
										v267 = add64(v156, splat64(384u64 as u64));
										v270 = add64(v267, cat_w(mul_r(splat(16u32 as u32), v253), R([vdupq_n_u32(0); 2])));
										v271 = { let mut b = bits(&v263); let mut o = [0; 8]; if b != 0 { let a = l64(v270);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v273 = ceq_r(v271, splat(0u32 as u32));
										v274 = and_r(v263, v273);
										v275 = any(&v274);
										if v275 {
											v279 = { let mut b = bits(&v274); let mut o = [0; 8]; if b != 0 { let a = l64(v270); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v124, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v280 = bsl_r(v274, v279, v271);
											v283 = v280;
											break 'b22;
										} else {
											v283 = v271;
											break 'b22;
										}
									}
									'b29: {
										v285 = ceq_r(v283, splat(0u32 as u32));
										v286 = and_r(v263, v285);
										v287 = any(&v286);
										if v287 {
											v289 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v254);
											v290 = lda_u32(v189, v286);
											v292 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v290));
											v294 = lda_u32(add64(v156, splat64(324u64 as u64)), v286);
											v297 = add_r(v292, mul_r(mul_r(splat(8u32 as u32), v294), v253));
											(v306, v307) = (v286, 0u32);
											'l28: loop {
												'b41: {
													v308 = any(&v306);
													if v308 {
														v316 = lda_u32(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v306);
														v318 = clt_r(splat(v307 as u32), v316);
														v319 = and_r(v306, v318);
														v320 = any(&v319);
														if v320 {
															v326 = add64(v156, cat_w(add_r(v297, splat(8u32.wrapping_mul(v307) as u32)), R([vdupq_n_u32(0); 2])));
															v327 = id84ca321d674371b(cx, fp.wrapping_add(33792), v319, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v307);
															sta_u64(v326, v319, v327);
															v329 = bic_r(v319, v170);
															v330 = any(&v329);
															if v330 {
																v333 = v307.wrapping_add(1u32);
																(v306, v307) = (v329, v333);
																continue 'l28;
															} else {
																break 'b41;
															}
														} else {
															break 'b41;
														}
													} else {
														break 'b41;
													}
												}
												v310 = bic_r(v286, v170);
												v311 = orr_r(v255, v310);
												(v300, v301) = (v311, v289);
												break 'b29;
											}
										} else {
											(v300, v301) = (v255, v254);
											break 'b29;
										}
									}
									'b42: {
										v302 = bic_r(v263, v300);
										v303 = bic_r(v302, v170);
										v304 = any(&v303);
										if v304 {
											v336 = sub_r(v283, splat(1u32 as u32));
											v337 = (words2(v175)[first(&v303) & 7] as u32);
											v338 = (words2(v177)[first(&v303) & 7] as u32);
											v339 = ib37cc8f5db976cfa(cx, fp.wrapping_add(33792), v303, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v247, v336, v337, v338);
											v340 = v339;
											v341 = and_r(v303, v340);
											v342 = orr_r(v300, v341);
											v343 = bic_r(v303, v342);
											v344 = bic_r(v343, v170);
											v347 = bsl_r(v344, and_r(add_r(v253, splat(1u32 as u32)), v191), v253);
											(v350, v351) = (v342, v347);
											break 'b42;
										} else {
											(v350, v351) = (v300, v253);
											break 'b42;
										}
									}
									v352 = bic_r(v263, v350);
									v353 = bic_r(v352, v170);
									v354 = any(&v353);
									if v354 {
										v356 = v252.wrapping_add(1u32);
										(v251, v252, v253, v254, v255) = (v353, v356, v351, v301, v350);
										continue 'l12;
									} else {
										(v258, v259) = (v351, v301);
										break 'b17;
									}
								} else {
									(v258, v259) = (v253, v254);
									break 'b17;
								}
							} else {
								(v258, v259) = (v253, v254);
								break 'b17;
							}
						}
						if v172 {
							'b27: {
								v359 = v245;
								v360 = and_r(v171, v359);
								v361 = bic_r(v171, v359);
								v362 = any(&v360);
								if v362 {
									v365 = add64(v156, splat64(384u64 as u64));
									v370 = add64(v365, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(1u32 as u32))), R([vdupq_n_u32(0); 2])));
									{ let mut b = bits(&v360); if b != 0 { let a = l64(v370); let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
									v375 = v259;
									break 'b27;
								} else {
									v375 = splat(if v59 { u32::MAX } else { 0 });
									break 'b27;
								}
							}
							'b38: {
								v376 = any(&v361);
								if v376 {
									'b43: {
										v378 = and_r(v247, splat(2147483647u32 as u32));
										v380 = add_r(mul_r(v177, splat(8u32 as u32)), v378);
										v382 = lda_u32_o(add64(v150, splat64(324u64 as u64)), v361);
										v388 = lda_u32_o(add64(v150, cat_w(add_r(add_r(v382, mul_r(splat(128u32 as u32), v380)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v361);
										v389 = cne_r(v388, splat(0u32 as u32));
										v390 = v389;
										v391 = and_r(v361, v390);
										v392 = any(&v391);
										if v392 {
											v401 = add64(v156, splat64(384u64 as u64));
											v406 = add64(v401, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v258), splat(2u32 as u32))), R([vdupq_n_u32(0); 2])));
											v407 = iecfeb982f743b644(cx, fp.wrapping_add(33792), v391, splat64(v71 as u64), v141, v150, v201, v153, v124);
											{ let mut b = bits(&v391); if b != 0 { let a = l64(v406); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v407))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b43;
										} else {
											break 'b43;
										}
									}
									v414 = ceq_r(v259, R([vdupq_n_u32(0); 2]));
									v415 = and_r(v361, v414);
									v416 = bic_r(v361, v414);
									v417 = bsl_r(v415, splat(if false { u32::MAX } else { 0 }), v375);
									v418 = any(&v416);
									if v418 {
										'b56: {
											v422 = and_r(v389, cne_r(v234, splat(0u32 as u32)));
											v423 = and_r(v416, v422);
											v424 = bic_r(v416, v422);
											v425 = any(&v423);
											if v425 {
												v428 = fla((fp as u64).wrapping_add(28416), 128);
												v429 = ibb8bcc32c968f0a8(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v141, v144, v147, v150, v201, v153, v124, v188, v428);
												v430 = id89c992780e2b328(cx, fp.wrapping_add(33792), v423, splat64(v71 as u64), v150, v201, v378, v428, v429);
												v432 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v433 = and_r(v423, v432);
												v434 = bic_r(v423, v432);
												v435 = ceq_r(v430, splat(0u32 as u32));
												v436 = bsl_r(v433, v435, v417);
												v437 = any(&v434);
												if v437 {
													'b63: {
														v443 = v435;
														v444 = and_r(v434, v443);
														v445 = bic_r(v434, v443);
														v446 = any(&v444);
														if v446 {
															'b66: {
																v449 = ceq_r(v179, splat(4294967295u32 as u32));
																v450 = v449;
																v451 = bic_r(v444, v450);
																v452 = any(&v451);
																if v452 {
																	v458 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v71 as u64) as *const u8, (v458 as u64) as *mut u8, 176);
																	v466 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v451);
																	v467 = ifff9f6520f5c572d(cx, fp.wrapping_add(41472), v451, splat64(v458 as u64), v156, v258, v429, v466);
																	v469 = bsl_r(v451, ceq_r(v467, splat(4294967295u32 as u32)), v449);
																	v472 = v469;
																	break 'b66;
																} else {
																	v472 = v449;
																	break 'b66;
																}
															}
															v473 = bsl_r(v444, v472, v436);
															v455 = v473;
															break 'b63;
														} else {
															v455 = v436;
															break 'b63;
														}
													}
													v456 = any(&v445);
													if v456 {
														'b72: {
															v476 = ceq_r(and_r(v430, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v477 = v476;
															v478 = and_r(v445, v477);
															v479 = any(&v478);
															if v479 {
																v482 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v71 as u64) as *const u8, (v482 as u64) as *mut u8, 176);
																v484 = fla((fp as u64).wrapping_add(39424), 56);
																cpyb((fp as u64).wrapping_add(39424), (fp as u64).wrapping_add(22784), &v478, 56);
																v486 = ld_u64(((fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
																v487 = fla((fp as u64).wrapping_add(39456), 56);
																v488 = ld_u32(((fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
																v493 = lda_u32_o(add64(v486, mul64(cat_w(add_r(v488, v378), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v478);
																v494 = ie57194e366189d18(cx, fp.wrapping_add(41984), v478, v482, v493);
																v496 = sub_r(and_r(v430, splat(268435455u32 as u32)), splat(1u32 as u32));
																v498 = lda_u64_o(add64(v494, splat64(600u64 as u64)), v478);
																v504 = lda_u32_o(add64(v494, add64(v498, cat_w(mul_r(splat(4u32 as u32), v496), R([vdupq_n_u32(0); 2])))), v478);
																v506 = bsl_r(v478, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v504.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v476);
																v509 = v506;
																break 'b72;
															} else {
																v509 = v476;
																break 'b72;
															}
														}
														v510 = bsl_r(v445, v509, v455);
														v440 = v510;
														break 'b56;
													} else {
														v440 = v455;
														break 'b56;
													}
												} else {
													v440 = v436;
													break 'b56;
												}
											} else {
												v440 = v417;
												break 'b56;
											}
										}
										v441 = any(&v424);
										if v441 {
											'b69: {
												v512 = ceq_r(v179, splat(4294967295u32 as u32));
												v513 = v512;
												v514 = bic_r(v424, v513);
												v515 = any(&v514);
												if v515 {
													v521 = lda_u32_o(add64(v141, cat_w(add_r(v188, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v514);
													v522 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v71 as u64) as *const u8, (v522 as u64) as *mut u8, 176);
													v530 = lda_u32_o(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v514);
													v531 = ifff9f6520f5c572d(cx, fp.wrapping_add(41472), v514, splat64(v522 as u64), v156, v258, v521, v530);
													v532 = cne_r(v531, splat(4294967295u32 as u32));
													v533 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v243.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
													v534 = and_r(v532, splat(1));
													v537 = bsl_r(v514, ceq_r(v534, and_r(v533, splat(1))), v512);
													v540 = v537;
													break 'b69;
												} else {
													v540 = v512;
													break 'b69;
												}
											}
											v541 = bsl_r(v424, v540, v440);
											v395 = v541;
											break 'b38;
										} else {
											v395 = v440;
											break 'b38;
										}
									} else {
										v395 = v417;
										break 'b38;
									}
								} else {
									v395 = v375;
									break 'b38;
								}
							}
							v397 = ceq_r(v395, R([vdupq_n_u32(0); 2]));
							v398 = and_r(v171, v397);
							v399 = any(&v398);
							if v399 {
								v543 = lda_u32(v157, v398);
								sta_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v543, v124), splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v398, splat(1879048191u32 as u32));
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
	} else {
		return ;
	}
}

