//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ec796dfea7bfeb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v152: u32;
	let mut v159: u32;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v189: u32;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v200: u32;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v185: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: u32;
	let mut v211: u64;
	let mut v212: bool;
	let mut v221: u64;
	let mut v222: bool;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v257: u64;
	let mut v258: u32;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: u32;
	let mut v289: u64;
	let mut v294: R<1>;
	let mut v296: u32;
	let mut v302: u64;
	let mut v307: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v309: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(25088), v12);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v12, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v12, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v140 = any(&v136);
							if v140 {
								v146 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v147 = and_r(v136, v146);
								v148 = any(&v147);
								if v148 {
									'b24: {
										v152 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v159 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v152.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v162 = splat(if ((v159.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v163 = and_r(v147, v162);
										v164 = bic_r(v147, v163);
										v165 = bic_r(v164, v117);
										v166 = any(&v165);
										if v166 {
											v169 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v165, v124, v127, v137, v133);
											if v169 {
												v179 = bsl_r(v165, add_r(v138, splat(((v159 & 268435455u32)) as u32)), v138);
												(v172, v173) = (v179, v139);
												break 'b24;
											} else {
												v183 = bsl_r(v165, add_r(v139, splat(((v159 & 268435455u32)) as u32)), v139);
												(v172, v173) = (v138, v183);
												break 'b24;
											}
										} else {
											(v172, v173) = (v138, v139);
											break 'b24;
										}
									}
									v174 = bic_r(v147, v117);
									v175 = any(&v174);
									if v175 {
										v185 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139) = (v174, v185, v172, v173);
										continue 'l12;
									} else {
										(v142, v143) = (v173, v172);
										break 'b17;
									}
								} else {
									(v142, v143) = (v139, v138);
									break 'b17;
								}
							} else {
								(v142, v143) = (v139, v138);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v189 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v189 != 0u32)) {
									v200 = 0u32;
									break 'b29;
								} else {
									v195 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v196 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v195);
									v198 = (((v196.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v200 = v198;
									break 'b29;
								}
							}
							v201 = v76.wrapping_add(28u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v202);
							v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v206 = 4u32.wrapping_mul(v132);
							v211 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v200 as u32), v142))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
							v212 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 4u32, v211);
							if ((!v212)) {
								return ;
							} else {
								if v119 {
									v221 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v206 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
									v222 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 7u32, v221);
									if ((!v222)) {
										return ;
									} else {
										if v119 {
											v229 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v230 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v229);
											i6aa9d44c78d80880(cx, fp.wrapping_add(25088), v118, v124, v127, v230, v129, v133, 5u32);
											v233 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v234 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v233);
											v235 = (((v201 as u64)) as *const u32).read_unaligned();
											v236 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v235);
											v238 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v239 = i3da52405010071fc(cx, fp.wrapping_add(25088), v118, v62, v238);
											(v242, v243, v244, v245) = (v118, 0u32, splat(v205 as u32), splat(v200 as u32));
											'l38: loop {
												'b43: {
													v246 = any(&v242);
													if v246 {
														v252 = splat(if ((v243 < v129)) { u32::MAX } else { 0 });
														v253 = and_r(v242, v252);
														v254 = any(&v253);
														if v254 {
															'b50: {
																v257 = v127.wrapping_add(324u64);
																v258 = (((v257 as u64)) as *const u32).read_unaligned();
																v265 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v258.wrapping_mul(v243).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v268 = splat(if ((v265.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v269 = and_r(v253, v268);
																v270 = bic_r(v253, v269);
																v271 = bic_r(v270, v117);
																v272 = any(&v271);
																if v272 {
																	v275 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v271, v124, v127, v243, v133);
																	if v275 {
																		v283 = (((v257 as u64)) as *const u32).read_unaligned();
																		v289 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v283.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v289 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v244))[last(&v271)] as u32));
																		v294 = bsl_r(v271, add_r(v244, splat(((v265 & 268435455u32)) as u32)), v244);
																		(v278, v279) = (v294, v245);
																		break 'b50;
																	} else {
																		v296 = (((v257 as u64)) as *const u32).read_unaligned();
																		v302 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v296.wrapping_mul(v243).wrapping_add(3u32))) as u64)));
																		(((v302 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v245))[last(&v271)] as u32));
																		v307 = bsl_r(v271, add_r(v245, splat(((v265 & 268435455u32)) as u32)), v245);
																		(v278, v279) = (v244, v307);
																		break 'b50;
																	}
																} else {
																	(v278, v279) = (v244, v245);
																	break 'b50;
																}
															}
															v280 = bic_r(v253, v117);
															v281 = any(&v280);
															if v281 {
																v309 = v243.wrapping_add(1u32);
																(v242, v243, v244, v245) = (v280, v309, v278, v279);
																continue 'l38;
															} else {
																(v248, v249) = (v279, v278);
																break 'b43;
															}
														} else {
															(v248, v249) = (v245, v244);
															break 'b43;
														}
													} else {
														(v248, v249) = (v245, v244);
														break 'b43;
													}
												}
												if v119 {
													(((v234.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v248)[last(&v118)] as u32));
													(((v234.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v249)[last(&v118)] as u32));
													(((v236.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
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
			} else {
				return ;
			}
		}
	}
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3436c0ba676736d(cx: Cx) {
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
	ib78a29f37686a7ba(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3553324629164e9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v157: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v167: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: u64;
	let mut v180: u64;
	let mut v185: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v192: u32;
	let mut v197: u32;
	let mut v194: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v195: u32;
	let mut v214: u64;
	let mut v216: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(90112), v6);
	v59 = (fp as u64).wrapping_add(107008);
	core::ptr::copy((v59 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(90112), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(90112), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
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
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = (fp as u64).wrapping_add(19968);
					v109 = (fp as u64).wrapping_add(26880);
					ic8dff97a8b583b75(cx, fp.wrapping_add(90112), v105, v56, v70, v73, true);
					v111 = (fp as u64).wrapping_add(110080);
					core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					core::ptr::copy((v111 as u64) as *const u8, (v108 as u64) as *mut u8, 216);
					v115 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v117 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v118 = (fp as u64).wrapping_add(33792);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v120);
					v122 = (fp as u64).wrapping_add(35840);
					i2aad52c6f8475174(cx, fp.wrapping_add(90112), v105, v121, v117);
					v124 = (fp as u64).wrapping_add(93184);
					core::ptr::copy((v124 as u64) as *const u8, (v118 as u64) as *mut u8, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v127);
					v129 = (fp as u64).wrapping_add(38144);
					v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v132 = i3da52405010071fc(cx, fp.wrapping_add(90112), v105, v56, v131);
					v133 = (fp as u64).wrapping_add(90112);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v135 = (((v133 as u64)) as *const u64).read_unaligned();
					v137 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v138 = (fp as u64).wrapping_add(41472);
					i336bede90e51d071(cx, fp.wrapping_add(90112), v105, v132, v108, v137);
					v140 = (fp as u64).wrapping_add(116224);
					core::ptr::copy((v140 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v144 = (((v133 as u64)) as *const u64).read_unaligned();
					v146 = (((v144.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v148 = clt_r(v96, splat(v146 as u32));
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						i2914ac90e87c46a1(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						i2ac924108e3018ac(cx, fp.wrapping_add(90112), v149, v108, v118, v96);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = (fp as u64).wrapping_add(44800);
					i51982775fbd0472d(cx, fp.wrapping_add(90112), v105, v108);
					v159 = (fp as u64).wrapping_add(105984);
					core::ptr::copy((v159 as u64) as *const u8, (v157 as u64) as *mut u8, 216);
					v161 = (((v157 as u64)) as *const u32).read_unaligned();
					v162 = (fp as u64).wrapping_add(51712);
					i51982775fbd0472d(cx, fp.wrapping_add(90112), v105, v108);
					core::ptr::copy((v159 as u64) as *const u8, (v162 as u64) as *mut u8, 216);
					v166 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v167 = v161.wrapping_add(v166);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v169 = (((v133 as u64)) as *const u64).read_unaligned();
					v171 = (((v169.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v174 = clt_r(v96, splat(v167.wrapping_mul(v171) as u32));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = (fp as u64).wrapping_add(58624);
						i4bb9bec5176472b7(cx, fp.wrapping_add(90112), v175, v108, v128);
						v180 = (fp as u64).wrapping_add(127488);
						core::ptr::copy((v180 as u64) as *const u8, (v178 as u64) as *mut u8, 480);
						i0fa335c2199ab91b(cx, fp.wrapping_add(90112), v175, v128, v129, v178, v96);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v185 = i82a11ea577231726(cx, fp.wrapping_add(90112), v105, v115);
					core::ptr::copy((v118 as u64) as *const u8, (v133 as u64) as *mut u8, 64);
					v187 = (((v133 as u64)) as *const u64).read_unaligned();
					v189 = (((v187.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v192 = v189.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
					if v106 {
						if ((1u32 < v192)) {
							v194 = 1u32;
							'l21: loop {
								v195 = v194.wrapping_mul(2u32);
								if v106 {
									if ((v195 < v192)) {
										v194 = v195;
										continue 'l21;
									} else {
										v197 = v195;
										break 'b20;
									}
								} else {
									v197 = v195;
									break 'b20;
								}
							}
						} else {
							v197 = 1u32;
							break 'b20;
						}
					} else {
						v197 = 1u32;
						break 'b20;
					}
				}
				v200 = clt_r(v96, splat(v185.wrapping_mul(v197) as u32));
				v201 = and_r(v105, v200);
				v202 = any(&v201);
				if v202 {
					v214 = (fp as u64).wrapping_add(73984);
					i4bb9bec5176472b7(cx, fp.wrapping_add(90112), v201, v108, v128);
					v216 = (fp as u64).wrapping_add(127488);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 480);
					i549054d6a377b02d(cx, fp.wrapping_add(90112), v201, v108, v128, v214, v96);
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

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id357954c1fc3f83c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = if4b5d0c3882698eb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id359ac0487258349(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = if32143b614476747(cx, fp.wrapping_add(11776), v1, a1, v28, a11);
		v30 = idc6efa43e6681cd7(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = i493d0f38fc8ed592(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = i493d0f38fc8ed592(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id360ee0b8b092c13(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i34338321aa247f55(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v29 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i0dcd07ff60e89697(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id386c06b0d4bb2a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i6c8307ce4e80357b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i80d60ece612cdf63(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i0fd78bb25ac90b7e(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i83684cea681b04b9(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3d79b1c9b28ec9d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v13: R<1>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<1>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v145: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v166: u64;
	let mut v168: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: u64;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v212: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v219: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v226: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v233: u32;
	let mut v236: u32;
	let mut v240: u64;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v146: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: u64;
	let mut v263: u32;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v650: u64;
	let mut v651: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: u32;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v347: R<1>;
	let mut v364: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v404: R<2>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v409: R<1>;
	let mut v410: R<2>;
	let mut v411: R<1>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: u64;
	let mut v438: u32;
	let mut v442: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v465: u32;
	let mut v466: u32;
	let mut v469: i32;
	let mut v470: u64;
	let mut v473: i32;
	let mut v477: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v504: bool;
	let mut v490: R<1>;
	let mut v492: u32;
	let mut v493: R<2>;
	let mut v495: u32;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v401: u32;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v506: R<1>;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v569: R<1>;
	let mut v570: u32;
	let mut v571: R<1>;
	let mut v508: u32;
	let mut v509: u32;
	let mut v510: u32;
	let mut v512: i32;
	let mut v513: u64;
	let mut v516: i32;
	let mut v518: i32;
	let mut v519: u32;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v532: u32;
	let mut v533: u32;
	let mut v535: i32;
	let mut v536: u64;
	let mut v539: i32;
	let mut v541: i32;
	let mut v542: u32;
	let mut v543: R<1>;
	let mut v546: R<1>;
	let mut v550: u32;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v572: bool;
	let mut v606: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: bool;
	let mut v616: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: u32;
	let mut v625: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v635: R<1>;
	let mut v581: R<1>;
	let mut v583: R<2>;
	let mut v584: R<1>;
	let mut v585: u32;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v639: R<1>;
	let mut v643: R<1>;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v591: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(46592), v13);
	v83 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v83 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v13, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v13, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v108 = ceq_r(a30, splat(0u32 as u32));
			v109 = and_r(v13, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words1(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v149 = fla((fp as u64).wrapping_add(20992), 176);
			v150 = fla((fp as u64).wrapping_add(26624), 4);
			if049bc7ecf337a4d(cx, fp.wrapping_add(46592), v13, v80, v94, v97);
			v152 = fla((fp as u64).wrapping_add(59392), 176);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(59392), &v13, 176);
			v155 = (fp as u64).wrapping_add(32256);
			v157 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v158 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v157);
			v159 = (fp as u64).wrapping_add(46848);
			core::ptr::write_bytes((v159 as u64) as *mut u8, 0, 16);
			(((v159 as u64)) as *mut u64).write_unaligned(v158);
			v162 = (fp as u64).wrapping_add(46856);
			v164 = (((v158.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v162 as u64)) as *mut u32).write_unaligned(v164);
			v166 = (fp as u64).wrapping_add(47616);
			v168 = (fp as u64).wrapping_add(32768);
			core::ptr::copy((v159 as u64) as *const u8, (v168 as u64) as *mut u8, 16);
			core::ptr::copy((v159 as u64) as *const u8, (v155 as u64) as *mut u8, 16);
			v172 = (((v168.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v175 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v174);
			v177 = (((v94.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v178 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v177);
			v179 = fla((fp as u64).wrapping_add(21016), 176);
			v180 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v182 = lda_u32_o(add64(v180, splat64(332u64 as u64)), v13);
			v185 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v186 = fla((fp as u64).wrapping_add(34304), 24);
			v187 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v188 = sub_r(v182, splat(1u32 as u32));
			v189 = fla((fp as u64).wrapping_add(35072), 4);
			v190 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			i33c69f8ef30b607c(cx, fp.wrapping_add(46592), v13, v190, v188);
			v192 = fla((fp as u64).wrapping_add(49152), 24);
			cpyb((fp as u64).wrapping_add(34304), (fp as u64).wrapping_add(49152), &v13, 24);
			v195 = i349cbcb92886e3b6(cx, fp.wrapping_add(46592), v13, v186);
			v196 = ie615ab0bc3c8988c(cx, fp.wrapping_add(46592), v13, splat64(v155 as u64), v186, v195);
			v198 = ceq_r(v196, splat(4294967295u32 as u32));
			v199 = bic_r(v13, v198);
			v200 = bsl_r(v199, splat(0u32 as u32), v182);
			v201 = add_r(v200, splat(2u32 as u32));
			v203 = add_r(v201, mul_r(splat(2u32 as u32), v185));
			v204 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v206 = (((v204 as u64)) as *const u64).read_unaligned();
			v207 = (fp as u64).wrapping_add(46600);
			v208 = (((v207 as u64)) as *const u32).read_unaligned();
			v212 = (((v206.wrapping_add(((v208.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v214 = (((v204 as u64)) as *const u64).read_unaligned();
			v215 = (((v207 as u64)) as *const u32).read_unaligned();
			v219 = (((v214.wrapping_add(((v215.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v221 = (((v204 as u64)) as *const u64).read_unaligned();
			v222 = (((v207 as u64)) as *const u32).read_unaligned();
			v226 = (((v221.wrapping_add(((v222.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
			v228 = (((v204 as u64)) as *const u64).read_unaligned();
			v229 = (((v207 as u64)) as *const u32).read_unaligned();
			v233 = (((v228.wrapping_add(((v229.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v236 = v233.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v240 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v244 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v246, v247, v248, v249, v250, v251) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v252 = any(&v246);
					if v252 {
						v256 = clt_r(splat(v247 as u32), v203);
						v257 = and_r(v246, v256);
						v258 = any(&v257);
						if v258 {
							'b24: {
								v261 = ie434e0c82a97ea5e(cx, fp.wrapping_add(46592), v257, v149, v175, v200, v203, v247, v244, a30, a31, a27);
								v263 = (v261.wrapping_shr(32u64 as u32) as u32);
								v266 = clt_r(a30, splat(((v261 as u32)) as u32));
								v267 = and_r(v257, v266);
								v268 = bic_r(v257, v266);
								v270 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v272 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v244 as u64))) as *const u32, a30.0[r], v267.0[r])));
								v273 = bsl_r(v268, splat(4294967295u32 as u32), v272);
								v274 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v248);
								v275 = bsl_r(v257, splat(if false { u32::MAX } else { 0 }), v249);
								v276 = bsl_r(v257, splat(4294967295u32 as u32), v250);
								v278 = cne_r(v273, splat(4294967295u32 as u32));
								v279 = and_r(v257, v278);
								v280 = any(&v279);
								if v280 {
									v283 = fla((fp as u64).wrapping_add(38656), 32);
									v284 = fla((fp as u64).wrapping_add(39680), 32);
									i1428cc78aa2b6a30(cx, fp.wrapping_add(46592), v279, v149, v175, v178, v200, v273);
									v286 = fla((fp as u64).wrapping_add(54272), 32);
									cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(54272), &v279, 32);
									v288 = add64(v283, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v279, 24);
									v292 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v294 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v296 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v297 = bsl_r(v279, v292, v274);
									v298 = bsl_r(v279, v294, v275);
									v299 = bsl_r(v279, v296, v276);
									(v302, v303, v304) = (v297, v298, v299);
									break 'b24;
								} else {
									(v302, v303, v304) = (v274, v275, v276);
									break 'b24;
								}
							}
							'b27: {
								v305 = v302;
								v306 = and_r(v257, v305);
								v307 = bic_r(v257, v305);
								v308 = any(&v306);
								if v308 {
									v310 = fla((fp as u64).wrapping_add(38656), 32);
									v311 = i349cbcb92886e3b6(cx, fp.wrapping_add(46592), v306, v310);
									v314 = v311;
									break 'b27;
								} else {
									v314 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v315 = bsl_w(v307, splat64(0u64 as u64), v314);
								if v308 {
									v317 = fla((fp as u64).wrapping_add(38656), 32);
									v318 = ie615ab0bc3c8988c(cx, fp.wrapping_add(46592), v306, splat64(v155 as u64), v317, v315);
									v321 = v318;
									break 'b30;
								} else {
									v321 = splat(v58 as u32);
									break 'b30;
								}
							}
							v322 = bsl_r(v307, splat(4294967295u32 as u32), v321);
							v323 = and_r(v302, v303);
							v324 = ceq_r(v322, splat(4294967295u32 as u32));
							v325 = and_r(v323, v324);
							v326 = mul_r(splat(2u32 as u32), a30);
							v329 = add64(splat64(a28 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v330 = v325;
							v331 = bic_r(v257, v330);
							{ let i = words1(v326); stj_u32(v257, bsl_r(v331, splat(4294967295u32 as u32), v273), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v334 = add_r(v326, splat(1u32 as u32));
							v337 = add64(splat64(a28 as u64), mul64(cat_w(v334, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v338 = lo::<1, 2>(v315);
							{ let i = words1(v334); stj_u32(v257, v338, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v342, v343, v344) = (v257, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v345 = any(&v342);
									if v345 {
										v356 = and_r(v325, clt_r(splat(v343 as u32), a30));
										v359 = and_r(v356, ceq_r(v344, splat(4294967295u32 as u32)));
										v360 = and_r(v342, v359);
										v361 = any(&v360);
										if v361 {
											'b41: {
												v364 = 2u32.wrapping_mul(v343);
												v367 = a28.wrapping_add((((v364 as u64)).wrapping_mul(4u64)));
												v368 = (((v367 as u64)) as *const u32).read_unaligned();
												v369 = (v368 != 4294967295u32);
												if v369 {
													v376 = (((a28.wrapping_add((((v364.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v378 = bsl_r(v360, ceq_r(splat(v376 as u32), v338), splat(if v369 { u32::MAX } else { 0 }));
													v381 = v378;
													break 'b41;
												} else {
													v381 = splat(if v369 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v382 = v381;
												v383 = and_r(v360, v382);
												v384 = any(&v383);
												if v384 {
													v386 = (((v367 as u64)) as *const u32).read_unaligned();
													v387 = fla((fp as u64).wrapping_add(41984), 32);
													i1428cc78aa2b6a30(cx, fp.wrapping_add(46592), v383, v149, v175, v178, v200, splat(v386 as u32));
													v389 = fla((fp as u64).wrapping_add(54272), 32);
													cpyb((fp as u64).wrapping_add(41984), (fp as u64).wrapping_add(54272), &v383, 32);
													v391 = fla((fp as u64).wrapping_add(38656), 32);
													v392 = i383913770dee0e89(cx, fp.wrapping_add(46592), v383, v387, v391);
													v393 = bsl_r(v383, v392, v381);
													v396 = v393;
													break 'b47;
												} else {
													v396 = v381;
													break 'b47;
												}
											}
											v397 = v396;
											v398 = and_r(v360, v397);
											v399 = bsl_r(v398, splat(v343 as u32), v344);
											if v361 {
												v401 = v343.wrapping_add(1u32);
												(v342, v343, v344) = (v360, v401, v399);
												continue 'l31;
											} else {
												v347 = v399;
												break 'b36;
											}
										} else {
											v347 = v344;
											break 'b36;
										}
									} else {
										v347 = v344;
										break 'b36;
									}
								}
								'b42: {
									v349 = and_r(v325, ceq_r(v347, splat(4294967295u32 as u32)));
									v350 = v349;
									v351 = and_r(v257, v350);
									v352 = bic_r(v257, v350);
									v353 = any(&v351);
									if v353 {
										v404 = fla((fp as u64).wrapping_add(38656), 32);
										v405 = i4a9dd1562e0e3758(cx, fp.wrapping_add(46592), v351, v404);
										v408 = v405;
										break 'b42;
									} else {
										v408 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v409 = bsl_r(v352, splat(0u32 as u32), v408);
									v410 = fla((fp as u64).wrapping_add(42240), 8);
									v411 = bsl_r(v352, splat(0u32 as u32), splat(1u32 as u32));
									v412 = fla((fp as u64).wrapping_add(42496), 8);
									i2f2b59342c426929(cx, fp.wrapping_add(46592), v257, v411, a30, a31, a27);
									v414 = fla((fp as u64).wrapping_add(49664), 8);
									cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(49664), &v257, 8);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(49664), &v257, 8);
									v417 = fla((fp as u64).wrapping_add(42752), 8);
									v418 = fla((fp as u64).wrapping_add(43008), 4);
									i2f2b59342c426929(cx, fp.wrapping_add(46592), v257, v409, a30, a31, a27);
									cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(49664), &v257, 8);
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v423 = (((v204 as u64)) as *const u64).read_unaligned();
									v424 = (((v207 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v430 = (((v204 as u64)) as *const u64).read_unaligned();
									v431 = (((v207 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
									v437 = (((v204 as u64)) as *const u64).read_unaligned();
									v438 = (((v207 as u64)) as *const u32).read_unaligned();
									v442 = (((v437.wrapping_add(((v438.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v443 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v446 = and_r(v349, clt_r(add_r(splat(v428 as u32), v443), splat(v219 as u32)));
									v447 = v446;
									v448 = and_r(v257, v447);
									v449 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v453 = and_r(v446, cle_r(add_r(add_r(splat(v435 as u32), v449), v409), splat(v226 as u32)));
									v454 = v453;
									v455 = and_r(v257, v454);
									v456 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v460 = and_r(v453, clt_r(add_r(splat(v442 as u32), v456), splat(v236 as u32)));
									v461 = and_r(v257, v460);
									v462 = any(&v461);
									if v462 {
										core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
										v465 = (((v207 as u64)) as *const u32).read_unaligned();
										v466 = v465.wrapping_add(88u32);
										v469 = (((v466 & ((!0u32)))) as i32);
										v470 = (((v204 as u64)) as *const u64).read_unaligned();
										v473 = (((v470.wrapping_add(((v466 as u64))) as u64)) as *const i32).read_unaligned();
										v477 = ((v469.wrapping_add(v473.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v435);
										v478 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v479 = add_r(splat(v477 as u32), v478);
										v480 = fla((fp as u64).wrapping_add(44800), 4);
										v481 = fla((fp as u64).wrapping_add(38664), 32);
										v482 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let v: R<1> = v482; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(44800)) as *mut u32).add(8 * r), v.0[r], v461.0[r]); } }
										(v501, v502, v503) = (v461, v251, v479);
										'l48: loop {
											'b58: {
												v504 = any(&v501);
												if v504 {
													v555 = fla((fp as u64).wrapping_add(38656), 32);
													v556 = fla((fp as u64).wrapping_add(45056), 4);
													v557 = ie24f78f5815af361(cx, fp.wrapping_add(46592), v501, v555, v480, v556);
													v558 = bsl_r(v501, v557, v502);
													v559 = cne_r(v557, splat(0u32 as u32));
													v562 = and_r(v559, cne_r(v558, splat(4294967295u32 as u32)));
													v563 = and_r(v501, v562);
													v564 = any(&v563);
													if v564 {
														(v569, v570, v571) = (v563, 0u32, v503);
														'l60: loop {
															v572 = any(&v569);
															if v572 {
																v575 = clt_r(splat(v570 as u32), v558);
																v576 = and_r(v569, v575);
																v577 = any(&v576);
																if v577 {
																	v581 = bsl_r(v576, add_r(v571, splat(1u32 as u32)), v571);
																	v583 = add64(splat64(v172 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
																	v584 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
																	v585 = 8u32.wrapping_mul(v570);
																	{ let i = words1(v571); stj_u8(v576, and_r(R(core::array::from_fn(|r| vshlq_u32(v584.0[r], vdupq_n_s32(-(((v585 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v577 {
																		v591 = v570.wrapping_add(1u32);
																		(v569, v570, v571) = (v576, v591, v581);
																		continue 'l60;
																	} else {
																		(v501, v502, v503) = (v563, v558, v581);
																		continue 'l48;
																	}
																} else {
																	(v501, v502, v503) = (v563, v558, v571);
																	continue 'l48;
																}
															} else {
																(v501, v502, v503) = (v563, v558, v571);
																continue 'l48;
															}
														}
													} else {
														v506 = v558;
														break 'b58;
													}
												} else {
													v506 = v502;
													break 'b58;
												}
											}
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v508 = (((v207 as u64)) as *const u32).read_unaligned();
											v509 = v508.wrapping_add(64u32);
											v510 = (!7u32);
											v512 = (((v509 & v510)) as i32);
											v513 = (((v204 as u64)) as *const u64).read_unaligned();
											v516 = (((v513.wrapping_add(((v509 as u64))) as u64)) as *const i32).read_unaligned();
											v518 = v512.wrapping_add(v516.wrapping_mul((8i64 as i32)));
											v519 = (v518 as u32);
											v520 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v523 = add_r(splat(v519 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v520)));
											v525 = add64(splat64(v172 as u64), cat_w(v523, R([vdupq_n_u32(0); 1])));
											v526 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v523); stj_u64(v461, cat_w(add_r(add_r(splat(v435 as u32), v526), v409), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v155 as u64) as *const u8, (v204 as u64) as *mut u8, 16);
											v532 = (((v207 as u64)) as *const u32).read_unaligned();
											v533 = v532.wrapping_add(72u32);
											v535 = (((v533 & v510)) as i32);
											v536 = (((v204 as u64)) as *const u64).read_unaligned();
											v539 = (((v536.wrapping_add(((v533 as u64))) as u64)) as *const i32).read_unaligned();
											v541 = v535.wrapping_add(v539.wrapping_mul((8i64 as i32)));
											v542 = (v541 as u32);
											v543 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v546 = add_r(splat(v542 as u32), mul_r(splat(8u32 as u32), add_r(splat(v428 as u32), v543)));
											{ let i = words1(v546); stj_u64(v461, v315, |j| ((0u64.wrapping_add((v172 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v550 = v212.wrapping_add(v428);
											v551 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v553 = bsl_r(v461, add_r(splat(v550 as u32), v551), splat(4294967295u32 as u32));
											(v486, v487) = (v553, v506);
											break 'b49;
										}
									} else {
										(v486, v487) = (splat(4294967295u32 as u32), v251);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v257, v486, |j| ((0u64.wrapping_add((v240 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v490 = bic_r(v257, v460);
									v492 = i2e80277ede116d37(cx, fp.wrapping_add(46592), v257, bsl_r(v490, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v493 = fla((fp as u64).wrapping_add(44800), 4);
									v495 = i2e80277ede116d37(cx, fp.wrapping_add(46592), v257, bsl_r(v490, splat(0u32 as u32), v409), a30, a31, a27);
									{ let v: R<1> = splat(v495 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(44800)) as *mut u32).add(8 * r), v.0[r], v257.0[r]); } }
									v498 = and_r(v257, v108);
									v499 = any(&v498);
									if v499 {
										v594 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(8 * r))));
										v595 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v498) as u64 * 4)) as *const u32).read_unaligned();
										i3ac2702be93355fc(cx, fp.wrapping_add(46592), v498, v155, v212, v428, v492, v442, v435, v595);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v602 = and_r(v302, cne_r(v304, splat(4294967295u32 as u32)));
									v603 = and_r(v257, v602);
									v604 = any(&v603);
									if v604 {
										'b70: {
											v606 = fla((fp as u64).wrapping_add(45056), 4);
											{ let v: R<1> = v322; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v603.0[r]); } }
											v610 = and_r(ceq_r(v303, R([vdupq_n_u32(0); 1])), v324);
											v611 = and_r(v603, v610);
											v612 = bic_r(v603, v610);
											v613 = any(&v611);
											if v613 {
												v619 = fla((fp as u64).wrapping_add(38656), 32);
												v620 = ie615ab0bc3c8988c(cx, fp.wrapping_add(46592), v611, splat64(v155 as u64), v619, v315);
												v621 = cne_r(v620, splat(4294967295u32 as u32));
												v622 = v621;
												v623 = and_r(v611, v622);
												v624 = v212.wrapping_add(v428);
												v625 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v629 = and_r(v621, clt_r(v620, add_r(splat(v624 as u32), v625)));
												v630 = bic_r(v611, v629);
												{ let v: R<1> = bsl_r(v630, splat(0u32 as u32), v620); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v611.0[r]); } }
												v635 = v620;
												break 'b70;
											} else {
												v635 = v487;
												break 'b70;
											}
										}
										v636 = and_r(v612, v350);
										v637 = bic_r(v612, v350);
										{ let v: R<1> = v486; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v636.0[r]); } }
										v639 = and_r(v637, v330);
										v643 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v240 as u64))) as *const u32, v347.0[r], v639.0[r])));
										{ let v: R<1> = v643; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v639.0[r]); } }
										v646 = add64(splat64(v175 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
										v647 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
										{ let i = words1(v304); stj_u32(v603, v647, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v616 = v635;
										break 'b67;
									} else {
										v616 = v487;
										break 'b67;
									}
								}
								(v246, v247, v248, v249, v250, v251) = (v257, v263, v302, v303, v304, v616);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v110 {
					v650 = v105.wrapping_add(380u64);
					v651 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v109) as u64 * 176)) as *const u32).read_unaligned();
					(((v650 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v651)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `ch_fn_swap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3eff4a69d750568(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v26 = v22;
			break 'b3;
		} else {
			v24 = ibb4e6431c4e61a5c(cx, fp.wrapping_add(0), v0, v8, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4078b907252201d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(a3)))[last(&v0)] as i32));
		return ;
	}
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id41a7693087bb253(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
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
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v227: R<2>;
	let mut v229: u64;
	let mut v266: u32;
	let mut v268: R<2>;
	let mut v273: R<2>;
	let mut v274: i32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u32;
	v8 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(32256), v8);
	v67 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i1589d6829c219f01(cx, fp.wrapping_add(32256), v8, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = i31c96e1c255d59d3(cx, fp.wrapping_add(32256), v8, v70);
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
				v118 = i3da52405010071fc(cx, fp.wrapping_add(32256), v113, v64, v117);
				v120 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v121 = i3da52405010071fc(cx, fp.wrapping_add(32256), v113, v64, v120);
				v123 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v125 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = id091bed937bb00b8(cx, fp.wrapping_add(32256), v113, v118, v121, v104, v123, v125);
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
					v148 = add64(splat64(v121 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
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
						v201 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v78 as u64))) as *const u32, v197.0[r], v193.0[r])));
						v202 = i26aa269383ae28bc(cx, fp.wrapping_add(32256), v193, v64, v201);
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
											v219 = i40b9448b038e4a44(cx, fp.wrapping_add(32256), v215, v64, v162, v168, v206);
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
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v235, v202, v133, splat(v206 as u32), v219);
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
												i85863e8d580394d4(cx, fp.wrapping_add(32256), v242, v202, v188, splat(v206 as u32), bsl_w(v248, v219, cat_w(sub_r(splat(4294967295u32 as u32), v254), R([vdupq_n_u32(0); 1]))));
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
									v266 = ((-1i64 as i32) as u32);
									v268 = lda_u64(add64(v202, splat64(600u64 as u64)), v210);
									v273 = add64(v202, add64(v268, cat_w(mul_r(splat(4u32 as u32), v133), R([vdupq_n_u32(0); 1]))));
									v274 = (v266 as i32);
									sta_u32_o(v273, v210, splat(v274 as u32));
									i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(33792), v210, v202, v133, splat(v274 as u32));
									break 'b25;
								} else {
									break 'b25;
								}
							}
							'b31: {
								v279 = v178;
								v280 = and_r(v193, v279);
								v281 = any(&v280);
								if v281 {
									v284 = lda_u64(add64(v202, splat64(600u64 as u64)), v280);
									sta_u32_o(add64(v202, add64(v284, cat_w(mul_r(splat(4u32 as u32), v188), R([vdupq_n_u32(0); 1])))), v280, splat((1i64 as i32) as u32));
									i4fb2d0a9fc32f1bc(cx, fp.wrapping_add(33792), v280, v202, v188, splat((1i64 as i32) as u32));
									break 'b31;
								} else {
									break 'b31;
								}
							}
							if ((v125 != 4u32)) {
								return ;
							} else {
								if v194 {
									v298 = (fp as u64).wrapping_add(27904);
									v299 = v78.wrapping_add(40u64);
									v300 = (((v299 as u64)) as *const u32).read_unaligned();
									v301 = i3da52405010071fc(cx, fp.wrapping_add(32256), v193, v64, v300);
									v302 = (fp as u64).wrapping_add(29696);
									i6ae44a80434143d0(cx, fp.wrapping_add(32256), v193, v78, v121, v301, 2u32, v123, v125, 0u64);
									v304 = (fp as u64).wrapping_add(35840);
									core::ptr::copy((v304 as u64) as *const u8, (v298 as u64) as *mut u8, 56);
									v307 = (((v299 as u64)) as *const u32).read_unaligned();
									v308 = i3da52405010071fc(cx, fp.wrapping_add(32256), v193, v64, v307);
									v309 = fla((fp as u64).wrapping_add(23808), 128);
									v310 = sub_r(v174, splat(1u32 as u32));
									v311 = R(core::array::from_fn(|r| vshlq_u32(v126.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
									i9c22130c9eebfb7f(cx, fp.wrapping_add(32256), v193, splat64(v64 as u64), splat64(v118 as u64), splat64(v298 as u64), splat64(v308 as u64), v126, v309, v310, splat(if true { u32::MAX } else { 0 }), orr_r(v311, add_r(v188, splat(1u32 as u32))));
									v315 = bic_r(v193, v279);
									{ let i = words1(v146); stj_u32(v193, bsl_r(v315, splat(3u32 as u32), splat(4u32 as u32)), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v281 {
										v320 = (((v299 as u64)) as *const u32).read_unaligned();
										v321 = i3da52405010071fc(cx, fp.wrapping_add(32256), v280, v64, v320);
										v323 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i4227ef1a68b7d81c(cx, fp.wrapping_add(32256), v280, splat64(v321 as u64), splat(v323 as u32), v126, v202, v188);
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

/// `ch_item_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4500dfbe5c13ec8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v18: bool;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v56: u32;
	let mut v61: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: u32;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v23 = (((a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a2)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v28.wrapping_add(48u32);
		v33 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v33)) {
			(v36, v37, v38, v39) = (v29, v14, 0u32, v18);
			'l3: loop {
				'b10: {
					'b9: {
						v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v43 == a3)) {
							v56 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v56 & 255u32)) == 255u32)) {
								v61 = orr_r(v37, v3);
								(v73, v74, v75) = (v61, v36, true);
								break 'b10;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v67 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v71 = v36.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
					(v73, v74, v75) = (v37, v71, v39);
					break 'b10;
				}
				v76 = bic_r(v3, v73);
				v77 = any(&v76);
				if v77 {
					v79 = v38.wrapping_add(1u32);
					if v77 {
						if ((v79 < v33)) {
							(v36, v37, v38, v39) = (v74, v73, v79, v75);
							continue 'l3;
						} else {
							(v46, v47) = (v73, v75);
							break 'b4;
						}
					} else {
						(v46, v47) = (v73, v75);
						break 'b4;
					}
				} else {
					(v46, v47) = (v73, v75);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v14, v18);
			break 'b4;
		}
	}
	v48 = bic_r(v3, v46);
	return (if any(&v48) { false } else { v47 });
}

/// `sk_register`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id477045bfe6b41d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4b050c31e96cbcc(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5184c31f1372e63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i3da52405010071fc(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i336bede90e51d071(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id53aebc410dc8d7f(cx: Cx) {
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
	i56ebc90ada771b11(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55690ce7e667e7d(cx: &Cx, fp: *mut u8, k: R<1>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<1>;
	let mut v55: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v59: u32;
	let mut v62: i64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v72: i64;
	let mut v73: bool;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: i64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v98: i64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v109: u64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v119: i64;
	let mut v116: u64;
	let mut v117: i64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: i64;
	let mut v152: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v55 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v19 = (fp as u64).wrapping_add(768);
				v20 = (fp as u64).wrapping_add(7424);
				(((v20 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v23 = (fp as u64).wrapping_add(7432);
				(((v23 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v26 = (fp as u64).wrapping_add(8192);
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v28 = (fp as u64).wrapping_add(1792);
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 16);
				(((v20 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v23 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v35 = (fp as u64).wrapping_add(2304);
				core::ptr::copy((v20 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
				v37 = (fp as u64).wrapping_add(7168);
				core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				v39 = (fp as u64).wrapping_add(7680);
				core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v41 = (((v37 as u64)) as *const u64).read_unaligned();
				v42 = (((v39 as u64)) as *const u64).read_unaligned();
				v43 = v41.wrapping_sub(v42);
				v44 = (fp as u64).wrapping_add(7176);
				v45 = (((v44 as u64)) as *const i64).read_unaligned();
				v46 = (v45 as u64);
				v47 = (fp as u64).wrapping_add(7688);
				v48 = (((v47 as u64)) as *const i64).read_unaligned();
				v50 = v46.wrapping_sub(((v48 as u64)));
				v51 = (((v37 as u64)) as *const u64).read_unaligned();
				v52 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v51 < v52)) {
					v59 = 1u32;
					break 'b6;
				} else {
					v59 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v62 = (v50.wrapping_sub(((v59 as u64))) as i64);
				v63 = (fp as u64).wrapping_add(8704);
				v64 = v63.wrapping_add(0u64);
				(((v64 as u64)) as *mut u64).write_unaligned(v43);
				v66 = v63.wrapping_add(8u64);
				(((v66 as u64)) as *mut i64).write_unaligned(v62);
				v68 = (fp as u64).wrapping_add(1280);
				core::ptr::copy((v63 as u64) as *const u8, (v68 as u64) as *mut u8, 16);
				core::ptr::copy((v63 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v72 = (((v68.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v73 = (v72 < (0i64 as i64));
				(((v20 as u64)) as *mut u64).write_unaligned(0u64);
				(((v23 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v77 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v20 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				core::ptr::copy((v19 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v81 = (((v37 as u64)) as *const u64).read_unaligned();
				v82 = (((v39 as u64)) as *const u64).read_unaligned();
				v83 = v81.wrapping_sub(v82);
				v84 = (((v44 as u64)) as *const i64).read_unaligned();
				v85 = (v84 as u64);
				v86 = (((v47 as u64)) as *const i64).read_unaligned();
				v88 = v85.wrapping_sub(((v86 as u64)));
				v89 = (((v37 as u64)) as *const u64).read_unaligned();
				v90 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v89 < v90)) {
					v95 = 1u32;
					break 'b9;
				} else {
					v95 = 0u32;
					break 'b9;
				}
			}
			'b12: {
				v98 = (v88.wrapping_sub(((v95 as u64))) as i64);
				(((v64 as u64)) as *mut u64).write_unaligned(v83);
				(((v66 as u64)) as *mut i64).write_unaligned(v98);
				v101 = (fp as u64).wrapping_add(3584);
				core::ptr::copy((v63 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
				v104 = (fp as u64).wrapping_add(7936);
				core::ptr::copy((v19 as u64) as *const u8, (v104 as u64) as *mut u8, 16);
				if v73 {
					v107 = (((v20 as u64)) as *const u64).read_unaligned();
					v111 = v107;
					break 'b12;
				} else {
					v109 = (((v104 as u64)) as *const u64).read_unaligned();
					v111 = v109;
					break 'b12;
				}
			}
			'b15: {
				v112 = (v111 as i64);
				if v73 {
					v114 = (((v23 as u64)) as *const i64).read_unaligned();
					v119 = v114;
					break 'b15;
				} else {
					v116 = (fp as u64).wrapping_add(7944);
					v117 = (((v116 as u64)) as *const i64).read_unaligned();
					v119 = v117;
					break 'b15;
				}
			}
			v120 = (fp as u64).wrapping_add(9216);
			v121 = (v112 as u64);
			(((v120.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v121);
			(((v120.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v119);
			v126 = (fp as u64).wrapping_add(3072);
			core::ptr::copy((v120 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			core::ptr::copy((v120 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
			v130 = (((v126.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v132 = (a2.wrapping_sub(1u32) as u64);
			v133 = v130.wrapping_shl(16u64 as u32);
			v136 = v130.wrapping_shr(48u64 as u32).checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v138 = (v136 | v133.wrapping_shr(32u64 as u32));
			v139 = v138.checked_div(v132).unwrap_or(0);
			v141 = v138.checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v144 = (v141 | ((v133 & ((4294967295u32 as u64)))));
			v145 = v139.wrapping_shl(32u64 as u32);
			v147 = (v145 | v144.checked_div(v132).unwrap_or(0));
			if v73 {
				v150 = (0u64.wrapping_sub(v147) as i64);
				v55 = v150;
				break 'b3;
			} else {
				v152 = (v147 as i64);
				v55 = v152;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `wave_semi_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5602a45ab211b85(cx: Cx) {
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
	i1c1a26b2db26a20b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

