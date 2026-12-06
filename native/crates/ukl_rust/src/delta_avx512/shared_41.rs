//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8308a1c26d5f5b1a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v194: u32;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v325: u64;
	let mut v326: R<2>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<1>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = if762121b01fc084b(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v13, v68);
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
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = ibdfb8409c217f5c8(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v118) & 15] as u64);
							v217 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 1])))[first(&v118) & 15] as u64);
									v227 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v234);
											i8d85b60b1e72a3cf(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 1u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = ibdfb8409c217f5c8(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 1]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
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

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834e324632219db9(cx: Cx) {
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
	i89b7fb6a1b2ba1a5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_rbound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83c52ab3fad15dcf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v59: u64;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v69: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v116: u32;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v95: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v108: R<1>;
	let mut v103: u64;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v220: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: R<1>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v294: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v336: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v33 = add_r(a1, splat(4u32 as u32));
		v36 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v33), 1);
		v37 = i1388bd71e9c74a47(cx, fp.wrapping_add(36352), v1, v26, v36);
		v38 = add_r(a1, splat(12u32 as u32));
		v40 = add64(splat64(v28 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
		v41 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v1, v38), 1);
		v43 = and_r(R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v45 = ceq_r(v37, splat(4294967295u32 as u32));
		v46 = and_r(v1, v45);
		v47 = bic_r(v1, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v51 = ceq_r(v43, splat(2u32 as u32));
				v52 = and_r(v47, v51);
				v53 = bic_r(v47, v51);
				v54 = any(&v52);
				if v54 {
					'b9: {
						v59 = a0.wrapping_add(208u64);
						v60 = i199fc06f841c2929(cx, fp.wrapping_add(36352), v52, v26, v59, v37);
						v62 = cne_r(v60, splat(4294967295u32 as u32));
						v63 = and_r(v52, v62);
						v64 = any(&v63);
						if v64 {
							v71 = (fp as u64).wrapping_add(36352);
							core::ptr::copy((v59 as u64) as *const u8, (v71 as u64) as *mut u8, 56);
							v73 = (fp as u64).wrapping_add(36360);
							v74 = (((v73 as u64)) as *const u64).read_unaligned();
							v76 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v60));
							v79 = ldg_u32_o((0u64.wrapping_add((v74 as u64))) as *const u8, ix_on(v63, v76), 1);
							v80 = i3618b0345a45211f(cx, fp.wrapping_add(36352), v63, v59, v60);
							v82 = clt_r(v79, v80);
							v83 = bic_r(v63, v82);
							v86 = bsl_r(v63, bsl_r(v83, splat(0u32 as u32), sub_r(v80, v79)), splat(0u32 as u32));
							v87 = orr_r(v46, v63);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v46, splat(0u32 as u32));
							break 'b9;
						}
					}
					v92 = bic_r(v52, v90);
					v93 = any(&v92);
					if v93 {
						'b22: {
							v95 = (fp as u64).wrapping_add(36352);
							core::ptr::copy((v59 as u64) as *const u8, (v95 as u64) as *mut u8, 56);
							v97 = (fp as u64).wrapping_add(36392);
							v98 = (((v97 as u64)) as *const u32).read_unaligned();
							v99 = (v98 <= 1u32);
							if v99 {
								v108 = splat(if v99 { u32::MAX } else { 0 });
								break 'b22;
							} else {
								v103 = (fp as u64).wrapping_add(36396);
								v104 = (((v103 as u64)) as *const u32).read_unaligned();
								v106 = bsl_r(v92, splat(if ((v104 == 2u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v108 = v106;
								break 'b22;
							}
						}
						v110 = ceq_r(v108, R([vdupq_n_u32(0); 1]));
						v111 = and_r(v92, v110);
						v112 = bsl_r(v111, splat(0u32 as u32), v91);
						v113 = orr_r(v90, v111);
						(v67, v68) = (v112, v113);
						break 'b8;
					} else {
						(v67, v68) = (v91, v90);
						break 'b8;
					}
				} else {
					(v67, v68) = (splat(0u32 as u32), v46);
					break 'b8;
				}
			}
			'b16: {
				v69 = any(&v53);
				if v69 {
					'b19: {
						v116 = (((v30.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v123 = (((v30.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v116.wrapping_mul(v32).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v125 = i75b7feb010e8a4ea(cx, fp.wrapping_add(36352), v53, a0, v37, v43, ((v123 as i32)));
						v127 = i8de5b872963b02e8(cx, fp.wrapping_add(36352), v53, v26, a0.wrapping_add(208u64), v37);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v53, v129);
						v131 = bic_r(v53, v129);
						v132 = any(&v130);
						if v132 {
							v140 = i93e8d3b7fd2a4a81(cx, fp.wrapping_add(36352), v130, a0, a1, v127);
							v143 = v140;
							break 'b19;
						} else {
							v143 = splat(v12 as u32);
							break 'b19;
						}
					}
					v144 = bsl_r(v131, splat(0u32 as u32), v143);
					v146 = ceq_r(v125, splat(4294967295u32 as u32));
					v147 = and_r(v53, v146);
					v148 = bsl_r(v147, v144, v67);
					v149 = orr_r(v68, v147);
					v150 = bic_r(v53, v149);
					v151 = any(&v150);
					if v151 {
						'b30: {
							v153 = ceq_r(v43, splat(4u32 as u32));
							v154 = v153;
							v155 = and_r(v150, v154);
							v156 = any(&v155);
							if v156 {
								v162 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v37), splat(2u32 as u32))));
								v165 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v155, v162), 1);
								v167 = bsl_r(v155, ceq_r(v165, splat(4294967295u32 as u32)), v153);
								v170 = v167;
								break 'b30;
							} else {
								v170 = v153;
								break 'b30;
							}
						}
						v171 = v170;
						v172 = and_r(v150, v171);
						v173 = bsl_r(v172, splat(0u32 as u32), v148);
						v174 = orr_r(v149, v172);
						v175 = bic_r(v150, v174);
						v176 = any(&v175);
						if v176 {
							v178 = fla((fp as u64).wrapping_add(10752), 376);
							v179 = fla((fp as u64).wrapping_add(22784), 376);
							i849d984561fcfae5(cx, fp.wrapping_add(36352), v175, a0, a1, v37, v125);
							v181 = fla((fp as u64).wrapping_add(71680), 376);
							cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(71680), &v175, 376);
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(22784), &v175, 376);
							iaab50c8afad5dd78(cx, fp.wrapping_add(36352), v175, splat64(a0 as u64), v178, a1, v37, v127);
							v185 = i6944335142a4f841(cx, fp.wrapping_add(36352), v175, v178);
							v187 = bsl_r(v175, add_r(v185, v144), v173);
							v188 = orr_r(v174, v175);
							(v135, v136) = (v188, v187);
							break 'b16;
						} else {
							(v135, v136) = (v174, v173);
							break 'b16;
						}
					} else {
						(v135, v136) = (v149, v148);
						break 'b16;
					}
				} else {
					(v135, v136) = (v68, v67);
					break 'b16;
				}
			}
			v137 = bic_r(v47, v135);
			v138 = any(&v137);
			if v138 {
				'b29: {
					v191 = mul_r(splat(8u32 as u32), v37);
					v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v191, splat(2u32 as u32))));
					v197 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v137, v194), 1);
					v200 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v191, splat(3u32 as u32))));
					v203 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v137, v200), 1);
					v204 = ceq_r(v197, splat(4294967295u32 as u32));
					v205 = v204;
					v206 = bic_r(v137, v205);
					v207 = any(&v206);
					if v207 {
						v210 = fla((fp as u64).wrapping_add(42240), 80);
						ic8c7ad680ec71fcd(cx, fp.wrapping_add(45568), v206, a0, v197);
						v212 = fla((fp as u64).wrapping_add(54272), 80);
						cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v206, 80);
						v215 = ld_u32(((fp as u64).wrapping_add(42240).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v216 = bsl_r(v206, v215, splat(0u32 as u32));
						v219 = v216;
						break 'b29;
					} else {
						v219 = splat(0u32 as u32);
						break 'b29;
					}
				}
				'b37: {
					v220 = ld_u32((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v137, v38), 1);
					v224 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v220.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v225 = bic_r(v137, v224);
					v226 = bsl_r(v225, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v227 = i4f2de7fd0463e340(cx, fp.wrapping_add(36352), v137, a0);
					v228 = a0.wrapping_add(208u64);
					v229 = if63933d0cdd7688c(cx, fp.wrapping_add(36352), v137, v228, v226, v227);
					v231 = if63933d0cdd7688c(cx, fp.wrapping_add(36352), v137, v228, sub_r(R([vdupq_n_u32(0); 1]), v226), v227);
					v233 = ceq_r(v203, splat(4294967295u32 as u32));
					v234 = and_r(v137, v233);
					v235 = any(&v234);
					if v235 {
						v239 = orr_r(v204, ceq_r(v231, R([vdupq_n_u32(0); 1])));
						v240 = and_r(v234, v239);
						v241 = bsl_r(v240, splat(0u32 as u32), v136);
						v242 = orr_r(v135, v240);
						v243 = bic_r(v234, v242);
						v244 = any(&v243);
						if v244 {
							v252 = fla((fp as u64).wrapping_add(11776), 376);
							v253 = fla((fp as u64).wrapping_add(23808), 376);
							icb4a6b1717348632(cx, fp.wrapping_add(36352), v243, a0, v197);
							v255 = fla((fp as u64).wrapping_add(54272), 376);
							cpyb((fp as u64).wrapping_add(23808), (fp as u64).wrapping_add(54272), &v243, 376);
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23808), &v243, 376);
							v258 = i6944335142a4f841(cx, fp.wrapping_add(36352), v243, v252);
							v259 = bsl_r(v243, v258, v241);
							v260 = orr_r(v242, v243);
							(v247, v248) = (v260, v259);
							break 'b37;
						} else {
							(v247, v248) = (v242, v241);
							break 'b37;
						}
					} else {
						(v247, v248) = (v135, v136);
						break 'b37;
					}
				}
				v249 = bic_r(v137, v247);
				v250 = any(&v249);
				if v250 {
					'b44: {
						v263 = v229;
						v264 = and_r(v249, v263);
						v265 = bic_r(v249, v263);
						v266 = any(&v264);
						if v266 {
							'b45: {
								v269 = bic_r(v264, v233);
								v270 = any(&v269);
								if v270 {
									v284 = fla((fp as u64).wrapping_add(42240), 80);
									ic8c7ad680ec71fcd(cx, fp.wrapping_add(45568), v269, a0, v203);
									v286 = fla((fp as u64).wrapping_add(54272), 80);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(54272), &v269, 80);
									v289 = ld_u32(((fp as u64).wrapping_add(42240).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v290 = bsl_r(v269, v289, splat(0u32 as u32));
									v293 = v290;
									break 'b45;
								} else {
									v293 = splat(0u32 as u32);
									break 'b45;
								}
							}
							v294 = sub_r(v293, v219);
							v273 = v294;
							break 'b44;
						} else {
							v273 = splat(v12 as u32);
							break 'b44;
						}
					}
					v274 = bsl_r(v265, splat(0u32 as u32), v273);
					v277 = orr_r(v204, ceq_r(v231, R([vdupq_n_u32(0); 1])));
					v278 = and_r(v249, v277);
					v279 = bsl_r(v278, v274, v248);
					v280 = orr_r(v247, v278);
					v281 = bic_r(v249, v280);
					v282 = any(&v281);
					if v282 {
						(v298, v299) = (v281, v203);
						'l48: loop {
							'b53: {
								v300 = any(&v298);
								if v300 {
									v311 = cne_r(v299, splat(4294967295u32 as u32));
									v314 = and_r(v311, cne_r(v299, v197));
									v315 = and_r(v298, v314);
									v316 = any(&v315);
									if v316 {
										v319 = fla((fp as u64).wrapping_add(12288), 80);
										ic8c7ad680ec71fcd(cx, fp.wrapping_add(36352), v315, a0, v299);
										v321 = fla((fp as u64).wrapping_add(45056), 80);
										cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(45056), &v315, 80);
										v324 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v325 = bsl_r(v315, v324, v299);
										v326 = bic_r(v315, v280);
										(v298, v299) = (v326, v325);
										continue 'l48;
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v303 = cne_r(v299, v197);
							v304 = and_r(v281, v303);
							v306 = bsl_r(v304, add_r(v274, v219), v279);
							v307 = orr_r(v280, v304);
							v308 = bic_r(v281, v307);
							v309 = any(&v308);
							if v309 {
								(v331, v332, v333) = (v308, v203, v274);
								'l56: loop {
									'b61: {
										v334 = any(&v331);
										if v334 {
											v339 = cne_r(v332, v197);
											v340 = and_r(v331, v339);
											v341 = any(&v340);
											if v341 {
												v344 = fla((fp as u64).wrapping_add(12288), 80);
												v345 = fla((fp as u64).wrapping_add(14848), 80);
												ic8c7ad680ec71fcd(cx, fp.wrapping_add(36352), v340, a0, v332);
												v347 = fla((fp as u64).wrapping_add(45056), 80);
												cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(45056), &v340, 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v340, 80);
												v351 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v352 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(36352), v340, v344);
												v354 = bsl_r(v340, add_r(v333, v352), v333);
												v355 = bsl_r(v340, v351, v332);
												v356 = bic_r(v340, v307);
												(v331, v332, v333) = (v356, v355, v354);
												continue 'l56;
											} else {
												break 'b61;
											}
										} else {
											break 'b61;
										}
									}
									v336 = bsl_r(v308, v333, v306);
									v57 = v336;
									break 'b5;
								}
							} else {
								v57 = v306;
								break 'b5;
							}
						}
					} else {
						v57 = v279;
						break 'b5;
					}
				} else {
					v57 = v248;
					break 'b5;
				}
			} else {
				v57 = v136;
				break 'b5;
			}
		} else {
			v57 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v57;
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83eae694eaf2a6c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v26 = clt_r(a4, a3);
		v27 = and_r(v4, v26);
		v28 = any(&v27);
		if v28 {
			v30 = fla((fp as u64).wrapping_add(1280), 32);
			v32 = lda_u64_o(add64(a0, splat64(24u64 as u64)), v27);
			v33 = fla((fp as u64).wrapping_add(2304), 24);
			v34 = (l64(v32)[first(&v27) & 15] as u64);
			i60bf8bba5c24aafc(cx, fp.wrapping_add(8704), v27, v34, a4);
			v36 = fla((fp as u64).wrapping_add(11264), 24);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(11264), &v27, 24);
			cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2304), iota(0), 24), &v27, 24);
			v39 = fla((fp as u64).wrapping_add(7680), 32);
			v40 = add64(v39, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v27, 24);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u8(v27, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			stj_u32(v27, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
			v51 = v27;
			break 'b3;
		} else {
			v51 = v11;
			break 'b3;
		}
	}
	v52 = bic_r(v4, v51);
	v53 = any(&v52);
	if v53 {
		'b8: {
			v55 = sub_r(a4, a3);
			v57 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v61 = ceq_r(v55, splat(0u32 as u32));
			v62 = and_r(v52, v61);
			v63 = any(&v62);
			if v63 {
				v66 = fla((fp as u64).wrapping_add(1280), 32);
				v67 = 328u32.wrapping_add(v57);
				v68 = fla((fp as u64).wrapping_add(9472), 24);
				zrob((fp as u64).wrapping_add(9472), &v62, 24);
				stj_u64(v62, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
				v71 = fla((fp as u64).wrapping_add(9480), 24);
				stj_u32(v62, splat(328u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
				v73 = fla((fp as u64).wrapping_add(9484), 24);
				stj_u32(v62, splat(v67 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
				v75 = fla((fp as u64).wrapping_add(9488), 24);
				stj_u8(v62, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
				v77 = fla((fp as u64).wrapping_add(10240), 24);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v62, 24);
				v79 = fla((fp as u64).wrapping_add(2816), 24);
				cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(10240), &v62, 24);
				cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2816), iota(0), 24), &v62, 24);
				v82 = bsl_r(v62, splat(320u32 as u32), splat(4294967295u32 as u32));
				v83 = fla((fp as u64).wrapping_add(7680), 32);
				v84 = add64(v83, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v62, 24);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u8(v62, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				stj_u32(v62, v82, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
				v93 = orr_r(v51, v62);
				(v96, v97) = (v93, v82);
				break 'b8;
			} else {
				(v96, v97) = (v51, splat(4294967295u32 as u32));
				break 'b8;
			}
		}
		v98 = bic_r(v52, v96);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v102 = ceq_r(v55, splat(1u32 as u32));
				v103 = and_r(v98, v102);
				v104 = any(&v103);
				if v104 {
					v107 = fla((fp as u64).wrapping_add(1280), 32);
					v108 = 328u32.wrapping_add(v57);
					v109 = v108.wrapping_add(v59);
					v110 = fla((fp as u64).wrapping_add(9472), 24);
					zrob((fp as u64).wrapping_add(9472), &v103, 24);
					stj_u64(v103, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
					v113 = fla((fp as u64).wrapping_add(9480), 24);
					stj_u32(v103, splat(v108 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
					v115 = fla((fp as u64).wrapping_add(9484), 24);
					stj_u32(v103, splat(v109 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
					v117 = fla((fp as u64).wrapping_add(9488), 24);
					stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
					v119 = fla((fp as u64).wrapping_add(10240), 24);
					cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v103, 24);
					v121 = fla((fp as u64).wrapping_add(2816), 24);
					cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(10240), &v103, 24);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(2816), iota(0), 24), &v103, 24);
					v124 = bsl_r(v103, splat(324u32 as u32), v97);
					v125 = fla((fp as u64).wrapping_add(7680), 32);
					v126 = add64(v125, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v103, 24);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v103, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v103, v124, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					v135 = orr_r(v96, v103);
					v138 = v135;
					break 'b13;
				} else {
					v138 = v96;
					break 'b13;
				}
			}
			v139 = bic_r(v98, v138);
			v140 = any(&v139);
			if v140 {
				'b18: {
					v142 = sub_r(v55, splat(2u32 as u32));
					v143 = R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-1))));
					v145 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v143));
					v146 = and_r(v142, splat(1));
					v148 = add_r(v145, mul_r(splat(4u32 as u32), v146));
					v151 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v139, v148), 1);
					v152 = ceq_r(v146, splat(1u32 as u32));
					v153 = v152;
					v154 = bic_r(v139, v153);
					v156 = add_r(v145, bsl_r(v154, splat(0u32 as u32), splat(4u32 as u32)));
					v157 = ceq_r(v151, splat(4294967295u32 as u32));
					v158 = and_r(v157, splat(1));
					v163 = cne_r(bsl_r(v154, and_r(orr_r(v157, ceq_r(v151, splat(4294967294u32 as u32))), splat(1)), v158), R([vdupq_n_u32(0); 1]));
					v165 = ceq_r(v163, R([vdupq_n_u32(0); 1]));
					v166 = and_r(v139, v165);
					v167 = any(&v166);
					if v167 {
						v170 = fla((fp as u64).wrapping_add(1280), 32);
						v171 = fla((fp as u64).wrapping_add(9472), 24);
						zrob((fp as u64).wrapping_add(9472), &v166, 24);
						stj_u64(v166, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(9472)).wrapping_add(j as u64 * 24)) as *mut u8);
						v174 = fla((fp as u64).wrapping_add(9480), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9480)).wrapping_add(j as u64 * 24)) as *mut u8);
						v176 = fla((fp as u64).wrapping_add(9484), 24);
						stj_u32(v166, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9484)).wrapping_add(j as u64 * 24)) as *mut u8);
						v178 = fla((fp as u64).wrapping_add(9488), 24);
						stj_u8(v166, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(9488)).wrapping_add(j as u64 * 24)) as *mut u8);
						v180 = fla((fp as u64).wrapping_add(10240), 24);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(9472), &v166, 24);
						v182 = fla((fp as u64).wrapping_add(3840), 24);
						cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(10240), &v166, 24);
						cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), at((fp as u64).wrapping_add(3840), iota(0), 24), &v166, 24);
						v185 = fla((fp as u64).wrapping_add(7680), 32);
						v186 = add64(v185, splat64(0u64 as u64));
						cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v166, 24);
						stj_u8(v166, and_r(v163, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u8(v166, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						stj_u32(v166, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
						v195 = orr_r(v138, v166);
						v198 = v195;
						break 'b18;
					} else {
						v198 = v138;
						break 'b18;
					}
				}
				v199 = bic_r(v139, v198);
				v200 = any(&v199);
				if v200 {
					'b23: {
						v202 = fla((fp as u64).wrapping_add(3840), 56);
						v203 = fla((fp as u64).wrapping_add(5632), 56);
						v204 = (l64(a0)[first(&v199) & 15] as u64);
						v206 = eq64(a0, splat64(v204 as u64));
						v207 = bic_r(v199, v206);
						v208 = any(&v207);
						if v208 {
							id83644cb2c5ed06e(cx, fp.wrapping_add(8704), v199, a0, v143);
							v212 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						} else {
							ib6a5a5afa28a6e78(cx, fp.wrapping_add(8704), v199, v204, v143);
							v216 = fla((fp as u64).wrapping_add(12288), 56);
							cpyb((fp as u64).wrapping_add(5632), (fp as u64).wrapping_add(12288), &v199, 56);
							break 'b23;
						}
					}
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(5632), &v199, 56);
					v220 = and_r(v199, v153);
					v221 = bic_r(v199, v153);
					v222 = fla((fp as u64).wrapping_add(3890), 56);
					v223 = cne_r(ld_u8(((fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v224 = and_r(v223, splat(1));
					v225 = fla((fp as u64).wrapping_add(3888), 56);
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v229 = cne_r(bsl_r(v221, and_r(v226, splat(1)), v224), R([vdupq_n_u32(0); 1]));
					v230 = orr_r(v152, v157);
					v231 = fla((fp as u64).wrapping_add(1280), 32);
					cpy(at((fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v221, v202, add64(v202, splat64(24u64 as u64)))), &v199, 24);
					v235 = fla((fp as u64).wrapping_add(7680), 32);
					v236 = add64(v235, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(7680).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(1280).wrapping_add(0u64), iota(0), 32), &v199, 24);
					stj_u8(v199, and_r(v229, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u8(v199, and_r(v230, splat(1)), |j| (((fp as u64).wrapping_add(7680).wrapping_add(25u64)).wrapping_add(j as u64 * 32)) as *mut u8);
					stj_u32(v199, v156, |j| (((fp as u64).wrapping_add(7680).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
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
	} else {
		return ;
	}
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841510378bafd1e4(cx: Cx) {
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
	i326790175f6eafaa(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84210393076cf1b7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v153: bool;
	let mut v132: R<1>;
	let mut v157: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v192: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: u32;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v193: R<2>;
	let mut v195: u32;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u64;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v216: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: u64;
	let mut v224: u32;
	let mut v226: u32;
	let mut v227: u64;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v271: bool;
	let mut v245: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v273: R<1>;
	let mut v249: u64;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v258: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v274: u32;
	let mut v260: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	v12 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(14336);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(34816), v12);
	v69 = (fp as u64).wrapping_add(51712);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(34816), v12, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(34816), v12, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v93 = ceq_r(a30, splat(0u32 as u32));
			v94 = v93;
			v95 = and_r(v12, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 15] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(34816), v12, v66, v136);
			v138 = (fp as u64).wrapping_add(34816);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = icf4e1a1928d3c175(cx, fp.wrapping_add(41472), v12, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(34816), v12, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v153 = i26bf367cc1e72c2e(cx, fp.wrapping_add(34816), v12, v91, 2u32, ((428u32.wrapping_add(4u32.wrapping_mul((((v147 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v153)) {
				return ;
			} else {
				'b18: {
					v157 = (v92 == 0u32);
					if v157 {
						v161 = v93;
						break 'b18;
					} else {
						v161 = splat(if v157 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v162 = v161;
					v163 = and_r(v12, v162);
					v164 = any(&v163);
					if v164 {
						'b25: {
							v166 = fla((fp as u64).wrapping_add(22016), 16);
							v168 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v169 = icf4e1a1928d3c175(cx, fp.wrapping_add(34816), v163, v66, v168);
							v170 = fla((fp as u64).wrapping_add(35072), 16);
							zrob((fp as u64).wrapping_add(35072), &v163, 16);
							stj_u64(v163, splat64(v169 as u64), |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
							v173 = fla((fp as u64).wrapping_add(35080), 16);
							v175 = (((v169.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							stj_u32(v163, splat(v175 as u32), |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
							v177 = fla((fp as u64).wrapping_add(35840), 16);
							cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(35072), &v163, 16);
							v179 = fla((fp as u64).wrapping_add(22528), 16);
							cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35840), &v163, 16);
							cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(22528), &v163, 16);
							if v164 {
								v192 = 0u32;
								'l24: loop {
									'b31: {
										v193 = fla((fp as u64).wrapping_add(23296), 24);
										v195 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v198 = v195.wrapping_sub(4u32).wrapping_sub(8u32).wrapping_add(v192);
										v199 = (fp as u64).wrapping_add(24064);
										i9224481ae554addf(cx, fp.wrapping_add(34816), v163, v145, v198);
										v201 = (fp as u64).wrapping_add(37376);
										core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 24);
										cpy(at((fp as u64).wrapping_add(23296), iota(0), 24), [(v199 as u64); 16], &v163, 24);
										v204 = i7c25d9ae34aca245(cx, fp.wrapping_add(34816), v163, v193);
										v205 = i1781a0f3c2091295(cx, fp.wrapping_add(34816), v163, v166, v193, v204);
										if ((v192 == 7u32)) {
											v245 = 8u32;
											break 'b31;
										} else {
											if ((v192 == 6u32)) {
												v245 = 6u32;
												break 'b31;
											} else {
												v258 = v192.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
												v245 = v258;
												break 'b31;
											}
										}
									}
									v249 = v137.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v245)) as u64)));
									v251 = ceq_r(v205, splat(4294967295u32 as u32));
									v252 = bic_r(v163, v251);
									(((v249 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v252, v205, splat(0u32 as u32)))[last(&v163)] as u32));
									if v164 {
										v260 = v192.wrapping_add(1u32);
										if v164 {
											if ((v260 < 8u32)) {
												v192 = v260;
												continue 'l24;
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
							} else {
								break 'b25;
							}
						}
						v208 = (fp as u64).wrapping_add(23040);
						v209 = (fp as u64).wrapping_add(23808);
						i9224481ae554addf(cx, fp.wrapping_add(34816), v163, v145, 104u32);
						v211 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v211 as u64) as *const u8, (v209 as u64) as *mut u8, 24);
						core::ptr::copy((v209 as u64) as *const u8, (v208 as u64) as *mut u8, 24);
						v214 = i9656d3dcf12755e3(cx, fp.wrapping_add(34816), v163, v208);
						v215 = i1781a0f3c2091295(cx, fp.wrapping_add(34816), v163, v166, splat64(v208 as u64), v214);
						v216 = v137.wrapping_add(424u64);
						v218 = ceq_r(v215, splat(4294967295u32 as u32));
						v219 = bic_r(v163, v218);
						(((v216 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v219, v215, splat(0u32 as u32)))[last(&v163)] as u32));
						v222 = (fp as u64).wrapping_add(24832);
						v224 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v226 = v224.wrapping_sub(33u32).wrapping_add(7u32);
						v227 = (fp as u64).wrapping_add(25600);
						i9224481ae554addf(cx, fp.wrapping_add(34816), v163, v145, v226);
						core::ptr::copy((v211 as u64) as *const u8, (v227 as u64) as *mut u8, 24);
						core::ptr::copy((v227 as u64) as *const u8, (v222 as u64) as *mut u8, 24);
						v231 = i9656d3dcf12755e3(cx, fp.wrapping_add(34816), v163, v222);
						v232 = i1781a0f3c2091295(cx, fp.wrapping_add(34816), v163, v166, splat64(v222 as u64), v231);
						v233 = v137.wrapping_add(416u64);
						v235 = ceq_r(v232, splat(4294967295u32 as u32));
						v236 = bic_r(v163, v235);
						(((v233 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v236, v232, splat(0u32 as u32)))[last(&v163)] as u32));
						break 'b23;
					} else {
						break 'b23;
					}
				}
				v184 = fla((fp as u64).wrapping_add(22016), 176);
				v185 = fla((fp as u64).wrapping_add(27648), 176);
				i70b368e3d67bca07(cx, fp.wrapping_add(34816), v12, v66, v142, v145, v92);
				v187 = fla((fp as u64).wrapping_add(47104), 176);
				cpyb((fp as u64).wrapping_add(27648), (fp as u64).wrapping_add(47104), &v12, 176);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27648), &v12, 176);
				v190 = i94cded25c19c5478(cx, fp.wrapping_add(34816), v12, v66, v142, v92);
				(v268, v269, v270) = (v12, a30, splat(0u32 as u32));
				'l26: loop {
					'b36: {
						v271 = any(&v268);
						if v271 {
							v277 = clt_r(v269, splat(v190 as u32));
							v278 = and_r(v268, v277);
							v279 = any(&v278);
							if v279 {
								'b45: {
									v282 = cne_r(v269, splat(0u32 as u32));
									v283 = v282;
									v284 = and_r(v278, v283);
									v285 = any(&v284);
									if v285 {
										v288 = add64(v184, splat64(8u64 as u64));
										v289 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v290 = add64(v184, splat64(40u64 as u64));
										v291 = ld_u64(((fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v292 = i424c463a92d0c166(cx, fp.wrapping_add(35840), v284, v289, v290, v291, v269);
										v294 = bsl_r(v284, ceq_r(v292, splat(0u32 as u32)), v282);
										v297 = v294;
										break 'b45;
									} else {
										v297 = v282;
										break 'b45;
									}
								}
								'b50: {
									v298 = v297;
									v299 = and_r(v278, v298);
									v300 = any(&v299);
									if v300 {
										v302 = i8850ae88179e1e53(cx, fp.wrapping_add(35840), v299, v184, v269);
										v303 = bsl_r(v299, v302, v297);
										v306 = v303;
										break 'b50;
									} else {
										v306 = v297;
										break 'b50;
									}
								}
								v307 = v306;
								v308 = bic_r(v278, v307);
								v311 = bsl_r(v278, add_r(v270, bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32))), v270);
								if v279 {
									v313 = add_r(v269, splat(a31 as u32));
									(v268, v269, v270) = (v278, v313, v311);
									continue 'l26;
								} else {
									v273 = v311;
									break 'b36;
								}
							} else {
								v273 = v270;
								break 'b36;
							}
						} else {
							v273 = v270;
							break 'b36;
						}
					}
					v274 = ie3ed8bdeee11b1c9(cx, fp.wrapping_add(34816), v12, v273, a30, a31, a27);
					if v96 {
						(((v137.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v92)) as u64))) as u64)) as *mut u32).write_unaligned(v274);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8428801d0d590919(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: u64, a10: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v381: R<2>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: u64;
	let mut v387: u64;
	let mut v388: R<2>;
	let mut v15: R<1>;
	let mut v20: u32;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v391: u64;
	let mut v48: R<2>;
	let mut v389: u64;
	let mut v49: R<2>;
	let mut v390: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v145: R<2>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v165: R<2>;
	let mut v172: R<2>;
	let mut v179: R<2>;
	let mut v185: R<2>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v215: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v374: R<1>;
	let mut v378: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v248: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v267: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v367: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v369: u32;
	'b3: {
		v3 = k;
		v381 = fla((fp as u64).wrapping_add(0), 4);
		v382 = (fp as u64).wrapping_add(0);
		v383 = a9.wrapping_sub(v382);
		v384 = add64(v381, splat64(v383 as u64));
		v385 = fla((fp as u64).wrapping_add(0), 4);
		v386 = (fp as u64).wrapping_add(0);
		v387 = a10.wrapping_sub(v386);
		v388 = add64(v385, splat64(v387 as u64));
		v15 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v39 = add64(a0, splat64(180u64 as u64));
		v40 = lda_u32(v39, v3);
		v41 = i9713e780f8a96329(cx, fp.wrapping_add(25088), v3, a0, v40, a8, splat(2u32 as u32));
		v42 = lda_u32(v39, v3);
		v43 = i9713e780f8a96329(cx, fp.wrapping_add(25088), v3, a0, v42, a8, splat(3u32 as u32));
		v44 = i3f147a6eed717e34(cx, fp.wrapping_add(17408), v3, a0, a1, a2, a5, a6, a7, a8);
		v45 = id2c629805bb178b7(cx, fp.wrapping_add(17408), v3, a0, a1, a2, a5, a6, a7, a8);
		v46 = fla((fp as u64).wrapping_add(12544), 4);
		v391 = (fp as u64).wrapping_add(12544);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v48 = fla((fp as u64).wrapping_add(12032), 4);
		v389 = (fp as u64).wrapping_add(12032);
		v49 = fla((fp as u64).wrapping_add(12288), 4);
		v390 = (fp as u64).wrapping_add(12288);
		v50 = i75d8ad2a76de0847(cx, fp.wrapping_add(17408), v3, a0, a1, a2, a3, a4, a5, a6, a7, a8, v45, v389, v390);
		v51 = v50;
		v52 = and_r(v3, v51);
		v53 = bic_r(v3, v51);
		v54 = any(&v52);
		if v54 {
			v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r))));
			v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r))));
			v58 = i4e4809f0e1028dd1(cx, fp.wrapping_add(17408), v52, a1, v44, v45, v56, v57, v391);
			v61 = v58;
			break 'b3;
		} else {
			v61 = splat(v20 as u32);
			break 'b3;
		}
	}
	'b6: {
		v62 = bsl_r(v53, splat(4294967295u32 as u32), v61);
		v64 = ceq_r(v62, splat(4294967295u32 as u32));
		v65 = and_r(v3, v64);
		v66 = any(&v65);
		if v66 {
			v69 = ceq_r(v45, splat(0u32 as u32));
			v70 = bic_r(v65, v69);
			v73 = i8913067cf82366b4(cx, fp.wrapping_add(17408), v65, a1, v44, bsl_r(v70, sub_r(v45, splat(1u32 as u32)), splat(0u32 as u32)));
			v75 = ceq_r(v73, splat(4294967295u32 as u32));
			v76 = bic_r(v65, v75);
			v77 = bsl_r(v76, splat(11u32 as u32), splat(10u32 as u32));
			(v80, v81) = (v65, v77);
			break 'b6;
		} else {
			(v80, v81) = (v15, splat(v20 as u32));
			break 'b6;
		}
	}
	'b11: {
		v82 = bic_r(v3, v80);
		v83 = any(&v82);
		if v83 {
			'b12: {
				v85 = sub_r(v45, splat(1u32 as u32));
				v86 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r))));
				v87 = i6a701bbff9ec83a9(cx, fp.wrapping_add(17408), v82, a1, v86);
				v88 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r))));
				v94 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v88)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
				v95 = and_r(v94, splat(255u32 as u32));
				v97 = cne_r(v62, splat(0u32 as u32));
				v98 = and_r(v82, v97);
				v99 = any(&v98);
				if v99 {
					v104 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r))));
					v105 = add_r(splat(1u32 as u32), v62);
					v107 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v104));
					v112 = lda_u32_o(add64(a1, cat_w(add_r(v107, mul_r(splat(4u32 as u32), v105)), R([vdupq_n_u32(0); 1]))), v98);
					v115 = bsl_r(v98, and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v95);
					v118 = bsl_r(v98, and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v85);
					v120 = bsl_r(v98, R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v122 = and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v125 = and_r(v87, clt_r(v122, splat(2u32 as u32)));
					v126 = bic_r(v98, v125);
					v129 = bsl_r(v98, bsl_r(v126, v122, sub_r(splat(1u32 as u32), v122)), v85);
					(v132, v133, v134, v135) = (v118, v115, v120, v129);
					break 'b12;
				} else {
					(v132, v133, v134, v135) = (v85, v95, splat(528u32 as u32), v85);
					break 'b12;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v82, splat(9u32 as u32));
			v145 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32_o(v145, v82, (lo::<1, 2>(v44)));
			v152 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v153 = add_r(v132, splat(1u32 as u32));
			sta_u32_o(v152, v82, v153);
			sta_u32_o(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v82, v133);
			v165 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32_o(v165, v82, (lo::<1, 2>(v41)));
			v172 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32_o(v172, v82, (lo::<1, 2>(v43)));
			v179 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v179, v82, splat(4294967295u32 as u32));
			v185 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(a4, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v185, v82, splat(0u32 as u32));
			(v188, v189, v190, v191, v192, v193) = (v82, 0u32, splat(4294967295u32 as u32), v81, v80, splat(0u32 as u32));
			'l13: loop {
				'b18: {
					v194 = any(&v188);
					if v194 {
						v204 = cle_r(splat(v189 as u32), v132);
						v205 = and_r(v188, v204);
						v206 = any(&v205);
						if v206 {
							'b25: {
								v209 = add_r(a4, splat(8u32 as u32));
								v210 = 4u32.wrapping_mul(v189);
								v211 = add_r(v209, splat(v210 as u32));
								v215 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), v211)), R([vdupq_n_u32(0); 1])));
								sta_u32(v215, v205, splat(0u32 as u32));
								v218 = ceq_r(splat(v189 as u32), v132);
								v219 = bic_r(v205, v218);
								v222 = bsl_r(v219, and_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((v210 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v223 = fla((fp as u64).wrapping_add(16384), 8);
								stj_u64(v205, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384)).wrapping_add(j as u64 * 8)) as *mut u8);
								v226 = cne_r(v222, splat(15u32 as u32));
								v227 = and_r(v205, v226);
								v228 = any(&v227);
								if v228 {
									'b28: {
										v231 = bic_r(v227, v218);
										v232 = any(&v231);
										if v232 {
											'b31: {
												v243 = ceq_r(v222, splat(14u32 as u32));
												v244 = bic_r(v231, v243);
												v245 = any(&v244);
												if v245 {
													v259 = and_r(v87, clt_r(v222, splat(2u32 as u32)));
													v260 = bic_r(v244, v259);
													v263 = bsl_r(v244, bsl_r(v260, v222, sub_r(splat(1u32 as u32), v222)), v85);
													v266 = v263;
													break 'b31;
												} else {
													v266 = v85;
													break 'b31;
												}
											}
											v267 = bsl_r(v231, v266, v135);
											v248 = v267;
											break 'b28;
										} else {
											v248 = v135;
											break 'b28;
										}
									}
									v249 = ib063d27bd782be86(cx, fp.wrapping_add(17408), v227, a0, a1, a2, a5, a6, a7, a8, v248, v223);
									v250 = bsl_r(v227, v249, splat(7u32 as u32));
									v252 = ceq_r(v250, splat(254u32 as u32));
									v253 = and_r(v227, v252);
									v254 = bsl_r(v253, splat(0u32 as u32), v250);
									stj_u64(v253, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384)).wrapping_add(j as u64 * 8)) as *mut u8);
									v235 = v254;
									break 'b25;
								} else {
									v235 = splat(7u32 as u32);
									break 'b25;
								}
							}
							'b34: {
								v237 = ceq_r(v235, splat(1u32 as u32));
								v238 = and_r(v205, v237);
								v239 = bic_r(v205, v237);
								v240 = any(&v238);
								if v240 {
									v269 = ld64n((fp as u64).wrapping_add(16384) as u64);
									v270 = i6a8c9787362dcf76(cx, fp.wrapping_add(17408), v238, a1, a3, v211, v269);
									v272 = cne_r(v270, splat(4294967295u32 as u32));
									v273 = and_r(v238, v272);
									v274 = bic_r(v238, v272);
									v275 = bsl_r(v273, splat(2u32 as u32), v235);
									v281 = lda_u32(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v270, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v273);
									v282 = bsl_r(v273, v281, splat(0u32 as u32));
									v283 = any(&v274);
									if v283 {
										'b39: {
											v308 = and_r(v274, v218);
											v309 = bic_r(v274, v218);
											v310 = any(&v308);
											if v310 {
												v313 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
												v314 = bsl_r(v308, v313, v190);
												v315 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
												{ let v = add_r(v315, splat(1u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v308, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v383 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
												v320 = bsl_r(v308, orr_r(orr_r(v314, splat(64768u32 as u32)), splat(0u32 as u32)), v282);
												(v323, v324) = (v320, v314);
												break 'b39;
											} else {
												(v323, v324) = (v282, v190);
												break 'b39;
											}
										}
										v325 = bsl_r(v309, splat(11u32 as u32), v191);
										v326 = orr_r(v192, v309);
										(v286, v287, v288, v289, v290) = (v275, v325, v326, v323, v324);
										break 'b34;
									} else {
										(v286, v287, v288, v289, v290) = (v275, v191, v192, v282, v190);
										break 'b34;
									}
								} else {
									(v286, v287, v288, v289, v290) = (v235, v191, v192, splat(0u32 as u32), v190);
									break 'b34;
								}
							}
							'b40: {
								v292 = ceq_r(v286, splat(6u32 as u32));
								v293 = and_r(v239, v292);
								v294 = bic_r(v239, v292);
								v296 = cne_r(splat(v189 as u32), v132);
								v297 = and_r(v293, v296);
								v298 = bsl_r(v297, splat(11u32 as u32), v287);
								v299 = orr_r(v288, v297);
								v301 = ceq_r(v286, splat(0u32 as u32));
								v302 = and_r(v294, v301);
								v303 = bsl_r(v302, splat(8u32 as u32), v298);
								v304 = orr_r(v299, v302);
								v305 = bic_r(v205, v304);
								v306 = any(&v305);
								if v306 {
									v328 = ceq_r(v286, splat(2u32 as u32));
									v330 = orr_r(v328, ceq_r(v286, splat(4u32 as u32)));
									v332 = orr_r(v330, ceq_r(v286, splat(5u32 as u32)));
									v335 = orr_r(v332, ceq_r(v286, splat(7u32 as u32)));
									v336 = and_r(v305, v335);
									v339 = bsl_r(v336, orr_r(v193, splat(1u32.wrapping_shl(v189 as u32) as u32)), v193);
									sta_u32(v215, v305, v286);
									sta_u32(add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v305, v289);
									v351 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v352 = ld64n((fp as u64).wrapping_add(16384) as u64);
									sta_u32(v351, v305, (lo::<1, 2>(v352)));
									v359 = add64(a1, cat_w(add_r(a3, mul_r(splat(4u32 as u32), add_r(v211, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v360 = ld64n((fp as u64).wrapping_add(16384) as u64);
									sta_u32(v359, v305, (lo::<1, 2>(shr64(v360, (32u64 as u32) % 64))));
									v367 = v339;
									break 'b40;
								} else {
									v367 = v193;
									break 'b40;
								}
							}
							if v306 {
								v369 = v189.wrapping_add(1u32);
								(v188, v189, v190, v191, v192, v193) = (v305, v369, v290, v303, v304, v367);
								continue 'l13;
							} else {
								(v196, v197, v198, v199) = (v304, v290, v367, v303);
								break 'b18;
							}
						} else {
							(v196, v197, v198, v199) = (v192, v190, v193, v191);
							break 'b18;
						}
					} else {
						(v196, v197, v198, v199) = (v192, v190, v193, v191);
						break 'b18;
					}
				}
				v200 = bic_r(v82, v196);
				v201 = any(&v200);
				if v201 {
					sta_u32(v179, v200, v197);
					sta_u32(v185, v200, v198);
					v374 = add_r(a4, splat(8u32 as u32));
					{ let v = add_r(v374, mul_r(splat(4u32 as u32), v153)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v387 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v200, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v387 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v378 = bsl_r(v200, splat(0u32 as u32), v199);
					v102 = v378;
					break 'b11;
				} else {
					v102 = v199;
					break 'b11;
				}
			}
		} else {
			v102 = v81;
			break 'b11;
		}
	}
	return v102;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i842c4194bf9e8a95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v69: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v87: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v237: u64;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v239: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v57: u32;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v241: u64;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v243: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: bool;
	let mut v199: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v205: R<1>;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v231: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				'b9: {
					v23 = fla((fp as u64).wrapping_add(18944), 4);
					v24 = (v22 as u64);
					v26 = add64(a0, splat64(v24.wrapping_mul(80u64) as u64));
					v27 = fla((fp as u64).wrapping_add(19200), 4);
					v28 = (l64(v26)[first(&v3) & 15] as u64);
					v30 = eq64(v26, splat64(v28 as u64));
					v31 = bic_r(v3, v30);
					v32 = any(&v31);
					if v32 {
						ibfcfbd2991122351(cx, fp.wrapping_add(19968), v3, v26, a2);
						v37 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(23552), &v3, 8);
						break 'b9;
					} else {
						ie1014a349a701eee(cx, fp.wrapping_add(19968), v3, v28, a2);
						v41 = fla((fp as u64).wrapping_add(23552), 4);
						cpyw((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(23552), &v3, 8);
						break 'b9;
					}
				}
				cpyw((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(19200), &v3, 8);
				v45 = fla((fp as u64).wrapping_add(1536), 4);
				v46 = v24.wrapping_mul(4u64);
				v237 = v46.wrapping_shl(5u64 as u32);
				v47 = add64(v45, splat64(v237 as u64));
				v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(18944)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let v = v48; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v237 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v50 = fla((fp as u64).wrapping_add(9984), 4);
				v239 = v46.wrapping_shl(5u64 as u32);
				v51 = add64(v50, splat64(v239 as u64));
				v52 = fla((fp as u64).wrapping_add(19072), 4);
				v53 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(19072)).wrapping_add(0) as *const u32).add(16 * r))));
				{ let v = v53; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v3, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v239 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v55 = any(&v3);
				if v55 {
					v57 = v22.wrapping_add(1u32);
					if v55 {
						if ((v57 < a1)) {
							v22 = v57;
							continue 'l3;
						} else {
							(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v65, v66, v67, v68) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b12: {
			v69 = any(&v65);
			if v69 {
				if v20 {
					(v71, v72, v73) = (v65, 0u32, splat(4294967295u32 as u32));
					'l15: loop {
						'b29: {
							v74 = fla((fp as u64).wrapping_add(1536), 4);
							v75 = (v72 as u64);
							v76 = v75.wrapping_mul(4u64);
							v241 = v76.wrapping_shl(5u64 as u32);
							v77 = add64(v74, splat64(v241 as u64));
							v78 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
							v79 = fla((fp as u64).wrapping_add(9984), 4);
							v243 = v76.wrapping_shl(5u64 as u32);
							v81 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984).wrapping_add((v243 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
							v82 = clt_r(v78, v81);
							v83 = v82;
							v84 = and_r(v71, v83);
							v85 = any(&v84);
							if v85 {
								'b35: {
									v101 = ceq_r(v73, splat(4294967295u32 as u32));
									v102 = v101;
									v103 = bic_r(v84, v102);
									v104 = any(&v103);
									if v104 {
										v115 = add64(a0, splat64(v75.wrapping_mul(80u64) as u64));
										v116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536).wrapping_add((v241 as u64))).wrapping_add(0) as *const u32).add(16 * r))));
										v117 = cat_w(v73, R([vdupq_n_u32(0); 1]));
										v119 = add64(a0, mul64(v117, splat64(80u64 as u64)));
										v120 = mul64(v117, splat64(4u64 as u64));
										v122 = lda_u32(add64(v74, shl64(v120, (5u64 as u32) % 64)), v103);
										v123 = i182622343d44986a(cx, fp.wrapping_add(19968), v103, v115, v116, v119, v122);
										v124 = bsl_r(v103, v123, v101);
										v127 = v124;
										break 'b35;
									} else {
										v127 = v101;
										break 'b35;
									}
								}
								v128 = bsl_r(v84, v127, v82);
								v107 = v128;
								break 'b29;
							} else {
								v107 = v82;
								break 'b29;
							}
						}
						v108 = v107;
						v109 = and_r(v71, v108);
						v110 = bsl_r(v109, splat(v72 as u32), v73);
						v111 = bic_r(v71, v66);
						v112 = any(&v111);
						if v112 {
							v130 = v72.wrapping_add(1u32);
							if v112 {
								if ((v130 < a1)) {
									(v71, v72, v73) = (v111, v130, v110);
									continue 'l15;
								} else {
									v87 = v110;
									break 'b12;
								}
							} else {
								v87 = v110;
								break 'b12;
							}
						} else {
							v87 = v110;
							break 'b12;
						}
					}
				} else {
					v87 = splat(4294967295u32 as u32);
					break 'b12;
				}
			} else {
				v87 = splat(4294967295u32 as u32);
				break 'b12;
			}
		}
		'b24: {
			v88 = bic_r(v65, v66);
			v90 = ceq_r(v87, splat(4294967295u32 as u32));
			v91 = and_r(v88, v90);
			v92 = bsl_r(v91, v67, v68);
			v93 = orr_r(v66, v91);
			v94 = bic_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				'b32: {
					v138 = fla((fp as u64).wrapping_add(1536), 4);
					v139 = cat_w(v87, R([vdupq_n_u32(0); 1]));
					v140 = mul64(v139, splat64(4u64 as u64));
					v141 = add64(v138, shl64(v140, (5u64 as u32) % 64));
					v142 = lda_u32(v141, v94);
					{ let v = add_r(v142, splat(1u32 as u32)); sta_u32(v141, v94, v); }
					v146 = add64(a0, mul64(v139, splat64(80u64 as u64)));
					v148 = cne_r(lda_u8(add64(v146, splat64(64u64 as u64)), v94), R([vdupq_n_u32(0); 1]));
					v149 = v148;
					v150 = and_r(v94, v149);
					v151 = any(&v150);
					if v151 {
						'b38: {
							v158 = fla((fp as u64).wrapping_add(19968), 80);
							cpy(at((fp as u64).wrapping_add(19968), iota(0), 80), l64(v146), &v150, 80);
							v160 = fla((fp as u64).wrapping_add(20028), 80);
							v161 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v163 = ceq_r(v161, splat(4294967295u32 as u32));
							v164 = bic_r(v150, v163);
							v165 = any(&v164);
							if v165 {
								v175 = ld_u32(((fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v176 = i48914bcf376cec16(cx, fp.wrapping_add(23552), v164, v158, v142, v175);
								v177 = bsl_w(v164, v176, splat64((0i64 as i64) as u64));
								v180 = v177;
								break 'b38;
							} else {
								v180 = splat64((0i64 as i64) as u64);
								break 'b38;
							}
						}
						v182 = bsl_r(v150, ne64(v180, a2), v148);
						v168 = v182;
						break 'b32;
					} else {
						v168 = v148;
						break 'b32;
					}
				}
				v169 = v168;
				v170 = and_r(v94, v169);
				v171 = bic_r(v94, v170);
				v172 = bic_r(v171, v93);
				v173 = any(&v172);
				if v173 {
					v184 = i5235f2a068b465e3(cx, fp.wrapping_add(19968), v172, a0, v87, a2, v142);
					v185 = v184;
					v186 = and_r(v172, v185);
					v187 = orr_r(v170, v186);
					v188 = bic_r(v172, v187);
					v189 = bic_r(v188, v93);
					v190 = any(&v189);
					if v190 {
						'b50: {
							if ((a3 != 0u64)) {
								(v201, v202) = (v189, 0u32);
								'l49: loop {
									'b55: {
										v203 = any(&v201);
										if v203 {
											v217 = lda_u32(add64(v146, splat64(56u64 as u64)), v201);
											v219 = clt_r(splat(v202 as u32), v217);
											v220 = and_r(v201, v219);
											v221 = any(&v220);
											if v221 {
												v224 = add_r(a4, v67);
												v225 = i48914bcf376cec16(cx, fp.wrapping_add(19968), v220, v146, v142, splat(v202 as u32));
												ie240f68871c3129d(cx, fp.wrapping_add(19968), v220, a3, v224, v202, v225);
												v227 = bic_r(v220, v93);
												v228 = any(&v227);
												if v228 {
													v231 = v202.wrapping_add(1u32);
													(v201, v202) = (v227, v231);
													continue 'l49;
												} else {
													break 'b55;
												}
											} else {
												break 'b55;
											}
										} else {
											break 'b55;
										}
									}
									v205 = add_r(a4, v67);
									v207 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v208 = mul_r(splat(4u32 as u32), v205);
									{ let i = words1(v208); stj_u32(v189, splat(a5 as u32), |j| ((0u64.wrapping_add((v207 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									icf39a6dbb1dff9f0(cx, fp.wrapping_add(21504), v189, a3, v205, a5);
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						v199 = bsl_r(v189, add_r(v67, splat(1u32 as u32)), v67);
						v154 = v199;
						break 'b24;
					} else {
						v154 = v67;
						break 'b24;
					}
				} else {
					v154 = v67;
					break 'b24;
				}
			} else {
				v154 = v67;
				break 'b24;
			}
		}
		v155 = bic_r(v65, v93);
		v156 = any(&v155);
		if v156 {
			(v65, v66, v67, v68) = (v155, v93, v154, v92);
			continue 'l4;
		} else {
			return v92;
		}
	}
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i844193717e9a71af(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(21504), v10);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(21504), v10, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(21504), v10, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(16u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = icf4e1a1928d3c175(cx, fp.wrapping_add(21504), v95, v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = icf4e1a1928d3c175(cx, fp.wrapping_add(21504), v95, v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words1(v86); stj_u64(v95, mul64(mul64(v116, v116), v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8445819991f0af2a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v16 as u64))) as *const u32, v19.0[r], v12.0[r])));
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
						continue 'l1;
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
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `made_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8459758af7d94add(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v3 = k;
		v14 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), a2));
		v15 = add_r(v14, splat(8u32 as u32));
		v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v15), 1);
		v19 = add_r(v14, splat(12u32 as u32));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v19), 1);
		v24 = ceq_r(v18, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(328u32 as u32), v18);
			v30 = add_r(v29, v22);
			v31 = fla((fp as u64).wrapping_add(3840), 24);
			zrob((fp as u64).wrapping_add(3840), &v26, 24);
			stj_u64(v26, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(3840)).wrapping_add(j as u64 * 24)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(3848), 24);
			stj_u32(v26, v29, |j| (((fp as u64).wrapping_add(3848)).wrapping_add(j as u64 * 24)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(3852), 24);
			stj_u32(v26, v30, |j| (((fp as u64).wrapping_add(3852)).wrapping_add(j as u64 * 24)) as *mut u8);
			v38 = fla((fp as u64).wrapping_add(3856), 24);
			stj_u8(v26, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(3856)).wrapping_add(j as u64 * 24)) as *mut u8);
			v40 = fla((fp as u64).wrapping_add(4608), 24);
			cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(3840), &v26, 24);
			v42 = fla((fp as u64).wrapping_add(1792), 24);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(4608), &v26, 24);
			cpy(l64(a3), at((fp as u64).wrapping_add(1792), iota(0), 24), &v26, 24);
			v45 = bsl_r(v26, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v45;
			break 'b3;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v48;
}

/// `enc_join`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8463db912b3b0f0c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: i64;
	let mut v66: i64;
	let mut v67: i64;
	let mut v68: bool;
	let mut v75: i64;
	let mut v76: i64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v80: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v81: bool;
	let mut v87: u32;
	let mut v187: i64;
	let mut v185: i64;
	let mut v90: i64;
	let mut v94: i64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: i64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: i64;
	let mut v122: u32;
	let mut v135: i64;
	let mut v194: i64;
	let mut v191: i64;
	let mut v192: i64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: i64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v252: u64;
	let mut v140: i64;
	let mut v256: u32;
	let mut v145: i64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v151: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v166: u64;
	let mut v172: bool;
	let mut v170: bool;
	let mut v173: bool;
	let mut v175: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v43 = (fp as u64).wrapping_add(13056);
		v44 = v43.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (fp as u64).wrapping_add(22016);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (fp as u64).wrapping_add(15872);
		core::ptr::copy((v46 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
		core::ptr::copy((v51 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v43.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v42);
		v57 = (fp as u64).wrapping_add(16384);
		core::ptr::copy((v46 as u64) as *const u8, (v57 as u64) as *mut u8, 16);
		core::ptr::copy((v57 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		if ((0u32 < v37)) {
			(v62, v63, v64, v65, v66, v67, v68) = (0u32, 0u64, 0u32, (9223372036854775807i64 as i64), v42, v42, false);
			'l3: loop {
				'b9: {
					v70 = v39.wrapping_add(v62.wrapping_mul(v41));
					v72 = v37.wrapping_sub(v62.wrapping_mul(128u32));
					if ((128u32 < v72)) {
						v87 = 128u32;
						break 'b9;
					} else {
						v87 = v72;
						break 'b9;
					}
				}
				'b15: {
					v90 = (((v35.wrapping_add(((v70 as u64))) as u64)) as *const i64).read_unaligned();
					v94 = (((v35.wrapping_add(((v70.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v95 = (fp as u64).wrapping_add(18432);
					v99 = (((v35.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v99);
					v101 = (fp as u64).wrapping_add(18440);
					v105 = (((v35.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v101 as u64)) as *mut i64).write_unaligned(v105);
					v107 = (fp as u64).wrapping_add(18944);
					v111 = (((v35.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v107 as u64)) as *mut u64).write_unaligned(v111);
					v113 = (fp as u64).wrapping_add(18952);
					v117 = (((v35.wrapping_add(((v70.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v113 as u64)) as *mut i64).write_unaligned(v117);
					v122 = (((v35.wrapping_add(((v70.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v35.wrapping_add(((v70.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v63);
					(((v35.wrapping_add(((v70.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v64);
					if ((v90 < v65)) {
						v135 = v90;
						break 'b15;
					} else {
						v135 = v65;
						break 'b15;
					}
				}
				'b21: {
					if ((v94 > v66)) {
						v140 = v94;
						break 'b21;
					} else {
						v140 = v66;
						break 'b21;
					}
				}
				'b25: {
					if ((v90 > v67)) {
						v145 = v90;
						break 'b25;
					} else {
						v145 = v67;
						break 'b25;
					}
				}
				'b28: {
					v146 = (fp as u64).wrapping_add(19712);
					i25b1a21f9f44782c(cx, fp.wrapping_add(21504), v4, v44, v95);
					v148 = (fp as u64).wrapping_add(23040);
					core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 16);
					core::ptr::copy((v146 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
					v151 = (fp as u64).wrapping_add(20224);
					ia48b1d6214d755d2(cx, fp.wrapping_add(21504), v4, v54, v107);
					core::ptr::copy((v148 as u64) as *const u8, (v151 as u64) as *mut u8, 16);
					core::ptr::copy((v151 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
					v156 = v64.wrapping_add(((v122 & 65535u32)));
					v157 = (v87 as u64);
					v158 = (v94 as u64);
					v161 = (v158.wrapping_sub(((v90 as u64))).leading_zeros() as u64);
					v166 = v63.wrapping_add(v157.wrapping_mul(((64u32.wrapping_sub(((v161 as u32))) as u64))));
					if v68 {
						v172 = v68;
						break 'b28;
					} else {
						v170 = (v122.wrapping_shr(16u32 as u32) != 0u32);
						v172 = v170;
						break 'b28;
					}
				}
				v173 = any(&v4);
				if v173 {
					v175 = v62.wrapping_add(1u32);
					if v173 {
						if ((v175.wrapping_mul(128u32) < v37)) {
							(v62, v63, v64, v65, v66, v67, v68) = (v175, v166, v156, v135, v140, v145, v172);
							continue 'l3;
						} else {
							(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
							break 'b4;
						}
					} else {
						(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
						break 'b4;
					}
				} else {
					(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
					break 'b4;
				}
			}
		} else {
			(v75, v76, v77, v78, v79, v80) = ((9223372036854775807i64 as i64), v42, 0u64, 0u32, v42, false);
			break 'b4;
		}
	}
	'b10: {
		v81 = (v37 == 0u32);
		if v81 {
			v187 = (0i64 as i64);
			break 'b10;
		} else {
			v185 = ic73295af7723425e(cx, fp.wrapping_add(21504), v4, a0, a1, 0u32);
			v187 = v185;
			break 'b10;
		}
	}
	'b16: {
		if v81 {
			v194 = (0i64 as i64);
			break 'b16;
		} else {
			v191 = ic73295af7723425e(cx, fp.wrapping_add(21504), v4, a0, a1, v37.wrapping_sub(1u32));
			v192 = i5e311a1e5bed1cc4(cx, fp.wrapping_add(21504), v4, v187, v191, v37);
			v194 = v192;
			break 'b16;
		}
	}
	'b22: {
		(((v35.wrapping_add(((a2 as u64))) as u64)) as *mut i64).write_unaligned(v75);
		(((v35.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned(v76);
		v204 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v205 = (fp as u64).wrapping_add(13096);
		v206 = (((v205 as u64)) as *const u64).read_unaligned();
		(((v204 as u64)) as *mut u64).write_unaligned(v206);
		v210 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v211 = (fp as u64).wrapping_add(13104);
		v212 = (((v211 as u64)) as *const i64).read_unaligned();
		(((v210 as u64)) as *mut i64).write_unaligned(v212);
		v216 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v217 = (fp as u64).wrapping_add(13112);
		v218 = (((v217 as u64)) as *const u64).read_unaligned();
		(((v216 as u64)) as *mut u64).write_unaligned(v218);
		v222 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v223 = (fp as u64).wrapping_add(13120);
		v224 = (((v223 as u64)) as *const i64).read_unaligned();
		(((v222 as u64)) as *mut i64).write_unaligned(v224);
		(((v35.wrapping_add(((a2.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v77);
		(((v35.wrapping_add(((a2.wrapping_add(56u32) as u64))) as u64)) as *mut u32).write_unaligned(v78);
		(((v35.wrapping_add(((a2.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((v35.wrapping_add(((a2.wrapping_add(64u32) as u64))) as u64)) as *mut i64).write_unaligned(v79);
		(((v35.wrapping_add(((a2.wrapping_add(72u32) as u64))) as u64)) as *mut i64).write_unaligned(v187);
		(((v35.wrapping_add(((a2.wrapping_add(80u32) as u64))) as u64)) as *mut i64).write_unaligned(v194);
		v252 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v80 {
			v256 = 1u32;
			break 'b22;
		} else {
			v256 = 0u32;
			break 'b22;
		}
	}
	(((v252 as u64)) as *mut u32).write_unaligned(v256);
	return ;
}

