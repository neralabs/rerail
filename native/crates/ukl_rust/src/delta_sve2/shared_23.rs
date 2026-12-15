//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `ch_part_sizes`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i441bd2cc6544b0b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>, a8: u64, a9: u64, a10: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v230: R<4>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v240: u64;
	let mut v241: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v63: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v64: bool;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v110: bool;
	let mut v195: R<2>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v153: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	'b3: {
		v3 = k;
		v230 = fla((fp as u64).wrapping_add(0), 4);
		v231 = (fp as u64).wrapping_add(0);
		v232 = a8.wrapping_sub(v231);
		v233 = add64(v230, splat64(v232 as u64));
		v234 = fla((fp as u64).wrapping_add(0), 4);
		v235 = (fp as u64).wrapping_add(0);
		v236 = a9.wrapping_sub(v235);
		v237 = add64(v234, splat64(v236 as u64));
		v238 = fla((fp as u64).wrapping_add(0), 4);
		v239 = (fp as u64).wrapping_add(0);
		v240 = a10.wrapping_sub(v239);
		v241 = add64(v238, splat64(v240 as u64));
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v29 = fla((fp as u64).wrapping_add(9728), 384);
		v30 = add64(a0, splat64(180u64 as u64));
		v31 = lda_u32(v30, v3);
		v32 = fla((fp as u64).wrapping_add(44288), 384);
		v33 = (l64(a0)[first(&v3) & 7] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = (words2(v31)[first(&v3) & 7] as u32);
			v40 = (fp as u64).wrapping_add(44288);
			v41 = (fp as u64).wrapping_add(100864);
			i7924c5dd9e25e76a(cx, fp.wrapping_add(69120), v3, a0, v39, 0u32, a2, 1u32, a3, v40.wrapping_sub(v41));
			break 'b3;
		} else {
			v45 = (words2(v31)[first(&v3) & 7] as u32);
			v46 = (fp as u64).wrapping_add(44288);
			v47 = (fp as u64).wrapping_add(100864);
			i199bd405137da707(cx, fp.wrapping_add(69120), v3, v33, v45, 0u32, a2, 1u32, a3, v46.wrapping_sub(v47));
			break 'b3;
		}
	}
	v51 = fla((fp as u64).wrapping_add(56832), 4);
	v53 = fla((fp as u64).wrapping_add(22016), 4);
	cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(44288), &v3, 384);
	v56 = i94256fa14f289fee(cx, fp.wrapping_add(36864), v3, v29);
	(v58, v59, v60) = (v3, v56, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v61 = any(&v58);
			if v61 {
				v67 = cne_r(v59, splat(4294967295u32 as u32));
				v68 = and_r(v58, v67);
				v69 = any(&v68);
				if v69 {
					'b16: {
						v72 = id7f5b3c4e988df3e(cx, fp.wrapping_add(36864), v68, a0, a1, splat(a4 as u32), a5, v59);
						v74 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
						v75 = and_r(v68, v74);
						v76 = bic_r(v68, v75);
						v77 = any(&v76);
						if v77 {
							'b20: {
								v80 = lda_u32(v30, v76);
								v81 = ieb52b72c7efd60e1(cx, fp.wrapping_add(44544), v76, a0, v80, v59, splat(2u32 as u32));
								v82 = lda_u32(v30, v76);
								v83 = ieb52b72c7efd60e1(cx, fp.wrapping_add(44544), v76, a0, v82, v59, splat(3u32 as u32));
								v84 = lda_u32(v30, v76);
								v85 = ieb52b72c7efd60e1(cx, fp.wrapping_add(36864), v76, a0, v84, v59, splat(4u32 as u32));
								v86 = lda_u32(v30, v76);
								v87 = ieb52b72c7efd60e1(cx, fp.wrapping_add(36864), v76, a0, v86, v59, splat(5u32 as u32));
								v88 = i60a43c48a67846d0(cx, fp.wrapping_add(36864), v76, a0, a2, a3, v81, v83);
								v90 = bsl_r(v76, add_r(v60, splat(1u32 as u32)), v60);
								v92 = lda_u32(add64(a1, splat64(432u64 as u64)), v76);
								v95 = eq64(v85, cat_w(v92, R([vdupq_n_u32(0); 2])));
								v96 = and_r(v76, v95);
								v97 = bic_r(v76, v95);
								v98 = any(&v96);
								if v98 {
									'b25: {
										v103 = i7836e5a3fa238248(cx, fp.wrapping_add(36864), v96, a1, a6, a7, v81);
										v105 = ceq_r(v103, splat(4294967295u32 as u32));
										v106 = bic_r(v96, v105);
										v107 = any(&v106);
										if v107 {
											v115 = lda_u32(add64(a1, cat_w(add_r(v103, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
											v116 = bsl_r(v106, v115, splat(0u32 as u32));
											v119 = v116;
											break 'b25;
										} else {
											v119 = splat(0u32 as u32);
											break 'b25;
										}
									}
									v120 = add_r(v119, splat(1u32 as u32));
									v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v121, v120); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v96, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v124 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v124, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v96, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v127 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v127, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v96, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									break 'b20;
								} else {
									break 'b20;
								}
							}
							v110 = any(&v97);
							if v110 {
								'b33: {
									v132 = lda_u32(add64(a1, splat64(428u64 as u64)), v97);
									v135 = eq64(v85, cat_w(v132, R([vdupq_n_u32(0); 2])));
									v136 = and_r(v97, v135);
									v137 = bic_r(v97, v135);
									v138 = any(&v136);
									if v138 {
										'b34: {
											v142 = ceq_r(v88, splat(0u32 as u32));
											v143 = bic_r(v136, v142);
											v146 = ic73e16509611d873(cx, fp.wrapping_add(36864), v136, a1, v87, bsl_r(v143, sub_r(v88, splat(1u32 as u32)), splat(0u32 as u32)));
											v148 = ceq_r(v146, splat(4294967295u32 as u32));
											v149 = bic_r(v136, v148);
											v150 = any(&v149);
											if v150 {
												v155 = i4f6ba9c4ed240a35(cx, fp.wrapping_add(36864), v149, a1, v146);
												v156 = bsl_r(v149, v155, v88);
												v159 = v156;
												break 'b34;
											} else {
												v159 = v88;
												break 'b34;
											}
										}
										v161 = cgt_r(v159, v88);
										v162 = bic_r(v136, v161);
										v163 = bsl_r(v162, v88, v159);
										v164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = add_r(v164, v163); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v136, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										break 'b33;
									} else {
										break 'b33;
									}
								}
								v153 = any(&v137);
								if v153 {
									v168 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v168, v88); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v137, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v172 = lda_u32(add64(a1, splat64(424u64 as u64)), v137);
									v175 = ne64(v85, cat_w(v172, R([vdupq_n_u32(0); 2])));
									v176 = and_r(v137, v175);
									v177 = any(&v176);
									if v177 {
										v180 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = add_r(v180, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v176, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										v183 = i6608ffbe68efb8e6(cx, fp.wrapping_add(36864), v176, a1, v87, v88);
										v185 = ceq_r(v183, splat(4294967295u32 as u32));
										v186 = and_r(v176, v185);
										v187 = any(&v186);
										if v187 {
											v190 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											{ let v = add_r(v190, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v186, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v101 = v90;
											break 'b16;
										} else {
											v101 = v90;
											break 'b16;
										}
									} else {
										v101 = v90;
										break 'b16;
									}
								} else {
									v101 = v90;
									break 'b16;
								}
							} else {
								v101 = v90;
								break 'b16;
							}
						} else {
							v101 = v60;
							break 'b16;
						}
					}
					if v69 {
						v195 = i94256fa14f289fee(cx, fp.wrapping_add(36864), v68, v29);
						(v58, v59, v60) = (v68, v195, v101);
						continue 'l4;
					} else {
						v63 = v101;
						break 'b9;
					}
				} else {
					v63 = v60;
					break 'b9;
				}
			} else {
				v63 = v60;
				break 'b9;
			}
		}
		'b17: {
			v64 = (a4 == 2u32);
			if v64 {
				v201 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v202 = cne_r(v201, splat(0u32 as u32));
				v205 = v202;
				break 'b17;
			} else {
				v205 = splat(if v64 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b28: {
			v206 = v205;
			v207 = and_r(v3, v206);
			v208 = any(&v207);
			if v208 {
				v211 = bsl_r(v207, add_r(v63, splat(1u32 as u32)), v63);
				v215 = lda_u32_o(add64(a1, cat_w(add_r(a5, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v207);
				v216 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(v215.0[r]); r += 1; } R(_o) };
				v217 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v217, v216); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v207, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v232 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v220 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v220, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v207, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v236 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v223 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let v = add_r(v223, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v207, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v240 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v228 = v211;
				break 'b28;
			} else {
				v228 = v63;
				break 'b28;
			}
		}
		return v228;
	}
}

/// `wv_run_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i441f5976c8af97cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: u32;
	'b4: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1) & 7] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(176u64 as u64));
			v24 = lda_u64(v23, v1);
			v25 = i5424fdea413933e1(cx, fp.wrapping_add(11776), v1, v24, a2);
			(v31, v32, v33) = (v1, 0u32, splat(if true { u32::MAX } else { 0 }));
			'l3: loop {
				v34 = any(&v31);
				if v34 {
					v36 = lda_u64(v23, v31);
					v40 = lda_u32(add64(v36, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v43 = and_r(clt_r(splat(v32 as u32), v40), v33);
					v44 = and_r(v31, v43);
					v45 = any(&v44);
					if v45 {
						'b11: {
							v51 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((v32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v44, v51);
							v53 = any(&v52);
							if v53 {
								v56 = i155d2e55ed3cadb3(cx, fp.wrapping_add(11776), v52, a3, a4, splat(v32 as u32));
								v61 = ibdffb73eaf90f573(cx, fp.wrapping_add(11776), v52, a0, a1, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v32))) as u32)));
								v63 = bsl_r(v52, eq64(v56, v61), v33);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v33;
								break 'b11;
							}
						}
						if v45 {
							v68 = v32.wrapping_add(1u32);
							(v31, v32, v33) = (v44, v68, v66);
							continue 'l3;
						} else {
							v29 = v66;
							break 'b4;
						}
					} else {
						v29 = v33;
						break 'b4;
					}
				} else {
					v29 = v33;
					break 'b4;
				}
			}
		} else {
			v27 = i4bb55df919388c9d(cx, fp.wrapping_add(0), v1, v12, a1, a2, v16, a4);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4457a2d1f2e6d176(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	'b5: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v17 = i9d668b5e514190a5(cx, fp.wrapping_add(1536), v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v15, splat(0u32 as u32));
			v21 = orr_r(v18, cge_r(v15, splat(64u32 as u32)));
			v22 = bic_r(v3, v21);
			v23 = any(&v22);
			if v23 {
				v29 = v17;
				v31 = shlv64(v29, and_r(lo::<2, 4>(cat_w(v15, R([vdupq_n_u32(0); 2]))), splat(63)));
				v33 = i9d668b5e514190a5(cx, fp.wrapping_add(1536), v22, add64(a0, splat64(72u64 as u64)), a1);
				v37 = bsl_w(v22, orr_r(v31, v33), v17);
				v27 = v37;
				break 'b5;
			} else {
				v27 = v17;
				break 'b5;
			}
		} else {
			v25 = ie1fd322e2008a16f(cx, fp.wrapping_add(0), v3, v8, a1);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i44e643b17bd4521f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v44: R<4>;
	let mut v47: R<4>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i8b65cfe230d817dd(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i38afa0c483837852(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i69a29d1341f43bca(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i0c319ebd69d255bc(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `text_ok`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i44ff00aa0bdc5632(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = fla((fp as u64).wrapping_add(768), 4);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<2> = splat(v11 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i9606965f62ab3e8e(cx, fp.wrapping_add(2048), v15, splat64(a0 as u64), v12, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i450bcccfbf3855bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v89: u64;
	let mut v55: R<4>;
	let mut v90: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i4c5e9a09f27d836d(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = ic844d9a78e885a0b(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = idb83b33b47ff2eb7(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let v: R<4> = v44; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v31, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v31, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = i418183ffeb9171e6(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v89, v90);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v76 = ie57194e366189d18(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i45589cfcda0fa707(cx: Cx) {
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
	ib19abf93f2e0fff6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4562f707c6534e6a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v91: u32;
	let mut v69: u32;
	let mut v67: u32;
	let mut v71: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v88: u32;
	let mut v86: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							'b17: {
								v57 = 336u32.wrapping_add(4488u32.wrapping_mul(v44));
								v59 = v57.wrapping_add(4u32.wrapping_mul(a4));
								v62 = a2.wrapping_add(((v59.wrapping_add(424u32) as u64)));
								v63 = (((v62 as u64)) as *const u32).read_unaligned();
								if ((v63 == 4294967295u32)) {
									v69 = v63;
									break 'b17;
								} else {
									v67 = v63.wrapping_add(1u32);
									v69 = v67;
									break 'b17;
								}
							}
							(((v62 as u64)) as *mut u32).write_unaligned(v69);
							v71 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(3584), v1, a0, a1, v27, a4);
							if ((!v71)) {
								'b24: {
									v76 = a2.wrapping_add(((v59.wrapping_add(680u32) as u64)));
									v77 = (((v76 as u64)) as *const u32).read_unaligned();
									v78 = (v77 as u64);
									v81 = v78.wrapping_add(((((v36 & 268435455u32)) as u64)));
									if ((v81 > 4294967295u64)) {
										v88 = 4294967295u32;
										break 'b24;
									} else {
										v86 = (v81 as u32);
										v88 = v86;
										break 'b24;
									}
								}
								(((v76 as u64)) as *mut u32).write_unaligned(v88);
								break 'b8;
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v91 = v27.wrapping_add(1u32);
					if v50 {
						if ((v91 < a3)) {
							v27 = v91;
							continue 'l5;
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

/// `sk_label_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i45a2fb38c21d901f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<4>;
	let mut v101: R<2>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i6fe3182c734a8471(cx, fp.wrapping_add(2048), v26, a0, a1);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					i252fd9d32ca5d801(cx, fp.wrapping_add(2048), v50, a0);
					v54 = i6fe3182c734a8471(cx, fp.wrapping_add(2048), v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words2(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words2(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i460cce07cf0b6f71(cx: Cx) {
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
	i5884ebc8725ec8e7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i461b9ce87551112e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(v16 as u32), v10, v19); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v33.0[r], v43.0[r]); r += 1; } R(_o) };
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46340866029ac37e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
					id66a444ae749d209(cx, fp.wrapping_add(65536), v106, v56, v71, v74, true, v109.wrapping_sub(v110));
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
					v133 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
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
						i0860be8ee51a7c34(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						ib7b541cb67273741(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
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
						i1385fe29b544efa9(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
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
					i46524ff140165d90(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i463cee562b52e006(cx: Cx) {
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
	i3f892d1b2c0d71a2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46524ff140165d90(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<2>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = idf8277192f0a7a10(cx, fp.wrapping_add(17408), v1, a1, v14, v26, a3);
	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v27, 1, v1, splat64(0u64 as u64));
	return ;
}

/// `chg_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4653314902165071(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v31: u32;
	let mut v38: u32;
	let mut v41: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v48: u32;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v61: u32;
	v0 = k;
	v3 = R([vdupq_n_u32(0); 2]);
	v14 = 0u32;
	v16 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v22 = ((a1 ^ a1.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
	v24 = (v22 ^ v22.wrapping_shr(15u32 as u32));
	v25 = v16.wrapping_sub(1u32);
	v26 = (v24 & v25);
	(v28, v29, v30) = (v26, v3, v14);
	'l1: loop {
		'b4: {
			v31 = 2u32.wrapping_mul(v28);
			v38 = (((v17.wrapping_add(((v19.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v31.wrapping_add(1u32)))) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 == 0u32)) {
				v41 = orr_r(v29, v0);
				(v51, v52) = (v41, 4294967295u32);
				break 'b4;
			} else {
				v48 = (((v17.wrapping_add(((v19.wrapping_add(4u32.wrapping_mul(0u32.wrapping_add(v31))) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v48 == a1)) {
					v56 = v38.wrapping_sub(1u32);
					v57 = orr_r(v29, v0);
					(v51, v52) = (v57, v56);
					break 'b4;
				} else {
					(v51, v52) = (v29, v30);
					break 'b4;
				}
			}
		}
		v53 = bic_r(v0, v51);
		v54 = any(&v53);
		if v54 {
			v61 = (v28.wrapping_add(1u32) & v25);
			if v54 {
				(v28, v29, v30) = (v61, v51, v52);
				continue 'l1;
			} else {
				return v52;
			}
		} else {
			return v52;
		}
	}
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i466fff6d6ed4c4bf(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<4>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v123: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u64;
	let mut v186: bool;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: R<2>;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v258: R<2>;
	v11 = k;
	v53 = 0u32;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(44032);
	i9c8e94a77e689ade(cx, fp.wrapping_add(27136), v11, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v11) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = ia215259217eebe44(cx, fp.wrapping_add(27136), v11, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v11, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v101 = v77.wrapping_add(24u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v102);
			v105 = (((v77.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v106 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v105);
			v108 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v109 = v80.wrapping_add(8u64);
			v110 = (((v109 as u64)) as *const u32).read_unaligned();
			v112 = (((v77.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v113 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v11, v62, v112);
			v114 = (fp as u64).wrapping_add(19712);
			v115 = (fp as u64).wrapping_add(30720);
			i1c573199502ecbeb(cx, fp.wrapping_add(27136), v11, v77, v103, v106, 8u32, v108, v110, v113, v114.wrapping_sub(v115));
			v118 = fla((fp as u64).wrapping_add(19712), 56);
			v119 = (l64(v118)[first(&v11) & 7] as u64);
			core::ptr::copy((v119 as u64) as *const u8, (v114 as u64) as *mut u8, 56);
			v123 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v128 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v130 = cge_r(v123, splat(v128 as u32));
			v131 = and_r(v11, v130);
			v132 = bic_r(v11, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v132, v62, v136);
				v139 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v140 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v132, v62, v139);
				v142 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v123), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v132, v146), 1);
				v150 = (((v80 as u64)) as *const u32).read_unaligned();
				v153 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v149.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v154 = and_r(v132, v153);
				v155 = orr_r(v131, v154);
				v156 = bic_r(v132, v155);
				v157 = any(&v156);
				if v157 {
					v160 = v77.wrapping_add(20u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					v162 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v156, v62, v161);
					v163 = (((v109 as u64)) as *const u32).read_unaligned();
					v164 = i1d0c37764b970f1c(cx, fp.wrapping_add(27136), v156, v137, v162, v140, v123, v150, 3u32, v163);
					v166 = ceq_r(v164, splat(4294967295u32 as u32));
					v167 = and_r(v156, v166);
					v168 = orr_r(v155, v167);
					v169 = bic_r(v156, v168);
					v170 = any(&v169);
					if v170 {
						'b16: {
							v173 = ica17b239ec895bc1(cx, fp.wrapping_add(27136), v169, v137, v140, v123, v150);
							v174 = v173;
							v175 = and_r(v169, v174);
							v176 = bic_r(v169, v174);
							v177 = any(&v175);
							if v177 {
								v181 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v182 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v181);
								v185 = v182;
								break 'b16;
							} else {
								v185 = v55;
								break 'b16;
							}
						}
						'b19: {
							v186 = any(&v176);
							if v186 {
								v189 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v190 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v189);
								v191 = bsl_w(v176, splat64(v190 as u64), splat64(v185 as u64));
								v194 = v191;
								break 'b19;
							} else {
								v194 = splat64(v185 as u64);
								break 'b19;
							}
						}
						'b22: {
							v195 = and_r(v149, splat(268435455u32 as u32));
							v196 = v77.wrapping_add(8u64);
							v197 = (((v196 as u64)) as *const u32).read_unaligned();
							v198 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v169, v62, v197);
							v199 = v77.wrapping_add(12u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v169, v62, v200);
							v202 = (((v160 as u64)) as *const u32).read_unaligned();
							v203 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v169, v62, v202);
							v204 = (((v101 as u64)) as *const u32).read_unaligned();
							v205 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v169, v62, v204);
							v206 = i3f5b410517674afb(cx, fp.wrapping_add(27136), v169, v62, v137, v198, v201, v203, v205, v114, v140, v123, v164, 3u32);
							if v177 {
								v208 = (((v196 as u64)) as *const u32).read_unaligned();
								v209 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v208);
								v210 = (((v199 as u64)) as *const u32).read_unaligned();
								v211 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v210);
								v212 = (((v160 as u64)) as *const u32).read_unaligned();
								v213 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v212);
								v214 = (((v101 as u64)) as *const u32).read_unaligned();
								v215 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v214);
								v217 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v218 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v175, v62, v217);
								v219 = i417510602cf70a89(cx, fp.wrapping_add(27136), v175, v62, v137, v209, v211, v213, v215, v114, v140, v123, v164, 3u32, v218, v195);
								v222 = v219;
								break 'b22;
							} else {
								v222 = splat(v53 as u32);
								break 'b22;
							}
						}
						'b25: {
							if v186 {
								v224 = (((v196 as u64)) as *const u32).read_unaligned();
								v225 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v224);
								v226 = (((v199 as u64)) as *const u32).read_unaligned();
								v227 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v226);
								v228 = (((v160 as u64)) as *const u32).read_unaligned();
								v229 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v228);
								v230 = (((v101 as u64)) as *const u32).read_unaligned();
								v231 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v230);
								v233 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v234 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v176, v62, v233);
								v235 = i417510602cf70a89(cx, fp.wrapping_add(27136), v176, v62, v137, v225, v227, v229, v231, v114, v140, v123, v164, 3u32, v234, v195);
								v236 = bsl_r(v176, v235, v222);
								v239 = v236;
								break 'b25;
							} else {
								v239 = v222;
								break 'b25;
							}
						}
						v240 = add_r(v195, v239);
						(v242, v243) = (v169, v240);
						'l26: loop {
							v244 = any(&v242);
							if v244 {
								v248 = clt_r(v243, add_r(v195, v206));
								v249 = and_r(v242, v248);
								v250 = any(&v249);
								if v250 {
									id260387f7575ac5c(cx, fp.wrapping_add(27136), v249, v194, v243);
									v254 = bic_r(v249, v168);
									v255 = any(&v254);
									if v255 {
										v258 = add_r(v243, splat(1u32 as u32));
										(v242, v243) = (v254, v258);
										continue 'l26;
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
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46a82e6bbac143e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46b8147897681a67(cx: Cx) {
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
	iffc87039571715cd(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `by_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46ec1422053a5f75(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(0), 104);
	cpy(at((fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(5120), v29, v10, a1, v37);
					v39 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = ic2ce5efdb0f9edb0(cx, fp.wrapping_add(5120), v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `consolidate_encwords`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i46ed12697009f8ba(cx: Cx) {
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
	ie398f2b4a29a31d3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `order_seal_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47080f97e121e387(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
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
	let mut v149: u64;
	let mut v153: bool;
	let mut v154: R<2>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: bool;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: u32;
	let mut v169: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
										v122 = bsl_r(v63, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v63, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v63, v114);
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
						'b27: {
							v137 = bic_r(v63, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(32512);
								v149 = (fp as u64).wrapping_add(52224);
								iebdbe74d80349d9e(cx, fp.wrapping_add(37888), v115, v146, v142, v145, v148.wrapping_sub(v149));
								v153 = ((((v148.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v154 = bsl_r(v115, splat(if v153 { u32::MAX } else { 0 }), v85);
								v156 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v157 = if4d177b29973b08b(cx, fp.wrapping_add(37888), v115, v146, v156);
								v158 = v153;
								if v158 {
									(v161, v162) = (0u32, v154);
									break 'b27;
								} else {
									(v161, v162) = (1u32, v154);
									break 'b27;
								}
							} else {
								(v161, v162) = (v45, v85);
								break 'b27;
							}
						}
						v164 = (words2(bsl_r(v137, splat(0u32 as u32), splat(v161 as u32)))[first(&v63) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v63, v92, v164);
						if v64 {
							v169 = v84.wrapping_add(1u32);
							if v64 {
								if ((v169 < v48)) {
									(v84, v85) = (v169, v162);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_stmts_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i471104ac6fd5fbbd(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: bool;
	let mut v163: u32;
	let mut v164: u32;
	let mut v173: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u32;
	let mut v186: u32;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v219: u32;
	let mut v221: u32;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v228: R<2>;
	let mut v232: u32;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v251: u32;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(53248);
	i9c8e94a77e689ade(cx, fp.wrapping_add(36352), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(8704), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = ia215259217eebe44(cx, fp.wrapping_add(36352), v11, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i6506bd37c82c5674(cx, fp.wrapping_add(36352), v11, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v11, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = if4d177b29973b08b(cx, fp.wrapping_add(36352), v11, v57, v128);
				v130 = (fp as u64).wrapping_add(36352);
				core::ptr::copy((v57 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = if4d177b29973b08b(cx, fp.wrapping_add(43008), v11, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v137 = if4d177b29973b08b(cx, fp.wrapping_add(36352), v11, v57, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 428u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = i82b155760a7a5560(cx, fp.wrapping_add(36352), v11, v83, 2u32, ((v148.wrapping_add(44u32.wrapping_mul(v153)) as u64)));
			if ((!v157)) {
				return ;
			} else {
				'b22: {
					if ((0u32 < v84)) {
						(v163, v164) = (0u32, 0u32);
						'l21: loop {
							v169 = (((v129.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v163)) as u64))) as u64)) as *const u32).read_unaligned();
							v170 = v164.wrapping_add(v169);
							v171 = any(&v11);
							if v171 {
								v186 = v163.wrapping_add(1u32);
								if v171 {
									if ((v186 < v84)) {
										(v163, v164) = (v186, v170);
										continue 'l21;
									} else {
										v173 = v170;
										break 'b22;
									}
								} else {
									v173 = v170;
									break 'b22;
								}
							} else {
								v173 = v170;
								break 'b22;
							}
						}
					} else {
						v173 = 0u32;
						break 'b22;
					}
				}
				v174 = fla((fp as u64).wrapping_add(22528), 184);
				v175 = fla((fp as u64).wrapping_add(28416), 184);
				v176 = (fp as u64).wrapping_add(28416);
				v177 = (fp as u64).wrapping_add(48640);
				id13f2a5b57725815(cx, fp.wrapping_add(36352), v11, v57, v134, v137, v84, v176.wrapping_sub(v177));
				cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(28416), &v11, 184);
				v181 = i17fb5f96b73f8571(cx, fp.wrapping_add(36352), v11, v57, v134, v84);
				if ((0u32 < v181)) {
					(v194, v195) = (0u32, splat(v173 as u32));
					'l29: loop {
						'b34: {
							v196 = add_r(splat(v194 as u32), a30);
							v197 = clt_r(v196, splat(v181 as u32));
							v198 = v197;
							v199 = and_r(v11, v198);
							v200 = any(&v199);
							if v200 {
								v204 = i1a866c1503f978d4(cx, fp.wrapping_add(36352), v199, v174, v196);
								v205 = bsl_r(v199, v204, v197);
								v208 = v205;
								break 'b34;
							} else {
								v208 = v197;
								break 'b34;
							}
						}
						'b37: {
							v209 = v208;
							v210 = bic_r(v11, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(35328);
							v213 = (fp as u64).wrapping_add(39424);
							i3781a9c4516f6cdc(cx, fp.wrapping_add(36352), v11, v211, a30, a31, a27, v212.wrapping_sub(v213));
							v216 = and_r(v11, v209);
							v217 = any(&v216);
							if v217 {
								v219 = (((v144 as u64)) as *const u32).read_unaligned();
								v221 = v148.wrapping_add(36u32.wrapping_mul(v219));
								v222 = fla((fp as u64).wrapping_add(35328), 8);
								v223 = ld_u32(((fp as u64).wrapping_add(35328)) as *const u8, iota(0), 8);
								v228 = add_r(splat(v221 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v195, v223)), splat(0u32 as u32))));
								{ let i = words2(v228); stj_u32(v216, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v232 = (((v144 as u64)) as *const u32).read_unaligned();
								v234 = v148.wrapping_add(36u32.wrapping_mul(v232));
								v235 = ld_u32(((fp as u64).wrapping_add(35328)) as *const u8, iota(0), 8);
								v240 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v195, v235)), splat(1u32 as u32))));
								{ let i = words2(v240); stj_u32(v216, v196, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						v246 = fla((fp as u64).wrapping_add(35332), 8);
						v247 = ld_u32(((fp as u64).wrapping_add(35332)) as *const u8, iota(0), 8);
						v248 = add_r(v195, v247);
						v249 = any(&v11);
						if v249 {
							v251 = v194.wrapping_add(a31);
							if v249 {
								if ((v251 < v181)) {
									(v194, v195) = (v251, v248);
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

/// `clif_bloom_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47232ea4154443f0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `src_place_pass`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4758d415fc39bd8b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: u32, a5: R<2>, a6: R<2>, a7: R<2>) {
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
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i3ad55ea673e5f11c(cx, fp.wrapping_add(9728), v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 2])));
	v36 = lda_u32_o(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
	sta_u32_o(v31, v0, v36);
	return ;
}

/// `wave_head_groups_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i47954778b055359c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

