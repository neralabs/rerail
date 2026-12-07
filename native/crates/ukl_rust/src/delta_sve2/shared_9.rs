//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `text_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i174d009a95415434(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v10: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v108: u32;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v144: u32;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v175: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v153: bool;
	let mut v157: bool;
	let mut v165: bool;
	let mut v161: bool;
	let mut v169: bool;
	let mut v173: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	'b5: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v22 = lda_u32(a1, v5);
		v23 = add64(a0, splat64(12u64 as u64));
		v24 = lda_u32(v23, v5);
		v26 = cge_r(v22, v24);
		v27 = and_r(v5, v26);
		v28 = bic_r(v5, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u64(a0, v28);
				v32 = lda_u32(a1, v28);
				sta_u32(a1, v28, add_r(v32, splat(1u32 as u32)));
				v37 = lda_u8_o(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 2]))), v28);
				v38 = v37;
				v40 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v28), R([vdupq_n_u32(0); 2]));
				v41 = ceq_r(v40, R([vdupq_n_u32(0); 2]));
				v44 = orr_r(v41, cne_r(v38, splat(92u32 as u32)));
				v45 = and_r(v28, v44);
				v46 = any(&v45);
				if v46 {
					v52 = clt_r(v38, splat(128u32 as u32));
					v53 = bic_r(v45, v52);
					v55 = clt_r(v38, splat(224u32 as u32));
					v56 = bic_r(v53, v55);
					v58 = clt_r(v38, splat(240u32 as u32));
					v59 = bic_r(v56, v58);
					v62 = bsl_r(v53, bsl_r(v56, bsl_r(v59, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
					sta_u32(a2, v45, v38);
					(v71, v72) = (v45, 1u32);
					'l6: loop {
						'b14: {
							v73 = any(&v71);
							if v73 {
								v79 = clt_r(splat(v72 as u32), v62);
								v80 = v79;
								v81 = and_r(v71, v80);
								v82 = lda_u32(a1, v81);
								v83 = lda_u32(v23, v81);
								v86 = and_r(v79, clt_r(v82, v83));
								v87 = and_r(v71, v86);
								v88 = any(&v87);
								if v88 {
									v91 = lda_u64(a0, v87);
									v92 = lda_u32(a1, v87);
									sta_u32(a1, v87, add_r(v92, splat(1u32 as u32)));
									v97 = lda_u8(add64(v91, cat_w(v92, R([vdupq_n_u32(0); 2]))), v87);
									v98 = v97;
									v99 = 8u32.wrapping_mul(v72);
									v100 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32((((v99 as u32) % 32) as i32)))));
									v101 = lda_u32(a2, v87);
									sta_u32(a2, v87, orr_r(v101, v100));
									v104 = bic_r(v87, v27);
									v105 = any(&v104);
									if v105 {
										v108 = v72.wrapping_add(1u32);
										(v71, v72) = (v104, v108);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v75 = bic_r(v45, v27);
						v76 = bsl_r(v75, v62, splat(0u32 as u32));
						v77 = orr_r(v27, v75);
						(v66, v67) = (v77, v76);
						break 'b7;
					}
				} else {
					(v66, v67) = (v27, splat(0u32 as u32));
					break 'b7;
				}
			}
			v68 = bic_r(v28, v66);
			v69 = any(&v68);
			if v69 {
				'b19: {
					v111 = lda_u32(a1, v68);
					v112 = lda_u32(v23, v68);
					v114 = cge_r(v111, v112);
					v115 = and_r(v68, v114);
					v116 = any(&v115);
					if v116 {
						v119 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v115, splat(92u32 as u32), a2);
						v120 = bsl_r(v115, v119, v67);
						v121 = orr_r(v66, v115);
						(v124, v125) = (v121, v120);
						break 'b19;
					} else {
						(v124, v125) = (v66, v67);
						break 'b19;
					}
				}
				v126 = bic_r(v68, v124);
				v127 = any(&v126);
				if v127 {
					v129 = lda_u64(a0, v126);
					v130 = lda_u32(a1, v126);
					sta_u32(a1, v126, add_r(v130, splat(1u32 as u32)));
					v135 = lda_u8_o(add64(v129, cat_w(v130, R([vdupq_n_u32(0); 2]))), v126);
					v136 = v135;
					(v139, v140, v141) = (v126, v126, v125);
					'l22: loop {
						v142 = any(&v139);
						if v142 {
							'b39: {
								'b38: {
									'b36: {
										'b37: {
											'b35: {
												'b34: {
													v144 = (words2(v136)[first(&v139) & 7] as u32);
													v146 = ceq_r(v136, splat(v144 as u32));
													v147 = and_r(v139, v146);
													v148 = bic_r(v139, v147);
													match v144 {
														34u32 => {
															v175 = any(&v147);
															if v175 {
																v183 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v147, splat(34u32 as u32), a2);
																v184 = bsl_r(v147, v183, v141);
																(v151, v152) = (v10, v184);
																break 'b34;
															} else {
																(v139, v140, v141) = (v148, v147, v141);
																continue 'l22;
															}
														}
														92u32 => {
															(v151, v152) = (v147, v141);
															break 'b34;
														}
														110u32 => {
															(v155, v156) = (v147, v141);
															break 'b35;
														}
														114u32 => {
															(v163, v164) = (v147, v141);
															break 'b36;
														}
														116u32 => {
															(v159, v160) = (v147, v141);
															break 'b37;
														}
														117u32 => {
															(v167, v168) = (v147, v141);
															break 'b38;
														}
														_ => {
															(v171, v172) = (v147, v141);
															break 'b39;
														}
													}
												}
												v153 = any(&v151);
												if v153 {
													v187 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v151, splat(92u32 as u32), a2);
													v188 = bsl_r(v151, v187, v152);
													(v155, v156) = (v10, v188);
													break 'b35;
												} else {
													(v139, v140, v141) = (v148, v151, v152);
													continue 'l22;
												}
											}
											v157 = any(&v155);
											if v157 {
												v191 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v155, splat(10u32 as u32), a2);
												v192 = bsl_r(v155, v191, v156);
												(v159, v160) = (v10, v192);
												break 'b37;
											} else {
												(v139, v140, v141) = (v148, v155, v156);
												continue 'l22;
											}
										}
										v161 = any(&v159);
										if v161 {
											v195 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v159, splat(9u32 as u32), a2);
											v196 = bsl_r(v159, v195, v160);
											(v163, v164) = (v10, v196);
											break 'b36;
										} else {
											(v139, v140, v141) = (v148, v159, v160);
											continue 'l22;
										}
									}
									v165 = any(&v163);
									if v165 {
										v199 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v163, splat(13u32 as u32), a2);
										v200 = bsl_r(v163, v199, v164);
										(v167, v168) = (v10, v200);
										break 'b38;
									} else {
										(v139, v140, v141) = (v148, v163, v164);
										continue 'l22;
									}
								}
								v169 = any(&v167);
								if v169 {
									'b54: {
										v203 = i70bcf09c66c0446d(cx, fp.wrapping_add(2560), v167, a0, a1);
										v205 = ceq_r(v203, splat(4294967295u32 as u32));
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											v210 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v206, v203, a2);
											v211 = bsl_r(v206, v210, splat(4294967295u32 as u32));
											v214 = v211;
											break 'b54;
										} else {
											v214 = splat(4294967295u32 as u32);
											break 'b54;
										}
									}
									v215 = bsl_r(v167, v214, v168);
									(v171, v172) = (v10, v215);
									break 'b39;
								} else {
									(v139, v140, v141) = (v148, v167, v168);
									continue 'l22;
								}
							}
							v173 = any(&v171);
							if v173 {
								v217 = lda_u32(a1, v171);
								sta_u32(a1, v171, sub_r(v217, splat(1u32 as u32)));
								v220 = i1527e60331c47cb0(cx, fp.wrapping_add(2560), v171, splat(92u32 as u32), a2);
								v221 = bsl_r(v171, v220, v172);
								(v139, v140, v141) = (v148, v10, v221);
								continue 'l22;
							} else {
								(v139, v140, v141) = (v148, v171, v172);
								continue 'l22;
							}
						} else {
							v49 = v141;
							break 'b5;
						}
					}
				} else {
					v49 = v125;
					break 'b5;
				}
			} else {
				v49 = v67;
				break 'b5;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v49;
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i175e58e74df58048(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = (fp as u64).wrapping_add(17920);
	v33 = v32.wrapping_add(0u64);
	v34 = v30.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	(((v32.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v32.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v32.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v32.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(368u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	return ;
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i179f1e62c1100ea8(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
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
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v148: R<2>;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v167: u64;
	let mut v169: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v181: u64;
	let mut v183: u32;
	let mut v187: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(38912), v9);
	v59 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ia215259217eebe44(cx, fp.wrapping_add(38912), v9, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v9, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = v81.wrapping_add(360u64);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v9, v103);
			v105 = bic_r(v9, v104);
			v106 = any(&v105);
			if v106 {
				v109 = cne_r(v96, splat(0u32 as u32));
				v110 = and_r(v105, v109);
				v111 = orr_r(v104, v110);
				v112 = bic_r(v105, v111);
				v113 = any(&v112);
				if v113 {
					'b14: {
						v116 = (fp as u64).wrapping_add(19968);
						v117 = (fp as u64).wrapping_add(26880);
						ie53d3025947d15ff(cx, fp.wrapping_add(38912), v112, v56, v70, v73, true);
						v119 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 216);
						core::ptr::copy((v117 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
						v123 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v125 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v126 = (fp as u64).wrapping_add(33792);
						v127 = v70.wrapping_add(4u64);
						v128 = (((v127 as u64)) as *const u32).read_unaligned();
						v129 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v128);
						v130 = (fp as u64).wrapping_add(35840);
						ieb18acef1b9e67bd(cx, fp.wrapping_add(38912), v112, v129, v125);
						v132 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v132 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
						core::ptr::copy((v130 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
						v136 = (((v130.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v137 = (((v127 as u64)) as *const u32).read_unaligned();
						v138 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v137);
						v140 = (((v123.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v140 != 0u32)) {
							v144 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v126 as u64) as *const u8, (v144 as u64) as *mut u8, 64);
							v146 = (((v144 as u64)) as *const u64).read_unaligned();
							{ let a = [(v146.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v112); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v151 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v153 = (((v151 as u64)) as *const u64).read_unaligned();
						v155 = (((v153.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v155 != 0u32)))) {
							i0cc4487fbb814acf(cx, fp.wrapping_add(38912), v112, v116, v138);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v163 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v164 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v112, v56, v163);
						i3019d36468cd1b97(cx, fp.wrapping_add(38912), v112, v116, v126, v138, v164);
						core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
						v167 = (((v151 as u64)) as *const u64).read_unaligned();
						v169 = (((v167.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v169 != 0u32)))) {
							v173 = v81.wrapping_add(372u64);
							v175 = (((v138.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v173 as u64)) as *mut u32).write_unaligned(((v175 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v126 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
					v181 = (((v151 as u64)) as *const u64).read_unaligned();
					v183 = (((v181.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v183 != 0u32)) {
						v187 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v82 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v187)));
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
}

/// `wv_ezero`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17e588e3193399e9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = lda_u64_o(add64(a0, splat64(176u64 as u64)), v1);
		v12 = lda_u32_o(add64(v8, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v13 = sub_r(v12, splat(1u32 as u32));
		v14 = i8cd331cd555ee059(cx, fp.wrapping_add(10240), v1, a0, a1, v13);
		v15 = ceq_r(v14, R([vdupq_n_u32(0); 2]));
		v16 = v15;
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = i7eadfc0fcf86e965(cx, fp.wrapping_add(10240), v17, a0, a1, v13);
			v22 = bsl_r(v17, eq64(v20, splat64((0i64 as i64) as u64)), v15);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v15;
			break 'b3;
		}
	}
	return v25;
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17eebf144b6d9a6c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u64, a6: R<2>, a7: R<2>, a8: bool) -> R<2> {
	let mut v25: R<2>;
	let mut v35: R<2>;
	let mut v37: u32;
	let mut v57: u32;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: u32;
	let mut v80: i64;
	let mut v82: u32;
	let mut v83: i64;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v86: R<2>;
	let mut v92: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v188: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v245: R<4>;
	let mut v1559: u64;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v263: R<2>;
	let mut v267: R<2>;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v300: R<2>;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v258: R<4>;
	let mut v260: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v305: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v183: u32;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v427: R<2>;
	let mut v428: u32;
	let mut v429: R<4>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v322: u32;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v436: bool;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v413: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v370: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v450: bool;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v383: u32;
	let mut v384: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v397: u32;
	let mut v398: R<2>;
	let mut v400: R<4>;
	let mut v401: R<4>;
	let mut v408: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v1334: R<2>;
	let mut v1335: bool;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1339: R<2>;
	let mut v1345: R<2>;
	let mut v1351: R<2>;
	let mut v1357: R<2>;
	let mut v1363: R<2>;
	let mut v1369: R<2>;
	let mut v1375: R<2>;
	let mut v1381: R<2>;
	let mut v1385: R<2>;
	let mut v1387: R<2>;
	let mut v1388: R<2>;
	let mut v1391: R<2>;
	let mut v1392: R<2>;
	let mut v410: u32;
	let mut v464: bool;
	let mut v467: R<2>;
	let mut v1393: R<2>;
	let mut v1394: bool;
	let mut v491: R<2>;
	let mut v489: R<2>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v485: bool;
	let mut v1397: R<2>;
	let mut v1403: R<2>;
	let mut v1409: R<2>;
	let mut v1415: R<2>;
	let mut v1417: R<4>;
	let mut v1422: R<2>;
	let mut v1428: R<2>;
	let mut v1434: R<2>;
	let mut v1440: R<2>;
	let mut v1441: u32;
	let mut v1442: R<2>;
	let mut v1443: R<2>;
	let mut v1444: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: u32;
	let mut v496: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v708: R<2>;
	let mut v1445: bool;
	let mut v497: bool;
	let mut v709: R<4>;
	let mut v1557: u64;
	let mut v710: R<4>;
	let mut v1558: u64;
	let mut v712: R<4>;
	let mut v713: R<4>;
	let mut v714: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v1454: R<2>;
	let mut v1455: R<2>;
	let mut v1456: bool;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1449: R<2>;
	let mut v506: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: bool;
	let mut v499: R<2>;
	let mut v720: R<4>;
	let mut v1560: u64;
	let mut v722: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v1459: R<4>;
	let mut v1460: R<2>;
	let mut v1461: R<2>;
	let mut v1463: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: R<2>;
	let mut v1468: bool;
	let mut v1450: R<2>;
	let mut v1451: bool;
	let mut v515: R<4>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v1471: R<4>;
	let mut v1472: R<2>;
	let mut v1474: R<2>;
	let mut v1475: R<2>;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v1478: R<2>;
	let mut v1479: R<2>;
	let mut v1482: R<2>;
	let mut v1485: R<2>;
	let mut v1486: R<2>;
	let mut v1489: R<2>;
	let mut v1490: R<2>;
	let mut v1491: R<2>;
	let mut v1492: R<2>;
	let mut v1548: R<2>;
	let mut v1552: R<2>;
	let mut v1554: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v560: R<2>;
	let mut v561: u32;
	let mut v562: R<2>;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v1494: R<2>;
	let mut v1495: R<2>;
	let mut v1496: R<2>;
	let mut v1497: R<2>;
	let mut v1498: R<2>;
	let mut v1500: R<2>;
	let mut v1501: R<2>;
	let mut v1502: R<2>;
	let mut v1503: R<2>;
	let mut v1504: R<2>;
	let mut v1505: bool;
	let mut v536: u64;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v563: bool;
	let mut v753: R<2>;
	let mut v756: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v1509: R<2>;
	let mut v1511: R<2>;
	let mut v1517: R<2>;
	let mut v1523: R<2>;
	let mut v1525: R<4>;
	let mut v1526: R<4>;
	let mut v1531: R<2>;
	let mut v1533: R<4>;
	let mut v1534: R<4>;
	let mut v1541: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: bool;
	let mut v565: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v769: R<2>;
	let mut v771: R<2>;
	let mut v772: u32;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v1331: u32;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v576: u64;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: bool;
	let mut v566: R<2>;
	let mut v600: R<2>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v778: bool;
	let mut v1543: u32;
	let mut v555: u32;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v603: bool;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: bool;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v595: bool;
	let mut v607: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v605: R<2>;
	let mut v794: R<4>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v785: R<2>;
	let mut v786: bool;
	let mut v597: u32;
	let mut v615: u64;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v807: R<2>;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v810: bool;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v626: u32;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v633: R<2>;
	let mut v816: R<4>;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v822: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v831: u32;
	let mut v844: R<2>;
	let mut v845: bool;
	let mut v640: R<2>;
	let mut v641: u32;
	let mut v642: R<2>;
	let mut v854: R<2>;
	let mut v855: u32;
	let mut v856: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: R<2>;
	let mut v643: bool;
	let mut v857: bool;
	let mut v652: bool;
	let mut v645: R<2>;
	let mut v878: bool;
	let mut v859: R<2>;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v922: R<2>;
	let mut v923: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: R<2>;
	let mut v927: R<2>;
	let mut v928: R<2>;
	let mut v930: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: bool;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v942: R<2>;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v656: R<2>;
	let mut v659: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v882: R<2>;
	let mut v885: R<2>;
	let mut v860: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v954: R<2>;
	let mut v955: bool;
	let mut v945: R<2>;
	let mut v946: R<2>;
	let mut v947: bool;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: bool;
	let mut v958: R<2>;
	let mut v959: R<2>;
	let mut v960: bool;
	let mut v963: R<2>;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v997: R<2>;
	let mut v998: bool;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: bool;
	let mut v894: u64;
	let mut v895: u32;
	let mut v897: bool;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v980: bool;
	let mut v983: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v975: R<2>;
	let mut v1002: R<2>;
	let mut v1003: R<2>;
	let mut v1004: bool;
	let mut v1007: R<2>;
	let mut v1008: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v684: R<2>;
	let mut v900: u32;
	let mut v903: R<2>;
	let mut v906: R<2>;
	let mut v986: R<2>;
	let mut v987: R<2>;
	let mut v990: R<2>;
	let mut v984: R<2>;
	let mut v1016: R<2>;
	let mut v1017: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1022: R<2>;
	let mut v1023: R<2>;
	let mut v1027: R<2>;
	let mut v1030: R<2>;
	let mut v1009: R<2>;
	let mut v1011: R<2>;
	let mut v1012: R<2>;
	let mut v1013: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v991: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: bool;
	let mut v1115: R<2>;
	let mut v1118: R<2>;
	let mut v1119: R<2>;
	let mut v1122: R<2>;
	let mut v689: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v913: u32;
	let mut v1036: R<4>;
	let mut v1037: R<2>;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1041: bool;
	let mut v1044: R<2>;
	let mut v1123: R<2>;
	let mut v1125: R<2>;
	let mut v1131: R<2>;
	let mut v1133: R<4>;
	let mut v1138: R<2>;
	let mut v1144: R<2>;
	let mut v1146: R<4>;
	let mut v1147: R<4>;
	let mut v1152: R<2>;
	let mut v1154: R<4>;
	let mut v1155: R<4>;
	let mut v1160: R<2>;
	let mut v1165: R<2>;
	let mut v1166: u32;
	let mut v1167: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: bool;
	let mut v1051: R<4>;
	let mut v1052: R<2>;
	let mut v1054: R<2>;
	let mut v1055: R<2>;
	let mut v1056: bool;
	let mut v1046: R<2>;
	let mut v1047: R<2>;
	let mut v1048: R<2>;
	let mut v1049: bool;
	let mut v1168: bool;
	let mut v701: u32;
	let mut v1061: R<2>;
	let mut v1064: R<2>;
	let mut v1066: R<2>;
	let mut v1067: R<2>;
	let mut v1068: R<2>;
	let mut v1069: R<2>;
	let mut v1070: bool;
	let mut v1097: R<2>;
	let mut v1100: R<2>;
	let mut v1208: R<2>;
	let mut v1209: R<2>;
	let mut v1210: bool;
	let mut v1170: R<2>;
	let mut v1074: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1079: R<2>;
	let mut v1080: R<2>;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1088: R<2>;
	let mut v1091: R<2>;
	let mut v1105: R<2>;
	let mut v1106: R<2>;
	let mut v1107: R<2>;
	let mut v1108: R<2>;
	let mut v1109: R<2>;
	let mut v1110: R<2>;
	let mut v1111: R<2>;
	let mut v1213: R<4>;
	let mut v1214: R<2>;
	let mut v1216: R<2>;
	let mut v1217: R<2>;
	let mut v1218: R<2>;
	let mut v1219: R<2>;
	let mut v1221: R<2>;
	let mut v1223: R<2>;
	let mut v1225: R<4>;
	let mut v1228: R<2>;
	let mut v1229: R<2>;
	let mut v1230: bool;
	let mut v1172: R<2>;
	let mut v1175: R<2>;
	let mut v1177: R<4>;
	let mut v1179: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1187: R<2>;
	let mut v1188: R<2>;
	let mut v1194: R<2>;
	let mut v1201: R<2>;
	let mut v1203: R<2>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1092: R<2>;
	let mut v1093: R<2>;
	let mut v1094: R<2>;
	let mut v1233: R<4>;
	let mut v1234: R<2>;
	let mut v1235: R<2>;
	let mut v1238: R<2>;
	let mut v1239: R<2>;
	let mut v1240: R<2>;
	let mut v1241: R<2>;
	let mut v1244: R<2>;
	let mut v1246: R<4>;
	let mut v1247: R<2>;
	let mut v1248: R<2>;
	let mut v1249: bool;
	let mut v1252: R<2>;
	let mut v1253: R<2>;
	let mut v1292: R<2>;
	let mut v1293: R<2>;
	let mut v1294: R<2>;
	let mut v1295: R<2>;
	let mut v1296: R<2>;
	let mut v1297: R<2>;
	let mut v1298: bool;
	let mut v1254: R<2>;
	let mut v1256: R<2>;
	let mut v1259: R<2>;
	let mut v1260: R<2>;
	let mut v1263: R<2>;
	let mut v1267: R<2>;
	let mut v1273: R<2>;
	let mut v1275: R<4>;
	let mut v1276: R<4>;
	let mut v1281: R<2>;
	let mut v1283: R<4>;
	let mut v1284: R<4>;
	let mut v1289: R<2>;
	let mut v1290: bool;
	let mut v1302: R<2>;
	let mut v1305: R<2>;
	let mut v1306: R<2>;
	let mut v1307: R<2>;
	let mut v1308: bool;
	let mut v1328: u32;
	let mut v1311: R<2>;
	let mut v1314: R<2>;
	let mut v1315: bool;
	let mut v1318: R<2>;
	let mut v1319: R<2>;
	let mut v1322: R<2>;
	let mut v1325: R<2>;
	'b4: {
		v25 = k;
		v35 = R([vdupq_n_u32(0); 2]);
		v37 = 0u32;
		v57 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v58 = fla((fp as u64).wrapping_add(8960), 56);
		v59 = i42f5c7f3e1df869d(cx, fp.wrapping_add(23040), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v58);
		v61 = ceq_r(v59, R([vdupq_n_u32(0); 2]));
		v62 = and_r(v25, v61);
		v63 = bic_r(v25, v62);
		v64 = any(&v63);
		if v64 {
			v66 = ld_u64(((fp as u64).wrapping_add(8960)) as *const u8, iota(0), 56);
			v67 = fla((fp as u64).wrapping_add(8968), 56);
			v68 = ld_u64(((fp as u64).wrapping_add(8968)) as *const u8, iota(0), 56);
			v69 = fla((fp as u64).wrapping_add(9008), 56);
			v70 = ld_u32(((fp as u64).wrapping_add(9008)) as *const u8, iota(0), 56);
			v71 = i68ed7cbc189c9158(cx, fp.wrapping_add(23040), v63, a0, a1, v66, v68);
			v72 = ib71e1b0509d3c4ee(cx, fp.wrapping_add(23040), v63, splat64(a1 as u64), v58);
			v73 = i849d7f03ace18dff(cx, fp.wrapping_add(23040), v63, splat64(a0 as u64), splat64(a1 as u64), v58);
			v74 = i7f66545f4d89a086(cx, fp.wrapping_add(23040), v63, splat64(a1 as u64), v58);
			v76 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 as i64);
			v79 = (((a1.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 as i64);
			v82 = (((a1.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 as i64);
			(v88, v89, v90, v91) = (v63, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v92 = any(&v88);
					if v92 {
						v130 = clt_r(splat(v89 as u32), v70);
						v131 = and_r(v88, v130);
						v132 = any(&v131);
						if v132 {
							'b14: {
								v135 = fla((fp as u64).wrapping_add(30208), 56);
								cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v131, 56);
								v137 = cne_r(a7, splat(4294967295u32 as u32));
								v140 = and_r(v137, splat(if ((v89 < 64u32)) { u32::MAX } else { 0 }));
								v141 = and_r(v131, v140);
								v142 = bic_r(v131, v140);
								v143 = 4u32.wrapping_mul(v89);
								v144 = add_r(a7, splat(v143 as u32));
								v147 = ld_u32(base_on(&v141, 0u64.wrapping_add((a5 as u64))), ix_on(v141, v144), 1);
								v148 = any(&v142);
								if v148 {
									v151 = i2aa59f795989e6e0(cx, fp.wrapping_add(33280), v142, splat64(a0 as u64), splat64(a1 as u64), v135, splat(v89 as u32));
									v152 = bsl_r(v142, v151, v147);
									v155 = v152;
									break 'b14;
								} else {
									v155 = v147;
									break 'b14;
								}
							}
							'b24: {
								v156 = ic19d17754d1e37cb(cx, fp.wrapping_add(23040), v131, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, splat(v89 as u32), v155);
								v157 = ic05c967fcb10c291(cx, fp.wrapping_add(23040), v131, a1, v156);
								v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
								v160 = and_r(v131, v159);
								v161 = any(&v160);
								if v161 {
									v164 = bsl_r(v160, add_r(v90, splat(1u32 as u32)), v90);
									v165 = fla((fp as u64).wrapping_add(9004), 56);
									v166 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
									v167 = cgt_r(v166, splat(0u32 as u32));
									v168 = v167;
									v169 = and_r(v160, v168);
									v170 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
									v173 = and_r(v167, ceq_r(v164, v170));
									v174 = and_r(v160, v173);
									v175 = bsl_r(v174, splat(v89 as u32), v91);
									(v178, v179) = (v164, v175);
									break 'b24;
								} else {
									(v178, v179) = (v90, v91);
									break 'b24;
								}
							}
							v180 = bic_r(v131, v62);
							v181 = any(&v180);
							if v181 {
								v183 = v89.wrapping_add(1u32);
								(v88, v89, v90, v91) = (v180, v183, v178, v179);
								continue 'l3;
							} else {
								(v94, v95) = (v178, v179);
								break 'b9;
							}
						} else {
							(v94, v95) = (v90, v91);
							break 'b9;
						}
					} else {
						(v94, v95) = (v90, v91);
						break 'b9;
					}
				}
				'b15: {
					v96 = fla((fp as u64).wrapping_add(8988), 56);
					v97 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v98 = ceq_r(v97, splat(0u32 as u32));
					v99 = ceq_r(v71, R([vdupq_n_u32(0); 2]));
					v100 = and_r(v98, v99);
					v101 = v100;
					v102 = and_r(v63, v101);
					v103 = fla((fp as u64).wrapping_add(9004), 56);
					v104 = ld_u32(((fp as u64).wrapping_add(9004)) as *const u8, iota(0), 56);
					v107 = and_r(v100, ceq_r(v104, add_r(v94, splat(1u32 as u32))));
					v108 = add_r(a4, splat(0u32 as u32));
					v110 = add64(splat64(a1 as u64), cat_w(v108, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v108, 1, v63, (lo::<2, 4>(v66)));
					v113 = add_r(a4, splat(4u32 as u32));
					v115 = add64(splat64(a1 as u64), cat_w(v113, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v113, 1, v63, (lo::<2, 4>(v68)));
					v118 = add_r(a4, splat(8u32 as u32));
					v120 = add64(splat64(a1 as u64), cat_w(v118, R([vdupq_n_u32(0); 2])));
					v121 = lo::<2, 4>(v72);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v118, 1, v63, v121);
					v123 = add_r(a4, splat(12u32 as u32));
					v125 = add64(splat64(a1 as u64), cat_w(v123, R([vdupq_n_u32(0); 2])));
					v126 = v66;
					if ((v57 == 4294967295u32)) {
						v188 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v64 {
							v251 = i1393c93916599f69(cx, fp.wrapping_add(31232), v63, a0, v57, 0u32, v126);
							v253 = ceq_r(v251, splat(4294967295u32 as u32));
							v254 = bic_r(v63, v253);
							v255 = any(&v254);
							if v255 {
								v258 = i544d88d7863fb3a1(cx, fp.wrapping_add(31232), v254, a0, v57, v251, 1u32);
								v260 = bsl_r(v254, (lo::<2, 4>(v258)), splat(4294967295u32 as u32));
								v188 = v260;
								break 'b15;
							} else {
								v188 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v188 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b26: {
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v123, 1, v63, v188);
					v190 = add_r(a4, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v190, 1, v63, v95);
					v194 = v71;
					v195 = bic_r(v63, v194);
					v196 = v107;
					v197 = bic_r(v195, v196);
					v199 = bsl_r(v195, bsl_r(v197, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
					v200 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v202 = ceq_r(v200, splat(1u32 as u32));
					v203 = and_r(v63, v202);
					v204 = bic_r(v203, v194);
					v206 = bsl_r(v203, bsl_r(v204, splat(3u32 as u32), splat(5u32 as u32)), v199);
					v207 = ld_u32(((fp as u64).wrapping_add(8988)) as *const u8, iota(0), 56);
					v209 = ceq_r(v207, splat(2u32 as u32));
					v210 = and_r(v63, v209);
					v211 = bic_r(v210, v194);
					v213 = bsl_r(v210, bsl_r(v211, splat(4u32 as u32), splat(6u32 as u32)), v206);
					v214 = add_r(a4, splat(20u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v214, 1, v63, v213);
					v218 = add_r(a4, splat(24u32 as u32));
					v220 = add64(splat64(a1 as u64), cat_w(v218, R([vdupq_n_u32(0); 2])));
					v221 = bic_r(v63, v196);
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v218, 1, v63, add_r(v70, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32))));
					v225 = add_r(a4, splat(28u32 as u32));
					v227 = add64(splat64(a1 as u64), cat_w(v225, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v225); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v229 = add_r(a4, splat(32u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v229, 1, v63, v73);
					v233 = add_r(a4, splat(36u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v233, 1, v63, a2);
					v237 = add_r(a4, splat(40u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v237, 1, v63, a3);
					v241 = add_r(a4, splat(44u32 as u32));
					stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v241, 1, v63, splat(0u32 as u32));
					v245 = fla((fp as u64).wrapping_add(14592), 4);
					v1559 = (fp as u64).wrapping_add(14592);
					{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v63, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v247 = and_r(v63, v196);
					v248 = any(&v247);
					if v248 {
						v263 = add_r(a4, splat(48u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v263, 1, v247, splat(7u32 as u32));
						v267 = add_r(a4, splat(52u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v267, 1, v247, v121);
						v271 = add_r(a4, splat(56u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v271, 1, v247, v73);
						v275 = add_r(a4, splat(60u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v275, 1, v247, splat(511u32 as u32));
						v279 = add_r(a4, splat(64u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v247, splat(4294967295u32 as u32));
						v283 = add_r(a4, splat(68u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v247, splat(4294967295u32 as u32));
						v287 = add_r(a4, splat(72u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v247, splat(0u32 as u32));
						(v300, v301, v302, v303, v304) = (v247, 0u32, splat(0u32 as u32), v62, splat(0u32 as u32));
						'l25: loop {
							'b35: {
								v305 = any(&v300);
								if v305 {
									v314 = clt_r(splat(v301 as u32), v73);
									v315 = and_r(v300, v314);
									v316 = any(&v315);
									if v316 {
										'b45: {
											v319 = fla((fp as u64).wrapping_add(15872), 8);
											v320 = if29ad6fc437391f0(cx, fp.wrapping_add(23040), v315, splat64(a0 as u64), splat64(a1 as u64), v58, v301, v319);
											v322 = 20u32.wrapping_add(4u32.wrapping_mul(v301));
											v323 = 4u32.wrapping_mul(v322);
											v324 = add_r(a4, splat(v323 as u32));
											v326 = add64(splat64(a1 as u64), cat_w(v324, R([vdupq_n_u32(0); 2])));
											{ let i = words2(v324); stj_u32(v315, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v329 = ceq_r(v320, splat(1u32 as u32));
											v330 = and_r(v315, v329);
											v331 = bic_r(v315, v329);
											v332 = any(&v330);
											if v332 {
												v335 = ld64n((fp as u64).wrapping_add(15872) as u64);
												v336 = i7fa764f0e8e83539(cx, fp.wrapping_add(23040), v330, a1, a4, splat(v322 as u32), v335);
												v338 = cne_r(v336, splat(4294967295u32 as u32));
												v339 = and_r(v330, v338);
												v340 = bic_r(v330, v338);
												v341 = bsl_r(v339, splat(3u32 as u32), v320);
												v344 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v336, splat(1u32 as u32))));
												v347 = ld_u32(base_on(&v339, 0u64.wrapping_add((a1 as u64))), ix_on(v339, v344), 1);
												v348 = bsl_r(v339, v347, splat(0u32 as u32));
												v349 = any(&v340);
												if v349 {
													v370 = bsl_r(v340, splat(((65024u32 | v301.wrapping_shl(16u32 as u32))) as u32), v348);
													(v352, v353) = (v341, v370);
													break 'b45;
												} else {
													(v352, v353) = (v341, v348);
													break 'b45;
												}
											} else {
												(v352, v353) = (v320, splat(0u32 as u32));
												break 'b45;
											}
										}
										'b55: {
											v355 = ceq_r(v352, splat(6u32 as u32));
											v356 = and_r(v331, v355);
											v357 = bic_r(v331, v355);
											v358 = bsl_r(v356, splat(6u32 as u32), v302);
											v359 = orr_r(v303, v356);
											v361 = ceq_r(v352, splat(0u32 as u32));
											v362 = and_r(v357, v361);
											v363 = bsl_r(v362, splat(8u32 as u32), v358);
											v364 = orr_r(v359, v362);
											v365 = bic_r(v315, v364);
											v366 = any(&v365);
											if v366 {
												v373 = ceq_r(v352, splat(4u32 as u32));
												v376 = orr_r(v373, ceq_r(v352, splat(5u32 as u32)));
												v377 = and_r(v365, v376);
												v380 = bsl_r(v377, orr_r(v304, splat(1u32.wrapping_shl(v301 as u32) as u32)), v304);
												{ let i = words2(v324); stj_u32(v365, v352, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v383 = 4u32.wrapping_mul(v322.wrapping_add(1u32));
												v384 = add_r(a4, splat(v383 as u32));
												{ let i = words2(v384); stj_u32(v365, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v389 = 4u32.wrapping_mul(v322.wrapping_add(2u32));
												v390 = add_r(a4, splat(v389 as u32));
												v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 2])));
												v393 = ld64n((fp as u64).wrapping_add(15872) as u64);
												{ let i = words2(v390); stj_u32(v365, (lo::<2, 4>(v393)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v397 = 4u32.wrapping_mul(v322.wrapping_add(3u32));
												v398 = add_r(a4, splat(v397 as u32));
												v400 = add64(splat64(a1 as u64), cat_w(v398, R([vdupq_n_u32(0); 2])));
												v401 = ld64n((fp as u64).wrapping_add(15872) as u64);
												{ let i = words2(v398); stj_u32(v365, (lo::<2, 4>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v408 = v380;
												break 'b55;
											} else {
												v408 = v304;
												break 'b55;
											}
										}
										if v366 {
											v410 = v301.wrapping_add(1u32);
											(v300, v301, v302, v303, v304) = (v365, v410, v363, v364, v408);
											continue 'l25;
										} else {
											(v307, v308, v309) = (v364, v408, v363);
											break 'b35;
										}
									} else {
										(v307, v308, v309) = (v303, v304, v302);
										break 'b35;
									}
								} else {
									(v307, v308, v309) = (v303, v304, v302);
									break 'b35;
								}
							}
							v310 = bic_r(v247, v307);
							v311 = any(&v310);
							if v311 {
								v413 = add_r(a4, splat(76u32 as u32));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v413, 1, v310, v308);
								v420 = bsl_r(v310, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v73))), splat(12u32 as u32));
								{ let v = splat(1u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v310, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v422 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v293, v294, v295, v296) = (v307, v420, v309, v422);
								break 'b26;
							} else {
								(v293, v294, v295, v296) = (v307, splat(12u32 as u32), v309, splat(if true { u32::MAX } else { 0 }));
								break 'b26;
							}
						}
					} else {
						(v293, v294, v295, v296) = (v62, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b26;
					}
				}
				v297 = bic_r(v63, v293);
				v298 = any(&v297);
				if v298 {
					(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v297, 0u32, splat64(0u64 as u64), v294, v293, v295, splat(v37 as u32), splat(v37 as u32), v296);
					'l36: loop {
						'b48: {
							v436 = any(&v427);
							if v436 {
								v445 = clt_r(splat(v428 as u32), v70);
								v446 = and_r(v427, v445);
								v447 = any(&v446);
								if v447 {
									'b56: {
										v450 = (v428 == 0u32);
										if v450 {
											v454 = bsl_r(v446, cne_r(v95, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
											v457 = v454;
											break 'b56;
										} else {
											v457 = splat(if v450 { u32::MAX } else { 0 });
											break 'b56;
										}
									}
									'b66: {
										v458 = v457;
										v459 = and_r(v446, v458);
										v460 = bic_r(v446, v458);
										v461 = bsl_r(v459, v95, splat(4294967295u32 as u32));
										v462 = any(&v460);
										if v462 {
											'b69: {
												v464 = (v428 > 0u32);
												if v464 {
													v491 = splat(if v464 { u32::MAX } else { 0 });
													break 'b69;
												} else {
													v489 = bsl_r(v460, cne_r(v95, splat(4294967295u32 as u32)), splat(if v464 { u32::MAX } else { 0 }));
													v491 = v489;
													break 'b69;
												}
											}
											v492 = orr_r(v491, v107);
											(v494, v495, v496) = (v460, 0u32, v461);
											'l73: loop {
												'b86: {
													v497 = any(&v494);
													if v497 {
														v506 = clt_r(splat(v495 as u32), v70);
														v510 = and_r(and_r(v506, ceq_r(v496, splat(4294967295u32 as u32))), v492);
														v511 = and_r(v494, v510);
														v512 = any(&v511);
														if v512 {
															'b99: {
																v515 = fla((fp as u64).wrapping_add(30208), 56);
																cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v511, 56);
																v517 = cne_r(a7, splat(4294967295u32 as u32));
																v520 = and_r(v517, splat(if ((v495 < 64u32)) { u32::MAX } else { 0 }));
																v521 = and_r(v511, v520);
																v522 = bic_r(v511, v520);
																v523 = 4u32.wrapping_mul(v495);
																v524 = add_r(a7, splat(v523 as u32));
																v527 = ld_u32(base_on(&v521, 0u64.wrapping_add((a5 as u64))), ix_on(v521, v524), 1);
																v528 = any(&v522);
																if v528 {
																	v531 = i2aa59f795989e6e0(cx, fp.wrapping_add(33280), v522, splat64(a0 as u64), splat64(a1 as u64), v515, splat(v495 as u32));
																	v532 = bsl_r(v522, v531, v527);
																	v535 = v532;
																	break 'b99;
																} else {
																	v535 = v527;
																	break 'b99;
																}
															}
															'b114: {
																v536 = (v495 as u64);
																v539 = eq64(and_r(shr64(v429, (v536 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v540 = v539;
																v541 = and_r(v511, v540);
																v542 = any(&v541);
																if v542 {
																	v544 = i38dde3f8f81474bf(cx, fp.wrapping_add(23040), v541, splat64(a0 as u64), splat64(a1 as u64), v58, a4, v430, splat64(a5 as u64), a7, v495, v535, v71, v107, v72);
																	v545 = bsl_r(v541, v544, v539);
																	v548 = v545;
																	break 'b114;
																} else {
																	v548 = v539;
																	break 'b114;
																}
															}
															v549 = v548;
															v550 = and_r(v511, v549);
															v551 = bsl_r(v550, splat(v495 as u32), v496);
															v552 = bic_r(v511, v431);
															v553 = any(&v552);
															if v553 {
																v555 = v495.wrapping_add(1u32);
																(v494, v495, v496) = (v552, v555, v551);
																continue 'l73;
															} else {
																v499 = v551;
																break 'b86;
															}
														} else {
															v499 = v496;
															break 'b86;
														}
													} else {
														v499 = v496;
														break 'b86;
													}
												}
												v500 = bic_r(v460, v431);
												v502 = ceq_r(v499, splat(4294967295u32 as u32));
												v503 = and_r(v500, v502);
												v504 = any(&v503);
												if v504 {
													(v560, v561, v562) = (v503, 0u32, v499);
													'l100: loop {
														'b117: {
															v563 = any(&v560);
															if v563 {
																v568 = clt_r(splat(v561 as u32), v70);
																v571 = and_r(v568, ceq_r(v562, splat(4294967295u32 as u32)));
																v572 = and_r(v560, v571);
																v573 = any(&v572);
																if v573 {
																	'b128: {
																		v576 = (v561 as u64);
																		v579 = eq64(and_r(shr64(v429, (v576 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v580 = v579;
																		v581 = and_r(v572, v580);
																		v582 = any(&v581);
																		if v582 {
																			v585 = ibc4b6fce0a2d989e(cx, fp.wrapping_add(23040), v581, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, splat(v561 as u32), v429, a4, v430);
																			v587 = bsl_r(v581, ceq_r(v585, R([vdupq_n_u32(0); 2])), v579);
																			v590 = v587;
																			break 'b128;
																		} else {
																			v590 = v579;
																			break 'b128;
																		}
																	}
																	v591 = v590;
																	v592 = and_r(v572, v591);
																	v593 = bsl_r(v592, splat(v561 as u32), v562);
																	v594 = bic_r(v572, v431);
																	v595 = any(&v594);
																	if v595 {
																		v597 = v561.wrapping_add(1u32);
																		(v560, v561, v562) = (v594, v597, v593);
																		continue 'l100;
																	} else {
																		v565 = v593;
																		break 'b117;
																	}
																} else {
																	v565 = v562;
																	break 'b117;
																}
															} else {
																v565 = v562;
																break 'b117;
															}
														}
														v566 = bic_r(v503, v431);
														(v600, v601, v602) = (v566, 0u32, v565);
														'l125: loop {
															'b138: {
																v603 = any(&v600);
																if v603 {
																	v607 = clt_r(splat(v601 as u32), v70);
																	v610 = and_r(v607, ceq_r(v602, splat(4294967295u32 as u32)));
																	v611 = and_r(v600, v610);
																	v612 = any(&v611);
																	if v612 {
																		v615 = (v601 as u64);
																		v619 = eq64(and_r(shr64(v429, (v615 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																		v620 = and_r(v611, v619);
																		v621 = bsl_r(v620, splat(v601 as u32), v602);
																		v622 = bic_r(v611, v431);
																		v623 = any(&v622);
																		if v623 {
																			v626 = v601.wrapping_add(1u32);
																			(v600, v601, v602) = (v622, v626, v621);
																			continue 'l125;
																		} else {
																			v605 = v621;
																			break 'b138;
																		}
																	} else {
																		v605 = v602;
																		break 'b138;
																	}
																} else {
																	v605 = v602;
																	break 'b138;
																}
															}
															'b152: {
																if a8 {
																	v629 = i4382a1a1c20ee321(cx, fp.wrapping_add(23040), v566, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v605);
																	v630 = bsl_r(v566, v629, splat(if a8 { u32::MAX } else { 0 }));
																	v633 = v630;
																	break 'b152;
																} else {
																	v633 = splat(if a8 { u32::MAX } else { 0 });
																	break 'b152;
																}
															}
															v634 = v633;
															v635 = and_r(v566, v634);
															v636 = any(&v635);
															if v636 {
																(v640, v641, v642) = (v635, 0u32, splat(4294967295u32 as u32));
																'l161: loop {
																	'b172: {
																		v643 = any(&v640);
																		if v643 {
																			'b179: {
																				v652 = (v641 < 64u32);
																				if v652 {
																					v656 = bsl_r(v640, ceq_r(v642, splat(4294967295u32 as u32)), splat(if v652 { u32::MAX } else { 0 }));
																					v659 = v656;
																					break 'b179;
																				} else {
																					v659 = splat(if v652 { u32::MAX } else { 0 });
																					break 'b179;
																				}
																			}
																			v660 = v659;
																			v661 = and_r(v640, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b204: {
																					v664 = add_r(a6, splat(v641 as u32));
																					v667 = ld_u8((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v661, v664), 1);
																					v668 = v667;
																					v669 = clt_r(v668, v70);
																					v674 = and_r(v669, eq64(and_r(shrv64(v429, and_r(lo::<2, 4>(cat_w(v667, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v675 = v674;
																					v676 = and_r(v661, v675);
																					v677 = any(&v676);
																					if v677 {
																						v680 = i4382a1a1c20ee321(cx, fp.wrapping_add(23040), v676, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v668);
																						v681 = bsl_r(v676, v680, v674);
																						v684 = v681;
																						break 'b204;
																					} else {
																						v684 = v674;
																						break 'b204;
																					}
																				}
																				'b217: {
																					v685 = v684;
																					v686 = and_r(v661, v685);
																					v687 = any(&v686);
																					if v687 {
																						v689 = ibc4b6fce0a2d989e(cx, fp.wrapping_add(23040), v686, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v668, v429, a4, v430);
																						v691 = bsl_r(v686, ceq_r(v689, R([vdupq_n_u32(0); 2])), v684);
																						v694 = v691;
																						break 'b217;
																					} else {
																						v694 = v684;
																						break 'b217;
																					}
																				}
																				v695 = v694;
																				v696 = and_r(v661, v695);
																				v697 = bsl_r(v696, v668, v642);
																				v698 = bic_r(v661, v431);
																				v699 = any(&v698);
																				if v699 {
																					v701 = v641.wrapping_add(1u32);
																					(v640, v641, v642) = (v698, v701, v697);
																					continue 'l161;
																				} else {
																					v645 = v697;
																					break 'b172;
																				}
																			} else {
																				v645 = v642;
																				break 'b172;
																			}
																		} else {
																			v645 = v642;
																			break 'b172;
																		}
																	}
																	v646 = bic_r(v635, v431);
																	v648 = cne_r(v645, splat(4294967295u32 as u32));
																	v649 = and_r(v646, v648);
																	v650 = bsl_r(v649, v645, v605);
																	v467 = v650;
																	break 'b66;
																}
															} else {
																v467 = v605;
																break 'b66;
															}
														}
													}
												} else {
													v467 = v499;
													break 'b66;
												}
											}
										} else {
											v467 = v461;
											break 'b66;
										}
									}
									'b74: {
										v471 = bsl_w(v446, orr_r(v429, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v467, R([vdupq_n_u32(0); 2]))), splat(63)))), v429);
										v472 = fla((fp as u64).wrapping_add(30208), 56);
										cpyb((fp as u64).wrapping_add(30208), (fp as u64).wrapping_add(8960), &v446, 56);
										v474 = cne_r(a7, splat(4294967295u32 as u32));
										v477 = and_r(v474, clt_r(v467, splat(64u32 as u32)));
										v478 = and_r(v446, v477);
										v479 = bic_r(v446, v477);
										v481 = add_r(a7, mul_r(splat(4u32 as u32), v467));
										v484 = ld_u32(base_on(&v478, 0u64.wrapping_add((a5 as u64))), ix_on(v478, v481), 1);
										v485 = any(&v479);
										if v485 {
											v704 = i2aa59f795989e6e0(cx, fp.wrapping_add(33280), v479, splat64(a0 as u64), splat64(a1 as u64), v472, v467);
											v705 = bsl_r(v479, v704, v484);
											v708 = v705;
											break 'b74;
										} else {
											v708 = v484;
											break 'b74;
										}
									}
									'b87: {
										v709 = fla((fp as u64).wrapping_add(16128), 4);
										v1557 = (fp as u64).wrapping_add(16128);
										v710 = fla((fp as u64).wrapping_add(16384), 4);
										v1558 = (fp as u64).wrapping_add(16384);
										i4854460fa09e09e2(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, v708, v1557, v1558);
										v712 = ic19d17754d1e37cb(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v713 = i2ff96868649993f9(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v714 = i0c870e147a404cfe(cx, fp.wrapping_add(23040), v446, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708);
										v716 = eq64(v712, splat64(v83 as u64));
										v717 = and_r(v446, v716);
										v718 = any(&v717);
										if v718 {
											v720 = fla((fp as u64).wrapping_add(17408), 4);
											v1560 = (fp as u64).wrapping_add(17408);
											{ let v = v430; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v717, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
											v722 = id8c65aefa01eb2d9(cx, fp.wrapping_add(23040), v717, splat64(a0 as u64), splat64(a1 as u64), v58, a4, v430, splat64(a5 as u64), a7, v467, v708, v1559, v1560);
											v724 = cne_r(v722, splat(0u32 as u32));
											v725 = and_r(v717, v724);
											v726 = bsl_r(v725, v722, v432);
											v727 = orr_r(v431, v725);
											v728 = bic_r(v717, v727);
											v729 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(4 * r))));
											v730 = bsl_r(v728, v729, v430);
											(v733, v734, v735, v736) = (v728, v727, v730, v726);
											break 'b87;
										} else {
											(v733, v734, v735, v736) = (v35, v431, v430, v432);
											break 'b87;
										}
									}
									'b103: {
										v737 = bic_r(v446, v733);
										v738 = bic_r(v737, v734);
										v739 = any(&v738);
										if v739 {
											'b110: {
												if v450 {
													v753 = bsl_r(v738, cne_r(v95, splat(4294967295u32 as u32)), splat(if v450 { u32::MAX } else { 0 }));
													v756 = v753;
													break 'b110;
												} else {
													v756 = splat(if v450 { u32::MAX } else { 0 });
													break 'b110;
												}
											}
											v757 = ceq_r(v95, splat(4294967295u32 as u32));
											v758 = eq64(v712, splat64(v77 as u64));
											v760 = orr_r(v757, v758);
											v761 = bic_r(v738, v760);
											v762 = v756;
											v763 = bic_r(v761, v762);
											v765 = clt_r(v467, v95);
											v766 = bic_r(v763, v765);
											v769 = bsl_r(v761, bsl_r(v763, bsl_r(v766, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v771, v772, v773, v774, v775, v776, v777) = (v738, 0u32, v736, v734, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v434);
											'l118: loop {
												'b133: {
													v778 = any(&v771);
													if v778 {
														v789 = clt_r(splat(v772 as u32), v714);
														v790 = and_r(v771, v789);
														v791 = any(&v790);
														if v791 {
															'b149: {
																v794 = fla((fp as u64).wrapping_add(18688), 8);
																v795 = i8fa1c5dbc107a694(cx, fp.wrapping_add(23040), v790, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, splat(v772 as u32), v794);
																v796 = ceq_r(v795, splat(0u32 as u32));
																v799 = orr_r(v796, ceq_r(v795, splat(254u32 as u32)));
																v800 = and_r(v790, v799);
																v801 = bsl_r(v800, splat(8u32 as u32), v773);
																v802 = orr_r(v774, v800);
																v803 = bic_r(v790, v802);
																v804 = any(&v803);
																if v804 {
																	'b153: {
																		v807 = ceq_r(v795, splat(1u32 as u32));
																		v808 = v807;
																		v809 = and_r(v803, v808);
																		v810 = any(&v809);
																		if v810 {
																			v816 = ld64n((fp as u64).wrapping_add(18688) as u64);
																			v817 = i7fa764f0e8e83539(cx, fp.wrapping_add(23040), v809, a1, a4, v735, v816);
																			v819 = bsl_r(v809, ceq_r(v817, splat(4294967295u32 as u32)), v807);
																			v822 = v819;
																			break 'b153;
																		} else {
																			v822 = v807;
																			break 'b153;
																		}
																	}
																	v823 = v822;
																	v824 = and_r(v803, v823);
																	v825 = bsl_r(v824, splat(if true { u32::MAX } else { 0 }), v775);
																	v827 = ceq_r(v795, splat(6u32 as u32));
																	v828 = and_r(v803, v827);
																	v829 = bsl_r(v828, splat(if true { u32::MAX } else { 0 }), v776);
																	(v813, v814) = (v825, v829);
																	break 'b149;
																} else {
																	(v813, v814) = (v775, v776);
																	break 'b149;
																}
															}
															if v804 {
																v831 = v772.wrapping_add(1u32);
																(v771, v772, v773, v774, v775, v776, v777) = (v803, v831, v801, v802, v813, v814, v795);
																continue 'l118;
															} else {
																(v780, v781, v782, v783, v784) = (v802, v801, v813, v814, v795);
																break 'b133;
															}
														} else {
															(v780, v781, v782, v783, v784) = (v774, v773, v775, v776, v777);
															break 'b133;
														}
													} else {
														(v780, v781, v782, v783, v784) = (v774, v773, v775, v776, v777);
														break 'b133;
													}
												}
												v785 = bic_r(v738, v780);
												v786 = any(&v785);
												if v786 {
													'b156: {
														v834 = v758;
														v835 = bic_r(v785, v834);
														v836 = any(&v835);
														if v836 {
															v839 = i5b99a8197d686f2a(cx, fp.wrapping_add(23040), v835, a1, v713, v714);
															v840 = bsl_r(v835, v839, splat(4294967295u32 as u32));
															v843 = v840;
															break 'b156;
														} else {
															v843 = splat(4294967295u32 as u32);
															break 'b156;
														}
													}
													'b163: {
														v844 = and_r(v785, v834);
														v845 = any(&v844);
														if v845 {
															(v854, v855, v856) = (v844, 0u32, splat(4294967295u32 as u32));
															'l162: loop {
																'b175: {
																	v857 = any(&v854);
																	if v857 {
																		'b180: {
																			v878 = (v855 < 6u32);
																			if v878 {
																				v882 = bsl_r(v854, ceq_r(v856, splat(4294967295u32 as u32)), splat(if v878 { u32::MAX } else { 0 }));
																				v885 = v882;
																				break 'b180;
																			} else {
																				v885 = splat(if v878 { u32::MAX } else { 0 });
																				break 'b180;
																			}
																		}
																		v886 = v885;
																		v887 = and_r(v854, v886);
																		v888 = any(&v887);
																		if v888 {
																			'b205: {
																				v894 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v855))) as u64)));
																				v895 = (((v894 as u64)) as *const u32).read_unaligned();
																				v897 = (((v895 as i64)) != (0i64 as i64));
																				if v897 {
																					v900 = (((v894 as u64)) as *const u32).read_unaligned();
																					v903 = bsl_r(v887, eq64(splat64(((v900 as i64)) as u64), v713), splat(if v897 { u32::MAX } else { 0 }));
																					v906 = v903;
																					break 'b205;
																				} else {
																					v906 = splat(if v897 { u32::MAX } else { 0 });
																					break 'b205;
																				}
																			}
																			v907 = v906;
																			v908 = and_r(v887, v907);
																			v909 = bsl_r(v908, splat(v855 as u32), v856);
																			v910 = bic_r(v887, v780);
																			v911 = any(&v910);
																			if v911 {
																				v913 = v855.wrapping_add(1u32);
																				(v854, v855, v856) = (v910, v913, v909);
																				continue 'l162;
																			} else {
																				v859 = v909;
																				break 'b175;
																			}
																		} else {
																			v859 = v856;
																			break 'b175;
																		}
																	} else {
																		v859 = v856;
																		break 'b175;
																	}
																}
																v860 = bic_r(v844, v780);
																v862 = ceq_r(v859, splat(4294967295u32 as u32));
																v863 = and_r(v860, v862);
																v864 = bsl_r(v863, splat(7u32 as u32), v781);
																v865 = orr_r(v780, v863);
																v866 = bic_r(v860, v733);
																v867 = bic_r(v866, v865);
																v869 = orr_r(v782, v783);
																v870 = and_r(v867, v869);
																v871 = bsl_r(v870, splat(5u32 as u32), v864);
																v872 = orr_r(v865, v870);
																v873 = bic_r(v867, v733);
																v874 = bic_r(v873, v872);
																v875 = bsl_r(v874, splat(5u32 as u32), v433);
																v876 = bsl_r(v874, v859, v784);
																(v849, v850, v851, v852) = (v871, v872, v875, v876);
																break 'b163;
															}
														} else {
															(v849, v850, v851, v852) = (v781, v780, v433, v784);
															break 'b163;
														}
													}
													'b178: {
														if v836 {
															v917 = eq64(v712, splat64(v80 as u64));
															v918 = and_r(v835, v917);
															v919 = bic_r(v835, v917);
															v922 = and_r(ceq_r(v756, R([vdupq_n_u32(0); 2])), v782);
															v923 = and_r(v918, v922);
															v924 = bsl_r(v923, splat(4u32 as u32), v849);
															v925 = orr_r(v850, v923);
															v926 = bic_r(v918, v733);
															v927 = bic_r(v926, v925);
															v928 = bic_r(v927, v762);
															v930 = bsl_r(v927, bsl_r(v928, splat(4u32 as u32), splat(1u32 as u32)), v851);
															v932 = ceq_r(v843, splat(4294967295u32 as u32));
															v933 = bic_r(v927, v932);
															v935 = bsl_r(v927, bsl_r(v933, v843, splat(255u32 as u32)), v852);
															v936 = bsl_r(v927, splat(1u32 as u32), splat(0u32 as u32));
															v937 = any(&v919);
															if v937 {
																'b191: {
																	v949 = and_r(v783, v99);
																	v952 = orr_r(v782, and_r(v949, ceq_r(v107, R([vdupq_n_u32(0); 2]))));
																	v953 = v952;
																	v954 = bic_r(v919, v953);
																	v955 = any(&v954);
																	if v955 {
																		'b200: {
																			v958 = v99;
																			v959 = and_r(v954, v958);
																			v960 = any(&v959);
																			if v960 {
																				'b206: {
																					v977 = eq64(v713, v72);
																					v978 = v977;
																					v979 = bic_r(v959, v978);
																					v980 = any(&v979);
																					if v980 {
																						v986 = i01af50a9a839d73f(cx, fp.wrapping_add(23040), v979, splat64(a0 as u64), splat64(a5 as u64), a7, v467, v713);
																						v987 = bsl_r(v979, v986, v977);
																						v990 = v987;
																						break 'b206;
																					} else {
																						v990 = v977;
																						break 'b206;
																					}
																				}
																				v991 = bsl_r(v959, v990, v99);
																				v983 = v991;
																				break 'b200;
																			} else {
																				v983 = v99;
																				break 'b200;
																			}
																		}
																		v984 = bsl_r(v954, v983, v952);
																		v963 = v984;
																		break 'b191;
																	} else {
																		v963 = v952;
																		break 'b191;
																	}
																}
																v966 = orr_r(v756, and_r(v963, v435));
																v967 = bic_r(v919, v966);
																v968 = v963;
																v969 = bic_r(v967, v968);
																v972 = bsl_r(v919, bsl_r(v967, bsl_r(v969, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v930);
																v973 = bic_r(v919, v932);
																v975 = bsl_r(v919, bsl_r(v973, v843, splat(255u32 as u32)), v935);
																(v940, v941, v942, v943, v944) = (v925, v972, v975, v936, v924);
																break 'b178;
															} else {
																(v940, v941, v942, v943, v944) = (v925, v930, v935, v936, v924);
																break 'b178;
															}
														} else {
															(v940, v941, v942, v943, v944) = (v850, v851, v852, splat(0u32 as u32), v849);
															break 'b178;
														}
													}
													v945 = bic_r(v785, v733);
													v946 = bic_r(v945, v940);
													v947 = any(&v946);
													if v947 {
														'b203: {
															v993 = ceq_r(v941, splat(1u32 as u32));
															v996 = orr_r(v993, ceq_r(v941, splat(2u32 as u32)));
															v997 = and_r(v946, v996);
															v998 = any(&v997);
															if v998 {
																'b207: {
																	v1002 = ceq_r(v843, splat(4294967295u32 as u32));
																	v1003 = bic_r(v997, v1002);
																	v1004 = any(&v1003);
																	if v1004 {
																		v1016 = ceq_r(v843, splat(2u32 as u32));
																		v1017 = bic_r(v1003, v1016);
																		v1019 = ceq_r(v843, splat(3u32 as u32));
																		v1020 = bic_r(v1017, v1019);
																		v1022 = ceq_r(v843, splat(6u32 as u32));
																		v1023 = bic_r(v1020, v1022);
																		v1027 = bsl_r(v1003, bsl_r(v1017, bsl_r(v1020, bsl_r(v1023, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1030 = v1027;
																		break 'b207;
																	} else {
																		v1030 = splat(4294967295u32 as u32);
																		break 'b207;
																	}
																}
																'b220: {
																	v1032 = cne_r(v1030, splat(4294967295u32 as u32));
																	v1033 = and_r(v997, v1032);
																	v1034 = any(&v1033);
																	if v1034 {
																		v1036 = fla((fp as u64).wrapping_add(20480), 8);
																		v1037 = i8fa1c5dbc107a694(cx, fp.wrapping_add(23040), v1033, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, v1030, v1036);
																		v1039 = ceq_r(v1037, splat(1u32 as u32));
																		v1040 = and_r(v1033, v1039);
																		v1041 = any(&v1040);
																		if v1041 {
																			v1051 = ld64n((fp as u64).wrapping_add(20480) as u64);
																			v1052 = i7fa764f0e8e83539(cx, fp.wrapping_add(23040), v1040, a1, a4, v735, v1051);
																			v1054 = cne_r(v1052, splat(4294967295u32 as u32));
																			v1055 = and_r(v1040, v1054);
																			v1056 = any(&v1055);
																			if v1056 {
																				'b236: {
																					v1061 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1052, splat(1u32 as u32))));
																					v1064 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1055, v1061), 1);
																					v1066 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1064.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1067 = clt_r(v1066, splat(6u32 as u32));
																					v1068 = v1067;
																					v1069 = and_r(v1055, v1068);
																					v1070 = any(&v1069);
																					if v1070 {
																						v1074 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1064.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1076 = ceq_r(v1066, splat(2u32 as u32));
																						v1077 = bic_r(v1069, v1076);
																						v1079 = ceq_r(v1066, splat(3u32 as u32));
																						v1080 = bic_r(v1077, v1079);
																						v1082 = ceq_r(v1066, splat(6u32 as u32));
																						v1083 = bic_r(v1080, v1082);
																						v1088 = bsl_r(v1069, ceq_r(v1074, bsl_r(v1077, bsl_r(v1080, bsl_r(v1083, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1067);
																						v1091 = v1088;
																						break 'b236;
																					} else {
																						v1091 = v1067;
																						break 'b236;
																					}
																				}
																				v1092 = v1091;
																				v1093 = and_r(v1055, v1092);
																				v1094 = bsl_r(v1093, v1064, splat(4294967295u32 as u32));
																				v1044 = v1094;
																				break 'b220;
																			} else {
																				v1044 = splat(4294967295u32 as u32);
																				break 'b220;
																			}
																		} else {
																			v1044 = splat(4294967295u32 as u32);
																			break 'b220;
																		}
																	} else {
																		v1044 = splat(4294967295u32 as u32);
																		break 'b220;
																	}
																}
																'b232: {
																	v1046 = cne_r(v1044, splat(4294967295u32 as u32));
																	v1047 = and_r(v997, v1046);
																	v1048 = bic_r(v997, v1046);
																	v1049 = any(&v1047);
																	if v1049 {
																		v1097 = bsl_r(v1047, and_r(v1044, splat(255u32 as u32)), splat(255u32 as u32));
																		v1100 = v1097;
																		break 'b232;
																	} else {
																		v1100 = splat(255u32 as u32);
																		break 'b232;
																	}
																}
																v1105 = orr_r(ceq_r(and_r(v71, ceq_r(v843, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v756);
																v1106 = and_r(v1048, v1105);
																v1107 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r))));
																v1108 = bsl_r(v1106, v1107, splat(4294967295u32 as u32));
																v1109 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r))));
																v1110 = bsl_r(v1106, v1109, v1100);
																v1111 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r))));
																{ let v = add_r(v1111, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																(v1007, v1008) = (v1108, v1110);
																break 'b203;
															} else {
																(v1007, v1008) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b203;
															}
														}
														'b216: {
															v1009 = ie88e4af6db9b90c3(cx, fp.wrapping_add(23040), v946, splat64(a0 as u64), splat64(a1 as u64), v58, v708);
															v1011 = ceq_r(v1009, splat(4294967295u32 as u32));
															v1012 = bic_r(v946, v1011);
															v1013 = any(&v1012);
															if v1013 {
																v1115 = add_r(v1009, splat(12u32 as u32));
																v1118 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1012, v1115), 1);
																v1119 = bsl_r(v1012, v1118, splat(0u32 as u32));
																v1122 = v1119;
																break 'b216;
															} else {
																v1122 = splat(0u32 as u32);
																break 'b216;
															}
														}
														v1123 = i7e8ba81dc8ba1982(cx, fp.wrapping_add(23040), v946, splat64(a0 as u64), splat64(a1 as u64), v58, v708);
														v1125 = add_r(a4, mul_r(splat(4u32 as u32), v735));
														{ let i = words2(v1125); stj_u32(v946, v941, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1131 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(1u32 as u32))));
														v1133 = add64(splat64(a1 as u64), cat_w(v1131, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v1131); stj_u32(v946, (lo::<2, 4>(v713)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1138 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(2u32 as u32))));
														{ let i = words2(v1138); stj_u32(v946, v714, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1144 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(4u32 as u32))));
														v1146 = add64(splat64(a1 as u64), cat_w(v1144, R([vdupq_n_u32(0); 2])));
														v1147 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														{ let i = words2(v1144); stj_u32(v946, (lo::<2, 4>(v1147)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1152 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(5u32 as u32))));
														v1154 = add64(splat64(a1 as u64), cat_w(v1152, R([vdupq_n_u32(0); 2])));
														v1155 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
														{ let i = words2(v1152); stj_u32(v946, (lo::<2, 4>(v1155)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1160 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(6u32 as u32))));
														{ let i = words2(v1160); stj_u32(v946, v1007, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1165, v1166, v1167) = (v946, 0u32, splat(0u32 as u32));
														'l221: loop {
															'b235: {
																v1168 = any(&v1165);
																if v1168 {
																	v1208 = clt_r(splat(v1166 as u32), v714);
																	v1209 = and_r(v1165, v1208);
																	v1210 = any(&v1209);
																	if v1210 {
																		'b241: {
																			v1213 = fla((fp as u64).wrapping_add(21248), 8);
																			v1214 = i8fa1c5dbc107a694(cx, fp.wrapping_add(23040), v1209, splat64(a0 as u64), splat64(a1 as u64), v58, splat64(a5 as u64), a7, v467, v708, splat(v1166 as u32), v1213);
																			v1216 = ceq_r(v1214, splat(254u32 as u32));
																			v1217 = and_r(v1209, v1216);
																			v1218 = bsl_r(v1217, splat(0u32 as u32), v1214);
																			v1219 = add_r(v735, splat(8u32 as u32));
																			v1221 = add_r(v1219, splat(4u32.wrapping_mul(v1166) as u32));
																			v1223 = add_r(a4, mul_r(splat(4u32 as u32), v1221));
																			v1225 = add64(splat64(a1 as u64), cat_w(v1223, R([vdupq_n_u32(0); 2])));
																			{ let i = words2(v1223); stj_u32(v1209, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1228 = ceq_r(v1218, splat(1u32 as u32));
																			v1229 = and_r(v1209, v1228);
																			v1230 = any(&v1229);
																			if v1230 {
																				v1233 = ld64n((fp as u64).wrapping_add(21248) as u64);
																				v1234 = i7fa764f0e8e83539(cx, fp.wrapping_add(23040), v1229, a1, a4, v1221, v1233);
																				v1235 = cne_r(v1234, splat(4294967295u32 as u32));
																				v1238 = and_r(v1235, cge_r(v1234, v735));
																				v1239 = and_r(v1229, v1238);
																				v1240 = bic_r(v1229, v1238);
																				v1241 = bsl_r(v1239, splat(3u32 as u32), v1218);
																				v1244 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1234, splat(1u32 as u32))));
																				v1246 = add64(splat64(a1 as u64), cat_w(v1244, R([vdupq_n_u32(0); 2])));
																				v1247 = ld_u32(base_on(&v1239, 0u64.wrapping_add((a1 as u64))), ix_on(v1239, v1244), 1);
																				v1248 = bsl_r(v1239, v1247, splat(0u32 as u32));
																				v1249 = any(&v1240);
																				if v1249 {
																					v1292 = v1235;
																					v1293 = and_r(v1240, v1292);
																					v1294 = bic_r(v1240, v1292);
																					v1295 = bsl_r(v1293, splat(2u32 as u32), v1241);
																					v1296 = ld_u32(base_on(&v1293, 0u64.wrapping_add((a1 as u64))), ix_on(v1293, v1244), 1);
																					v1297 = bsl_r(v1293, v1296, v1248);
																					v1298 = any(&v1294);
																					if v1298 {
																						'b248: {
																							v1302 = and_r(v71, cne_r(v843, splat(4294967295u32 as u32)));
																							v1305 = and_r(v1302, splat(if ((v1166 == 0u32)) { u32::MAX } else { 0 }));
																							v1306 = and_r(v1294, v1305);
																							v1307 = bic_r(v1294, v1305);
																							v1308 = any(&v1306);
																							if v1308 {
																								v1311 = bsl_r(v1306, splat(65535u32 as u32), v1297);
																								v1314 = v1311;
																								break 'b248;
																							} else {
																								v1314 = v1297;
																								break 'b248;
																							}
																						}
																						v1315 = any(&v1307);
																						if v1315 {
																							v1318 = ceq_r(v843, splat(4294967295u32 as u32));
																							v1319 = bic_r(v1307, v1318);
																							v1322 = orr_r(v1008, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1319, v843, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1325 = bsl_r(v1307, orr_r(v1322, splat(v1166.wrapping_shl(16u32 as u32) as u32)), v1314);
																							(v1252, v1253) = (v1295, v1325);
																							break 'b241;
																						} else {
																							(v1252, v1253) = (v1295, v1314);
																							break 'b241;
																						}
																					} else {
																						(v1252, v1253) = (v1295, v1297);
																						break 'b241;
																					}
																				} else {
																					(v1252, v1253) = (v1241, v1248);
																					break 'b241;
																				}
																			} else {
																				(v1252, v1253) = (v1218, splat(0u32 as u32));
																				break 'b241;
																			}
																		}
																		v1254 = ceq_r(v1252, splat(2u32 as u32));
																		v1256 = orr_r(v1254, ceq_r(v1252, splat(4u32 as u32)));
																		v1259 = orr_r(v1256, ceq_r(v1252, splat(5u32 as u32)));
																		v1260 = and_r(v1209, v1259);
																		v1263 = bsl_r(v1260, orr_r(v1167, splat(1u32.wrapping_shl(v1166 as u32) as u32)), v1167);
																		{ let i = words2(v1223); stj_u32(v1209, v1252, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1267 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(1u32 as u32))));
																		{ let i = words2(v1267); stj_u32(v1209, v1253, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1273 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(2u32 as u32))));
																		v1275 = add64(splat64(a1 as u64), cat_w(v1273, R([vdupq_n_u32(0); 2])));
																		v1276 = ld64n((fp as u64).wrapping_add(21248) as u64);
																		{ let i = words2(v1273); stj_u32(v1209, (lo::<2, 4>(v1276)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1281 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1221, splat(3u32 as u32))));
																		v1283 = add64(splat64(a1 as u64), cat_w(v1281, R([vdupq_n_u32(0); 2])));
																		v1284 = ld64n((fp as u64).wrapping_add(21248) as u64);
																		{ let i = words2(v1281); stj_u32(v1209, (lo::<2, 4>(shr64(v1284, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1289 = bic_r(v1209, v940);
																		v1290 = any(&v1289);
																		if v1290 {
																			v1328 = v1166.wrapping_add(1u32);
																			(v1165, v1166, v1167) = (v1289, v1328, v1263);
																			continue 'l221;
																		} else {
																			v1170 = v1263;
																			break 'b235;
																		}
																	} else {
																		v1170 = v1167;
																		break 'b235;
																	}
																} else {
																	v1170 = v1167;
																	break 'b235;
																}
															}
															v1172 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1122.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
															v1175 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(3u32 as u32))));
															v1177 = add64(splat64(a1 as u64), cat_w(v1175, R([vdupq_n_u32(0); 2])));
															v1179 = orr_r(v942, R(core::array::from_fn(|r| vshlq_u32(v769.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
															v1181 = orr_r(v1179, R(core::array::from_fn(|r| vshlq_u32(v943.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
															v1183 = ceq_r(and_r(v1170, v1172), v1172);
															v1187 = and_r(v1123, orr_r(v1183, ceq_r(v769, splat(2u32 as u32))));
															v1188 = bic_r(v946, v1187);
															{ let i = words2(v1175); stj_u32(v946, orr_r(v1181, bsl_r(v1188, splat(0u32 as u32), splat(536870912u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1194 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v735, splat(7u32 as u32))));
															{ let i = words2(v1194); stj_u32(v946, v1170, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1201 = bsl_r(v946, add_r(v735, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v714))), v735);
															v1203 = ne64(v712, splat64(v77 as u64));
															v1204 = and_r(v946, v1203);
															v1205 = bsl_r(v1204, splat(if false { u32::MAX } else { 0 }), v435);
															(v743, v744, v745, v746, v747, v748) = (v940, v1201, v944, v941, v942, v1205);
															break 'b103;
														}
													} else {
														(v743, v744, v745, v746, v747, v748) = (v940, v735, v944, v941, v942, v435);
														break 'b103;
													}
												} else {
													(v743, v744, v745, v746, v747, v748) = (v780, v735, v781, v433, v784, v435);
													break 'b103;
												}
											}
										} else {
											(v743, v744, v745, v746, v747, v748) = (v734, v735, v736, v433, v434, v435);
											break 'b103;
										}
									}
									v749 = bic_r(v446, v743);
									v750 = any(&v749);
									if v750 {
										v1331 = v428.wrapping_add(1u32);
										(v427, v428, v429, v430, v431, v432, v433, v434, v435) = (v749, v1331, v471, v744, v743, v745, v746, v747, v748);
										continue 'l36;
									} else {
										(v438, v439, v440) = (v743, v744, v745);
										break 'b48;
									}
								} else {
									(v438, v439, v440) = (v431, v430, v432);
									break 'b48;
								}
							} else {
								(v438, v439, v440) = (v431, v430, v432);
								break 'b48;
							}
						}
						v441 = bic_r(v297, v438);
						v442 = any(&v441);
						if v442 {
							'b63: {
								v1334 = and_r(v441, v196);
								v1335 = any(&v1334);
								if v1335 {
									v1339 = add_r(a4, mul_r(splat(4u32 as u32), v439));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1339, 1, v1334, splat(8u32 as u32));
									v1345 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1345, 1, v1334, v121);
									v1351 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1351, 1, v1334, splat(0u32 as u32));
									v1357 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1357, 1, v1334, splat(255u32 as u32));
									v1363 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1363, 1, v1334, splat(4294967295u32 as u32));
									v1369 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1369, 1, v1334, splat(4294967295u32 as u32));
									v1375 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1375, 1, v1334, splat(4294967295u32 as u32));
									v1381 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1381, 1, v1334, splat(0u32 as u32));
									v1385 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r))));
									{ let i = words2(v225); stj_u32(v1334, v1385, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1387 = bsl_r(v1334, splat(0u32 as u32), v440);
									v1388 = orr_r(v438, v1334);
									(v1391, v1392) = (v1388, v1387);
									break 'b63;
								} else {
									(v1391, v1392) = (v438, v440);
									break 'b63;
								}
							}
							v1393 = bic_r(v441, v1391);
							v1394 = any(&v1393);
							if v1394 {
								v1397 = add_r(a4, mul_r(splat(4u32 as u32), v439));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1397, 1, v1393, splat(6u32 as u32));
								v1403 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(1u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1403, 1, v1393, v121);
								v1409 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(2u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1409, 1, v1393, v73);
								v1415 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(3u32 as u32))));
								v1417 = add64(splat64(a1 as u64), cat_w(v1415, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1415, 1, v1393, orr_r(splat(255u32 as u32), v74));
								v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(4u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1422, 1, v1393, splat(4294967295u32 as u32));
								v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(5u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1428, 1, v1393, splat(4294967295u32 as u32));
								v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(6u32 as u32))));
								stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1434, 1, v1393, splat(4294967295u32 as u32));
								(v1440, v1441, v1442, v1443, v1444) = (v1393, 0u32, v1392, v1391, splat(0u32 as u32));
								'l72: loop {
									'b83: {
										v1445 = any(&v1440);
										if v1445 {
											v1454 = clt_r(splat(v1441 as u32), v73);
											v1455 = and_r(v1440, v1454);
											v1456 = any(&v1455);
											if v1456 {
												'b98: {
													v1459 = fla((fp as u64).wrapping_add(15872), 8);
													v1460 = if29ad6fc437391f0(cx, fp.wrapping_add(23040), v1455, splat64(a0 as u64), splat64(a1 as u64), v58, v1441, v1459);
													v1461 = add_r(v439, splat(8u32 as u32));
													v1463 = add_r(v1461, splat(4u32.wrapping_mul(v1441) as u32));
													v1465 = ceq_r(v1460, splat(1u32 as u32));
													v1466 = and_r(v1455, v1465);
													v1467 = bic_r(v1455, v1465);
													v1468 = any(&v1466);
													if v1468 {
														v1471 = ld64n((fp as u64).wrapping_add(15872) as u64);
														v1472 = i7fa764f0e8e83539(cx, fp.wrapping_add(23040), v1466, a1, a4, v439, v1471);
														v1474 = ceq_r(v1472, splat(4294967295u32 as u32));
														v1475 = and_r(v1466, v1474);
														v1476 = bsl_r(v1475, splat(6u32 as u32), v1442);
														v1477 = orr_r(v1443, v1475);
														v1478 = bic_r(v1466, v1477);
														v1479 = bsl_r(v1478, splat(2u32 as u32), v1460);
														v1482 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1472, splat(1u32 as u32))));
														v1485 = ld_u32(base_on(&v1478, 0u64.wrapping_add((a1 as u64))), ix_on(v1478, v1482), 1);
														v1486 = bsl_r(v1478, v1485, splat(0u32 as u32));
														(v1489, v1490, v1491, v1492) = (v1479, v1476, v1477, v1486);
														break 'b98;
													} else {
														(v1489, v1490, v1491, v1492) = (v1460, v1442, v1443, splat(0u32 as u32));
														break 'b98;
													}
												}
												'b113: {
													v1494 = ceq_r(v1489, splat(6u32 as u32));
													v1495 = and_r(v1467, v1494);
													v1496 = bic_r(v1467, v1494);
													v1497 = bsl_r(v1495, splat(6u32 as u32), v1490);
													v1498 = orr_r(v1491, v1495);
													v1500 = ceq_r(v1489, splat(0u32 as u32));
													v1501 = and_r(v1496, v1500);
													v1502 = bsl_r(v1501, splat(8u32 as u32), v1497);
													v1503 = orr_r(v1498, v1501);
													v1504 = bic_r(v1455, v1503);
													v1505 = any(&v1504);
													if v1505 {
														v1509 = bsl_r(v1504, orr_r(v1444, splat(1u32.wrapping_shl(v1441 as u32) as u32)), v1444);
														v1511 = add_r(a4, mul_r(splat(4u32 as u32), v1463));
														{ let i = words2(v1511); stj_u32(v1504, v1489, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1517 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(1u32 as u32))));
														{ let i = words2(v1517); stj_u32(v1504, v1492, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1523 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(2u32 as u32))));
														v1525 = add64(splat64(a1 as u64), cat_w(v1523, R([vdupq_n_u32(0); 2])));
														v1526 = ld64n((fp as u64).wrapping_add(15872) as u64);
														{ let i = words2(v1523); stj_u32(v1504, (lo::<2, 4>(v1526)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1531 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1463, splat(3u32 as u32))));
														v1533 = add64(splat64(a1 as u64), cat_w(v1531, R([vdupq_n_u32(0); 2])));
														v1534 = ld64n((fp as u64).wrapping_add(15872) as u64);
														{ let i = words2(v1531); stj_u32(v1504, (lo::<2, 4>(shr64(v1534, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1541 = v1509;
														break 'b113;
													} else {
														v1541 = v1444;
														break 'b113;
													}
												}
												if v1505 {
													v1543 = v1441.wrapping_add(1u32);
													(v1440, v1441, v1442, v1443, v1444) = (v1504, v1543, v1502, v1503, v1541);
													continue 'l72;
												} else {
													(v1447, v1448, v1449) = (v1503, v1541, v1502);
													break 'b83;
												}
											} else {
												(v1447, v1448, v1449) = (v1443, v1444, v1442);
												break 'b83;
											}
										} else {
											(v1447, v1448, v1449) = (v1443, v1444, v1442);
											break 'b83;
										}
									}
									v1450 = bic_r(v1393, v1447);
									v1451 = any(&v1450);
									if v1451 {
										v1548 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v439, splat(7u32 as u32))));
										stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v1548, 1, v1450, v1448);
										v1552 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(4 * r))));
										{ let i = words2(v225); stj_u32(v1450, v1552, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1554 = bsl_r(v1450, splat(0u32 as u32), v1449);
										v86 = v1554;
										break 'b4;
									} else {
										v86 = v1449;
										break 'b4;
									}
								}
							} else {
								v86 = v1392;
								break 'b4;
							}
						} else {
							v86 = v440;
							break 'b4;
						}
					}
				} else {
					v86 = v295;
					break 'b4;
				}
			}
		} else {
			v86 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v86;
}

/// `k0_nodes`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17fb5f96b73f8571(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = if4d177b29973b08b(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18102139831d2087(cx: Cx) {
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
	i07ef298fc4390f63(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18545920ff5a4c7f(cx: Cx) {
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
	i9f818b9b6aa28f5d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

