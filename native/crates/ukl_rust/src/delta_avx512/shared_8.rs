//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `house_probe_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i242583ff51bb11b8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v9: R<1>;
	let mut v42: u32;
	let mut v57: i64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<1>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v129: R<1>;
	let mut v156: u32;
	let mut v158: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v173: R<1>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v174: u32;
	let mut v195: R<1>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v205: u32;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v258: R<2>;
	let mut v260: u32;
	let mut v261: R<2>;
	let mut v273: R<2>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v265: R<1>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v312: R<1>;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v322: R<1>;
	let mut v277: u32;
	let mut v285: u32;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v286: u32;
	let mut v287: R<2>;
	let mut v291: u64;
	let mut v292: R<1>;
	let mut v329: u32;
	let mut v302: u32;
	v9 = k;
	v42 = 0u32;
	v57 = 0i64;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(8704);
	v64 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v91 = ceq_r(a30, splat(0u32 as u32));
			v92 = and_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words1(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 15] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			'b16: {
				v132 = (cx.fp as u64).wrapping_add(20992);
				core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
				v134 = (cx.fp as u64).wrapping_add(30464);
				core::ptr::copy((v63 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, v134, v137);
				v139 = (((v80 as u64)) as *const u64).read_unaligned();
				v141 = v138.wrapping_add(((v139 as u64)));
				v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v63, v143);
				v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v63, v146);
				v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v149 < v151)) {
					v156 = v149;
					break 'b16;
				} else {
					v156 = v151;
					break 'b16;
				}
			}
			'b19: {
				v158 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v160 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v158 < v160)) {
					v165 = v158;
					break 'b19;
				} else {
					v165 = v160;
					break 'b19;
				}
			}
			(v167, v168, v169, v170) = (v9, a30, splat(v42 as u32), splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v171 = any(&v167);
					if v171 {
						v177 = clt_r(v168, splat(v156 as u32));
						v178 = and_r(v167, v177);
						v179 = any(&v178);
						if v179 {
							v182 = (cx.fp as u64).wrapping_add(21000);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = i59e7a205eb5b6d20(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v178, v63, v144, v147, v165, v183, v168);
							v185 = v184;
							v186 = and_r(v178, v185);
							v187 = bic_r(v178, v185);
							v189 = bsl_r(v187, splat(0u32 as u32), bsl_r(v186, splat(1u32 as u32), v169));
							v191 = bsl_r(v178, add_r(v170, v189), v170);
							if v179 {
								v195 = bsl_r(v178, add_r(v168, splat(a31 as u32)), v168);
								(v167, v168, v169, v170) = (v178, v195, v189, v191);
								continue 'l20;
							} else {
								v173 = v191;
								break 'b25;
							}
						} else {
							v173 = v170;
							break 'b25;
						}
					} else {
						v173 = v170;
						break 'b25;
					}
				}
				'b30: {
					v174 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v9, v173, a30, a31, a27);
					if v93 {
						v198 = a28.wrapping_add(0u64);
						v199 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v92, v147, v174);
						(((v198 as u64)) as *mut u32).write_unaligned(v199);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v205 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(v207, v208, v209, v210, v211, v212) = (v9, 0u32, splat(v42 as u32), splat(0u32 as u32), splat64(v57 as u64), splat(v42 as u32));
				'l31: loop {
					v213 = any(&v207);
					if v213 {
						v216 = splat(if ((v208 < v156)) { u32::MAX } else { 0 });
						v217 = and_r(v207, v216);
						v218 = any(&v217);
						if v218 {
							'b38: {
								v221 = add_r(splat(v208 as u32), a30);
								v222 = clt_r(v221, splat(v156 as u32));
								v223 = v222;
								v224 = and_r(v217, v223);
								v225 = any(&v224);
								if v225 {
									v228 = (cx.fp as u64).wrapping_add(21000);
									v229 = (((v228 as u64)) as *const u32).read_unaligned();
									v230 = i59e7a205eb5b6d20(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v224, v63, v144, v147, v165, v229, v221);
									v231 = bsl_r(v224, v230, v222);
									v234 = v231;
									break 'b38;
								} else {
									v234 = v222;
									break 'b38;
								}
							}
							'b43: {
								v235 = v234;
								v236 = and_r(v217, v235);
								v237 = bic_r(v217, v235);
								v239 = bsl_r(v237, splat(0u32 as u32), bsl_r(v236, splat(1u32 as u32), v209));
								v240 = fla((cx.fp as u64).wrapping_add(28416), 8);
								v241 = fla((cx.fp as u64).wrapping_add(28672), 8);
								iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v217, v239, a30, a31, a27);
								v243 = fla((cx.fp as u64).wrapping_add(33280), 8);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(33280), &v217, 8);
								cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(28672), &v217, 8);
								v246 = cne_r(v239, splat(0u32 as u32));
								v249 = and_r(v246, splat(if ((v205 != 4294967295u32)) { u32::MAX } else { 0 }));
								v250 = and_r(v217, v249);
								v251 = any(&v250);
								if v251 {
									'b45: {
										v253 = add_r(splat(v205 as u32), v210);
										v254 = ld_u32(((cx.fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
										v255 = add_r(v253, v254);
										if v251 {
											(v260, v261) = (0u32, v211);
											'l44: loop {
												v263 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v221));
												v264 = 8u32.wrapping_mul(v260);
												v265 = add_r(v263, splat(v264 as u32));
												v268 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v250, v265), 1);
												v270 = bsl_w(v250, v268, v261);
												ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v250, v147, v255, v260, v270);
												if v251 {
													v277 = v260.wrapping_add(1u32);
													if v251 {
														if ((v277 < 4u32)) {
															(v260, v261) = (v277, v270);
															continue 'l44;
														} else {
															v273 = v270;
															break 'b45;
														}
													} else {
														v273 = v270;
														break 'b45;
													}
												} else {
													v273 = v270;
													break 'b45;
												}
											}
										} else {
											v273 = v211;
											break 'b45;
										}
									}
									'b56: {
										if v251 {
											v285 = 0u32;
											'l55: loop {
												v286 = 4u32.wrapping_add(v285);
												v287 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v250, v141, v221, v285);
												ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v250, v147, v255, v286, v287);
												if v251 {
													v302 = v285.wrapping_add(1u32);
													if v251 {
														if ((v302 < 3u32)) {
															v285 = v302;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									v291 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v292 = mul_r(splat(4u32 as u32), v255);
									{ let i = words1(v292); stj_u32(v250, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v291 as u64)).wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i31e84124dfe3934c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v250, v147, v255, (1i64 as i32));
									v258 = v273;
									break 'b43;
								} else {
									v258 = v211;
									break 'b43;
								}
							}
							'b52: {
								if v225 {
									v312 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v221)), splat(32u32 as u32));
									v314 = add64(splat64(v144 as u64), cat_w(v312, R([vdupq_n_u32(0); 1])));
									v315 = and_r(v224, v249);
									v316 = bic_r(v224, v249);
									v318 = bsl_r(v316, splat(0u32 as u32), bsl_r(v315, splat(1u32 as u32), v212));
									{ let i = words1(v312); stj_u32(v224, v318, |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v322 = v318;
									break 'b52;
								} else {
									v322 = v212;
									break 'b52;
								}
							}
							v323 = fla((cx.fp as u64).wrapping_add(28420), 8);
							v324 = ld_u32(((cx.fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
							v326 = bsl_r(v217, add_r(v210, v324), v210);
							if v218 {
								v329 = if any(&v217) { v208.wrapping_add(a31) } else { v208 };
								(v207, v208, v209, v210, v211, v212) = (v217, v329, v239, v326, v258, v322);
								continue 'l31;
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
	}
}

/// `k0_pass_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24374bed76498735(cx: Cx) {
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
	icc53d83e9854af1a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i247e42d831d8ac00(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(100352);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v112 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v66, v69, true);
				v114 = fla((cx.fp as u64).wrapping_add(102912), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(102912), &v99, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v99, 208);
				v117 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v119);
				v121 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v122 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v123 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v120, v122);
				v125 = fla((cx.fp as u64).wrapping_add(86528), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(86528), &v99, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v99, 64);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v128);
				v130 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v132 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v52, v132);
				v134 = fla((cx.fp as u64).wrapping_add(83456), 64);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v136 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v138 = lda_u32(add64(v136, splat64(4u64 as u64)), v99);
				v139 = fla((cx.fp as u64).wrapping_add(40960), 104);
				idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v99, v133, v111, v138);
				v141 = fla((cx.fp as u64).wrapping_add(109056), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(109056), &v99, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v99, 104);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v99, 64);
				v146 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(0u64 as u64)), v99);
				v150 = lda_u32(add64(v144, splat64(24u64 as u64)), v99);
				v152 = clt_r(v150, v148);
				v153 = bic_r(v99, v152);
				v154 = bsl_r(v153, splat(0u32 as u32), v148);
				v156 = clt_r(v80, v154);
				v157 = and_r(v99, v156);
				v158 = bic_r(v99, v156);
				v159 = any(&v157);
				if v159 {
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v157, 64);
					v163 = fla((cx.fp as u64).wrapping_add(85504), 16);
					v164 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v157, v164, |j| (((cx.fp as u64).wrapping_add(85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v166 = fla((cx.fp as u64).wrapping_add(85512), 16);
					v167 = fla((cx.fp as u64).wrapping_add(83480), 64);
					v168 = ld_u32(((cx.fp as u64).wrapping_add(83480)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v157, v168, |j| (((cx.fp as u64).wrapping_add(85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v170 = fla((cx.fp as u64).wrapping_add(85516), 16);
					v171 = fla((cx.fp as u64).wrapping_add(83500), 64);
					v172 = ld_u32(((cx.fp as u64).wrapping_add(83500)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v157, v172, |j| (((cx.fp as u64).wrapping_add(85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v174 = fla((cx.fp as u64).wrapping_add(86016), 16);
					cpyb((cx.fp as u64).wrapping_add(86016), (cx.fp as u64).wrapping_add(85504), &v157, 16);
					v176 = fla((cx.fp as u64).wrapping_add(44544), 16);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(86016), &v157, 16);
					v178 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v179 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(33300), 64);
					v183 = ld_u32(((cx.fp as u64).wrapping_add(33300)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v157, 64);
					v185 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v187 = lda_u32(add64(v185, splat64(0u64 as u64)), v157);
					v188 = (((cx.fp as u64).wrapping_add(33296).wrapping_add(first(&v157) as u64 * 64)) as *const u32).read_unaligned();
					ic7a31dc2ac8ac342(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v157, v176, v178, 24u32, v179, v188, v183, v187, v80);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v192 = any(&v158);
			if v192 {
				v194 = fla((cx.fp as u64).wrapping_add(54016), 472);
				i2616944cffc7453f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111, v129);
				v196 = fla((cx.fp as u64).wrapping_add(120320), 472);
				cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(120320), &v158, 472);
				v198 = fla((cx.fp as u64).wrapping_add(45056), 280);
				ie542bfb0eb21f330(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v130, v194, v129);
				v200 = fla((cx.fp as u64).wrapping_add(111104), 280);
				cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(111104), &v158, 280);
				v202 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v203 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v204 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v205 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v206 = fla((cx.fp as u64).wrapping_add(37660), 104);
				v207 = ld_u32(((cx.fp as u64).wrapping_add(37660)) as *const u8, iota(0), 104);
				v208 = fla((cx.fp as u64).wrapping_add(69120), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111);
				v210 = fla((cx.fp as u64).wrapping_add(98816), 216);
				cpyb((cx.fp as u64).wrapping_add(69120), (cx.fp as u64).wrapping_add(98816), &v158, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(69120)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(76032), 216);
				i50228387161a5d49(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v111);
				cpyb((cx.fp as u64).wrapping_add(76032), (cx.fp as u64).wrapping_add(98816), &v158, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpyb((cx.fp as u64).wrapping_add(83456), (cx.fp as u64).wrapping_add(33280), &v158, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v158);
				v223 = mul_r(v218, v222);
				i9b69036c39e1cfb8(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v158, v198, v202, 32u32, v203, v205, v207, v223, sub_r(v80, v154));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2484a82123fb0365(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i57ec2382684f90b3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i248f9523d9d4ffae(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v41: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v54: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v75: R<1>;
	'b4: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40) = (v29, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
			'l3: loop {
				'b9: {
					v41 = any(&v36);
					if v41 {
						v49 = clt_r(v37, splat(a3 as u32));
						v50 = and_r(v36, v49);
						v51 = any(&v50);
						if v51 {
							v54 = add64(v16, splat64(8u64 as u64));
							v58 = lda_u16(add64(v54, cat_w(mul_r(splat(2u32 as u32), v37), R([vdupq_n_u32(0); 1]))), v50);
							v60 = bsl_r(v50, v58, v38);
							v64 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v50, v37), 4);
							v66 = cne_r(v60, v64);
							v67 = and_r(v50, v66);
							v68 = bsl_r(v67, splat(if false { u32::MAX } else { 0 }), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v50, v69);
							v71 = any(&v70);
							if v71 {
								v75 = bsl_r(v70, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40) = (v70, v75, v60, v68, v69);
								continue 'l3;
							} else {
								(v43, v44) = (v69, v68);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v29, v43);
				v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v44);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i249e2351b5464f02(cx: Cx) {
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
	i44669fe107b8a809(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i24f58c8f044f0781(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(a2)[first(&v36) & 15] as u32);
			v39 = i8badc6a6cf92ea70(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `k0_index_for`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2518f02a26a37d22(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v20: u32;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: bool;
	'b3: {
		v2 = k;
		v10 = (((a0.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		if ((v11 == 0u32)) {
			v20 = 0u32;
			break 'b3;
		} else {
			v18 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = v18;
			break 'b3;
		}
	}
	'b6: {
		v22 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		if ((a1 == 0u32)) {
			v35 = v20;
			break 'b6;
		} else {
			v28 = 2u32.wrapping_mul(v23.wrapping_add(a1));
			if ((v28 <= v20)) {
				v35 = v20;
				break 'b6;
			} else {
				'b11: {
					if ((v20 > 16u32.checked_div(2u32).unwrap_or(0))) {
						v37 = 2u32.wrapping_mul(v20);
						v40 = v37;
						break 'b11;
					} else {
						v40 = 16u32;
						break 'b11;
					}
				}
				if ((v28 > v40)) {
					v43 = v40;
					'l14: loop {
						v44 = v43.wrapping_mul(2u32);
						v45 = any(&v2);
						if v45 {
							if ((v28 > v44)) {
								v43 = v44;
								continue 'l14;
							} else {
								v35 = v44;
								break 'b6;
							}
						} else {
							v35 = v44;
							break 'b6;
						}
					}
				} else {
					v35 = v40;
					break 'b6;
				}
			}
		}
	}
	return v35;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25296106a26fdeb5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v129: u64;
	let mut v130: i32;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i7d9c2ec58ce56695(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, a3, v65, 0u32);
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v129 = a6.wrapping_add(((v124.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64)));
							v130 = (v122 as i32);
							(((v129 as u64)) as *mut i32).write_unaligned(v130);
							i92626e20853078dd(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253c10dbddb747fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v24: R<1>;
	let mut v29: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v82: u32;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v187: R<1>;
	let mut v167: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v214: u32;
	let mut v222: u32;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v246: u32;
	v24 = k;
	v29 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			sta_u32(add64(a2, splat64((((v50 as u64)).wrapping_mul(4u64)) as u64)), v24, splat(0u32 as u32));
			v55 = any(&v24);
			if v55 {
				v82 = v50.wrapping_add(1u32);
				if v55 {
					if ((v82 < 34u32)) {
						v50 = v82;
						continue 'l1;
					} else {
						v57 = v82;
						break 'b6;
					}
				} else {
					v57 = v82;
					break 'b6;
				}
			} else {
				v57 = v50;
				break 'b6;
			}
		}
		'b11: {
			v58 = add64(a2, splat64(4u64 as u64));
			v60 = lda_u32(add64(a0, splat64(24u64 as u64)), v24);
			sta_u32(v58, v24, v60);
			sta_u32(add64(a2, splat64(76u64 as u64)), v24, splat(255u32 as u32));
			sta_u32(add64(a2, splat64(80u64 as u64)), v24, splat(14641u32 as u32));
			v66 = add64(a2, splat64(92u64 as u64));
			v68 = lda_u32(add64(a0, splat64(16u64 as u64)), v24);
			sta_u32(v66, v24, v68);
			v70 = add64(a2, splat64(100u64 as u64));
			v72 = lda_u32(add64(a0, splat64(12u64 as u64)), v24);
			sta_u32(v70, v24, add_r(v72, splat(1u32 as u32)));
			v76 = lda_u32(add64(a0, splat64(0u64 as u64)), v24);
			v77 = ceq_r(v76, splat(1414548820u32 as u32));
			v78 = v77;
			v79 = and_r(v24, v78);
			v80 = any(&v79);
			if v80 {
				v91 = lda_u32(add64(a0, splat64(4u64 as u64)), v79);
				v93 = bsl_r(v79, ceq_r(v91, splat(927092801u32 as u32)), v77);
				v96 = v93;
				break 'b11;
			} else {
				v96 = v77;
				break 'b11;
			}
		}
		'b14: {
			v97 = v96;
			v98 = and_r(v24, v97);
			v99 = bic_r(v24, v97);
			v100 = any(&v98);
			if v100 {
				v102 = add64(a0, splat64(60u64 as u64));
				v103 = lda_u32(v102, v98);
				v104 = ceq_r(v103, splat(1u32 as u32));
				sta_u32(add64(a2, splat64(12u64 as u64)), v98, splat(17u32 as u32));
				v107 = add64(a2, splat64(20u64 as u64));
				v109 = lda_u32(add64(a0, splat64(32u64 as u64)), v98);
				sta_u32(v107, v98, v109);
				v111 = add64(a2, splat64(24u64 as u64));
				v113 = lda_u32(add64(a0, splat64(36u64 as u64)), v98);
				sta_u32(v111, v98, v113);
				v115 = add64(a2, splat64(28u64 as u64));
				v117 = lda_u32(add64(a0, splat64(56u64 as u64)), v98);
				sta_u32(v115, v98, v117);
				v119 = add64(a2, splat64(32u64 as u64));
				v120 = lda_u32(v102, v98);
				sta_u32(v119, v98, v120);
				v122 = add64(a2, splat64(36u64 as u64));
				v124 = lda_u32(add64(a0, splat64(64u64 as u64)), v98);
				sta_u32(v122, v98, v124);
				v126 = add64(a2, splat64(40u64 as u64));
				v127 = v104;
				v128 = bic_r(v98, v127);
				sta_u32(v126, v98, bsl_r(v128, splat(15u32 as u32), splat(12u32 as u32)));
				v131 = add64(a2, splat64(44u64 as u64));
				sta_u32(v131, v98, bsl_r(v128, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
				v134 = add64(a2, splat64(96u64 as u64));
				v136 = lda_u32(add64(a0, splat64(40u64 as u64)), v98);
				sta_u32(v134, v98, v136);
				v139 = lda_u32(add64(a0, splat64(48u64 as u64)), v98);
				v140 = bsl_r(v98, v139, splat(v57 as u32));
				v143 = v140;
				break 'b14;
			} else {
				v143 = splat(v57 as u32);
				break 'b14;
			}
		}
		'b19: {
			v144 = any(&v99);
			if v144 {
				'b21: {
					v147 = lda_u8(add64(a0, splat64(36u64 as u64)), v99);
					v148 = v147;
					v150 = lda_u8(add64(a0, splat64(37u64 as u64)), v99);
					v151 = v150;
					v153 = lda_u8(add64(a0, splat64(38u64 as u64)), v99);
					v154 = v153;
					v156 = orr_r(v148, R(core::array::from_fn(|r| vshlq_u32(v151.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))))));
					v158 = orr_r(v156, R(core::array::from_fn(|r| vshlq_u32(v154.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v160 = lda_u8(add64(a0, splat64(10u64 as u64)), v99);
					v163 = orr_r(v158, R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))))));
					if v144 {
						(v175, v176) = (0u32, v163);
						'l20: loop {
							v180 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v175) as u64)) as u64)), v99);
							v181 = v180;
							v183 = 16u32.wrapping_add(4u32.wrapping_mul(v175));
							v185 = orr_r(v176, R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32((((v183 as u32) % 32) as i32))))));
							if v144 {
								v214 = v175.wrapping_add(1u32);
								if v144 {
									if ((v214 < 4u32)) {
										(v175, v176) = (v214, v185);
										continue 'l20;
									} else {
										v187 = v185;
										break 'b21;
									}
								} else {
									v187 = v185;
									break 'b21;
								}
							} else {
								v187 = v185;
								break 'b21;
							}
						}
					} else {
						v187 = v163;
						break 'b21;
					}
				}
				'b32: {
					sta_u32(add64(a2, splat64(12u64 as u64)), v99, splat(16u32 as u32));
					sta_u32(add64(a2, splat64(16u64 as u64)), v99, v187);
					v192 = add64(a2, splat64(20u64 as u64));
					v194 = lda_u32(add64(a0, splat64(44u64 as u64)), v99);
					sta_u32(v192, v99, v194);
					sta_u32(add64(a2, splat64(24u64 as u64)), v99, splat(1u32 as u32));
					v198 = add64(a2, splat64(28u64 as u64));
					v199 = add_r(splat(1u32 as u32), v148);
					sta_u32(v198, v99, v199);
					v201 = add64(a2, splat64(32u64 as u64));
					v202 = add_r(v199, v151);
					sta_u32(v201, v99, v202);
					v204 = add64(a2, splat64(36u64 as u64));
					sta_u32(v204, v99, add_r(v202, v154));
					v207 = add64(a2, splat64(40u64 as u64));
					v209 = lda_u32(add64(a0, splat64(40u64 as u64)), v99);
					sta_u32(v207, v99, v209);
					if v144 {
						(v222, v223) = (0u32, splat(v29 as u32));
						'l31: loop {
							v227 = add64(a2, splat64((((11u32.wrapping_add(v222) as u64)).wrapping_mul(4u64)) as u64));
							v232 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v222)) as u64)) as u64)), v99);
							v233 = bsl_r(v99, v232, v223);
							sta_u32(v227, v99, v233);
							if v144 {
								v246 = v222.wrapping_add(1u32);
								if v144 {
									if ((v246 < 8u32)) {
										(v222, v223) = (v246, v233);
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				v236 = add64(a2, splat64(96u64 as u64));
				v238 = lda_u32(add64(a0, splat64(80u64 as u64)), v99);
				sta_u32(v236, v99, v238);
				v241 = lda_u32(add64(a0, splat64(84u64 as u64)), v99);
				v242 = bsl_r(v99, v241, v143);
				v166 = v242;
				break 'b19;
			} else {
				v166 = v143;
				break 'b19;
			}
		}
		'b28: {
			v167 = add64(a2, splat64(120u64 as u64));
			v170 = lt64(cat_w(v166, R([vdupq_n_u32(0); 1])), a1);
			v171 = and_r(v24, v170);
			v172 = bic_r(v24, v170);
			v173 = any(&v171);
			if v173 {
				v256 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v166, splat(7u32 as u32)).0[r], vdupq_n_s32(-3)))), splat(8u32 as u32));
				v259 = v256;
				break 'b28;
			} else {
				v259 = splat(v29 as u32);
				break 'b28;
			}
		}
		sta_u32(v167, v24, bsl_r(v172, splat(0u32 as u32), v259));
		return ;
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i253dfe854a0b065c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u64;
	let mut v80: u32;
	let mut v86: u32;
	let mut v119: u32;
	let mut v122: i64;
	let mut v125: i32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: i64;
	let mut v138: i32;
	let mut v142: u32;
	let mut v143: u32;
	let mut v145: i64;
	let mut v148: i32;
	let mut v152: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: u32;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v277: R<1>;
	let mut v103: u32;
	let mut v111: u32;
	let mut v162: u32;
	let mut v165: i64;
	let mut v168: i32;
	let mut v173: u32;
	let mut v174: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v306: R<1>;
	let mut v307: u64;
	let mut v308: u64;
	let mut v310: u64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v320: R<1>;
	let mut v321: u32;
	let mut v322: u64;
	let mut v324: u64;
	let mut v326: R<1>;
	let mut v328: u32;
	let mut v329: u32;
	let mut v336: R<1>;
	let mut v337: u32;
	let mut v341: u32;
	let mut v342: u64;
	let mut v344: u64;
	let mut v347: R<1>;
	let mut v348: u32;
	let mut v351: bool;
	let mut v178: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v353: R<1>;
	let mut v357: R<1>;
	let mut v355: R<1>;
	let mut v376: u64;
	let mut v377: u64;
	let mut v379: u64;
	let mut v380: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v399: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v405: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u64;
	let mut v414: u32;
	let mut v415: u32;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v424: u64;
	let mut v426: u64;
	let mut v429: u32;
	let mut v430: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v211: u64;
	let mut v213: bool;
	let mut v243: u32;
	let mut v358: u32;
	let mut v434: u64;
	let mut v435: i64;
	let mut v436: i64;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v361: R<1>;
	let mut v365: R<1>;
	let mut v363: R<1>;
	let mut v440: i64;
	let mut v441: u64;
	let mut v442: i64;
	let mut v509: bool;
	let mut v824: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: u64;
	let mut v846: u64;
	let mut v847: u32;
	let mut v848: R<1>;
	let mut v852: R<1>;
	let mut v853: u32;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: u64;
	let mut v866: u64;
	let mut v868: u64;
	let mut v870: u32;
	let mut v871: u32;
	let mut v872: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v366: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v370: bool;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v455: u64;
	let mut v458: u64;
	let mut v460: u64;
	let mut v463: u32;
	let mut v464: u32;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: u64;
	let mut v475: u64;
	let mut v477: u64;
	let mut v479: u64;
	let mut v481: u64;
	let mut v483: u64;
	let mut v485: u64;
	let mut v487: u32;
	let mut v782: R<1>;
	let mut v786: R<1>;
	let mut v791: u32;
	let mut v792: u32;
	let mut v793: u32;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: bool;
	let mut v827: u32;
	let mut v879: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v881: bool;
	let mut v234: u32;
	let mut v373: R<1>;
	let mut v511: R<2>;
	let mut v521: R<2>;
	let mut v513: u64;
	let mut v514: u64;
	let mut v515: u64;
	let mut v516: u64;
	let mut v519: R<2>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v889: R<1>;
	let mut v891: u32;
	let mut v895: R<1>;
	let mut v896: u32;
	let mut v904: u64;
	let mut v906: u32;
	let mut v907: bool;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v810: u32;
	let mut v811: u32;
	let mut v812: u32;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v818: R<1>;
	let mut v949: R<1>;
	let mut v911: R<1>;
	let mut v526: bool;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: R<1>;
	let mut v952: u32;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v918: u64;
	let mut v919: u32;
	let mut v920: u64;
	let mut v921: u32;
	let mut v928: R<1>;
	let mut v929: u32;
	let mut v937: u64;
	let mut v939: u32;
	let mut v940: u32;
	let mut v941: bool;
	let mut v945: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<2>;
	let mut v556: R<2>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v557: R<1>;
	let mut v558: bool;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v582: bool;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v596: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v653: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v604: u32;
	let mut v605: u32;
	let mut v612: R<1>;
	let mut v613: u32;
	let mut v614: u64;
	let mut v615: u32;
	let mut v616: u32;
	let mut v619: u64;
	let mut v622: u64;
	let mut v626: u32;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<2>;
	let mut v593: R<1>;
	let mut v656: u32;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v630: R<2>;
	let mut v640: R<2>;
	let mut v632: u64;
	let mut v633: u64;
	let mut v634: u64;
	let mut v635: u64;
	let mut v638: R<2>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v641: R<2>;
	let mut v644: R<2>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v649: R<1>;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				'b10: {
					v76 = any(&v9);
					if v76 {
						v86 = 0u32;
						'l9: loop {
							v87 = (cx.fp as u64).wrapping_add(12544);
							i20178be831e93d94(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v86);
							v89 = (cx.fp as u64).wrapping_add(62464);
							core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
							v91 = (cx.fp as u64).wrapping_add(57344);
							core::ptr::copy((v50 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
							v93 = (cx.fp as u64).wrapping_add(57392);
							v94 = (((v93 as u64)) as *const u32).read_unaligned();
							i37b61555ca98c660(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v86).wrapping_mul(128u32)));
							if v76 {
								v103 = v86.wrapping_add(1u32);
								if v76 {
									if ((v103 < 2u32)) {
										v86 = v103;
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
				if v76 {
					v111 = v75.wrapping_add(1u32);
					if v76 {
						if ((v111 < v55)) {
							v75 = v111;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v57 == 2u32)) {
		v119 = v80.wrapping_add(8u32);
		v122 = (((v119 & ((!3u32)))) as i64);
		v125 = (((a1.wrapping_add(((v119 as u64))) as u64)) as *const i32).read_unaligned();
		v129 = (v122.wrapping_add((((v125 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v155, v156, v157, v158, v159) = (v9, 0u32, v19, v19, v20);
			'l19: loop {
				'b38: {
					v162 = v129.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v165 = (((v162 & ((!7u32)))) as i64);
					v168 = (((base_on(&v155, (a1.wrapping_add(((v162 as u64))) as u64)) as u64)) as *const i32).read_unaligned();
					v173 = if any(&v155) { ((v165.wrapping_add((((v168 as i64)).wrapping_mul((8i64 as i64)))) as u32)) } else { v157 };
					v174 = any(&v155);
					if v174 {
						if ((0u32 < v61)) {
							(v178, v179, v180, v181) = (v155, 0u32, v158, v159);
							'l45: loop {
								'b66: {
									v183 = v173.wrapping_add(v179.wrapping_mul(64u32));
									v184 = (cx.fp as u64).wrapping_add(57344);
									if any(&v178) { core::ptr::copy((v50 as u64) as *const u8, (v184 as u64) as *mut u8, 104); }
									v186 = (cx.fp as u64).wrapping_add(57384);
									v187 = (((base_on(&v178, (v186 as u64)) as u64)) as *const u32).read_unaligned();
									v188 = (cx.fp as u64).wrapping_add(57440);
									v189 = (((base_on(&v178, (v188 as u64)) as u64)) as *const u32).read_unaligned();
									v196 = if any(&v178) { v187.wrapping_add(v156.wrapping_mul(v189).wrapping_add(v179).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)) } else { v180 };
									v197 = (cx.fp as u64).wrapping_add(67840);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v51, v196);
									v199 = (cx.fp as u64).wrapping_add(76288);
									if any(&v178) { core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 88); }
									v201 = (cx.fp as u64).wrapping_add(59904);
									i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v197, 4294967295u32);
									v203 = (cx.fp as u64).wrapping_add(88064);
									if any(&v178) { core::ptr::copy((v203 as u64) as *const u8, (v201 as u64) as *mut u8, 248); }
									v205 = (cx.fp as u64).wrapping_add(57856);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v178, v201);
									v207 = (cx.fp as u64).wrapping_add(85504);
									if any(&v178) { core::ptr::copy((v207 as u64) as *const u8, (v205 as u64) as *mut u8, 64); }
									v209 = (cx.fp as u64).wrapping_add(70656);
									if any(&v178) { core::ptr::copy((v205 as u64) as *const u8, (v209 as u64) as *mut u8, 64); }
									v211 = (cx.fp as u64).wrapping_add(13312);
									if any(&v178) { core::ptr::copy((v209 as u64) as *const u8, (v211 as u64) as *mut u8, 64); }
									v213 = id424b9894f949f7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v178, a1, v50, v183, v211, 0u32, v156, 0u32, v179, a2);
									if ((!v213)) {
										v226 = orr_r(v181, v178);
										v229 = v226;
										break 'b66;
									} else {
										v229 = v181;
										break 'b66;
									}
								}
								v230 = bic_r(v178, v229);
								v231 = any(&v230);
								if v231 {
									v234 = if any(&v230) { v179.wrapping_add(1u32) } else { v179 };
									if v231 {
										if ((v234 < v61)) {
											(v178, v179, v180, v181) = (v230, v234, v196, v229);
											continue 'l45;
										} else {
											(v216, v217) = (v229, v196);
											break 'b38;
										}
									} else {
										(v216, v217) = (v229, v196);
										break 'b38;
									}
								} else {
									(v216, v217) = (v229, v196);
									break 'b38;
								}
							}
						} else {
							(v216, v217) = (v159, v158);
							break 'b38;
						}
					} else {
						(v216, v217) = (v159, v158);
						break 'b38;
					}
				}
				v218 = bic_r(v155, v216);
				v219 = any(&v218);
				if v219 {
					v243 = if any(&v218) { v156.wrapping_add(1u32) } else { v156 };
					if v219 {
						if ((v243 < v59)) {
							(v155, v156, v157, v158, v159) = (v218, v243, v173, v217, v216);
							continue 'l19;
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
		'b21: {
			v132 = v80.wrapping_add(32u32);
			v133 = (!7u32);
			v135 = (((v132 & v133)) as i64);
			v138 = (((a1.wrapping_add(((v132 as u64))) as u64)) as *const i32).read_unaligned();
			v142 = (v135.wrapping_add((((v138 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v143 = v80.wrapping_add(40u32);
			v145 = (((v143 & v133)) as i64);
			v148 = (((a1.wrapping_add(((v143 as u64))) as u64)) as *const i32).read_unaligned();
			v152 = (v145.wrapping_add((((v148 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v9, splat(0u32 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l20: loop {
					'b51: {
						v274 = add_r(splat(v142 as u32), mul_r(v252, splat(136u32 as u32)));
						if ((v57 == 3u32)) {
							'b48: {
								v306 = add_r(splat(v55 as u32), v252);
								v307 = (cx.fp as u64).wrapping_add(13568);
								v308 = (cx.fp as u64).wrapping_add(57344);
								if any(&v251) { core::ptr::copy((v50 as u64) as *const u8, (v308 as u64) as *mut u8, 104); }
								v310 = (cx.fp as u64).wrapping_add(57384);
								v311 = (((base_on(&v251, (v310 as u64)) as u64)) as *const u32).read_unaligned();
								v312 = (cx.fp as u64).wrapping_add(57440);
								v313 = (((base_on(&v251, (v312 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = bsl_r(v251, add_r(splat(v311 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v313 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v253);
								v321 = (words1(v320)[first(&v251) & 15] as u32);
								v322 = (cx.fp as u64).wrapping_add(17664);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v51, v321);
								v324 = (cx.fp as u64).wrapping_add(60928);
								if any(&v251) { core::ptr::copy((v324 as u64) as *const u8, (v322 as u64) as *mut u8, 88); }
								v326 = add_r(splat(v59 as u32), v306);
								if any(&v251) { core::ptr::copy((v50 as u64) as *const u8, (v308 as u64) as *mut u8, 104); }
								v328 = (((base_on(&v251, (v310 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = (((base_on(&v251, (v312 as u64)) as u64)) as *const u32).read_unaligned();
								v336 = bsl_r(v251, add_r(splat(v328 as u32), mul_r(add_r(mul_r(add_r(mul_r(v326, splat(v329 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v254);
								v337 = (words1(v336)[first(&v251) & 15] as u32);
								v341 = (((base_on(&v251, (v51.wrapping_add(((v337.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v342 = (cx.fp as u64).wrapping_add(15616);
								i648aca7013b06351(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v322, v341);
								v344 = (cx.fp as u64).wrapping_add(80896);
								if any(&v251) { core::ptr::copy((v344 as u64) as *const u8, (v342 as u64) as *mut u8, 64); }
								if any(&v251) { core::ptr::copy((v342 as u64) as *const u8, (v307 as u64) as *mut u8, 64); }
								v347 = add_r(v274, splat(8u32 as u32));
								v348 = (((base_on(&v251, (v307 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v348 == 5u32)) {
									v353 = bsl_r(v251, splat(2u32 as u32), v255);
									v357 = v353;
									break 'b48;
								} else {
									v355 = bsl_r(v251, splat(0u32 as u32), v255);
									v357 = v355;
									break 'b48;
								}
							}
							'b69: {
								v358 = (((base_on(&v251, (v307 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v358 == 5u32)) {
									v361 = bsl_r(v251, v306, v256);
									v365 = v361;
									break 'b69;
								} else {
									v363 = bsl_r(v251, splat(0u32 as u32), v256);
									v365 = v363;
									break 'b69;
								}
							}
							v366 = (words1(v347)[first(&v251) & 15] as u32);
							v367 = (words1(v357)[first(&v251) & 15] as u32);
							v368 = (words1(v252)[first(&v251) & 15] as u32);
							v369 = (words1(v365)[first(&v251) & 15] as u32);
							v370 = id424b9894f949f7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a1, v50, v366, v307, v367, v368, v369, 0u32, a2);
							if ((!v370)) {
								v373 = orr_r(v257, v251);
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v373, v320, v336, v357, v365, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							} else {
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v320, v336, v357, v365, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							}
						} else {
							v351 = any(&v251);
							if v351 {
								'b62: {
									v376 = (cx.fp as u64).wrapping_add(13312);
									v377 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
									v379 = (cx.fp as u64).wrapping_add(57384);
									v380 = (((v379 as u64)) as *const u32).read_unaligned();
									v381 = (cx.fp as u64).wrapping_add(57440);
									v382 = (((v381 as u64)) as *const u32).read_unaligned();
									v389 = bsl_r(v251, add_r(splat(v380 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v382 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v258);
									v390 = (words1(v389)[first(&v251) & 15] as u32);
									v391 = (cx.fp as u64).wrapping_add(67840);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v51, v390);
									v393 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
									v395 = (cx.fp as u64).wrapping_add(59904);
									i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v391, 4294967295u32);
									v397 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
									v399 = (cx.fp as u64).wrapping_add(57856);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v251, v395);
									v401 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
									v403 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									v405 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v403 as u64) as *const u8, (v405 as u64) as *mut u8, 64);
									core::ptr::copy((v405 as u64) as *const u8, (v376 as u64) as *mut u8, 64);
									v408 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v376 as u64) as *const u8, (v408 as u64) as *mut u8, 64);
									v410 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v376 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
									v412 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
									v414 = (((v379 as u64)) as *const u32).read_unaligned();
									v415 = (((v381 as u64)) as *const u32).read_unaligned();
									v422 = bsl_r(v251, add_r(splat(v414 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v415 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v259);
									v423 = (words1(v422)[first(&v251) & 15] as u32);
									v424 = (cx.fp as u64).wrapping_add(25344);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v51, v423);
									v426 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v426 as u64) as *const u8, (v424 as u64) as *mut u8, 88);
									core::ptr::copy((v424 as u64) as *const u8, (v412 as u64) as *mut u8, 88);
									v429 = (words1(v252)[first(&v251) & 15] as u32);
									v430 = i635c1768af713e8a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v49, v59, v429);
									if ((v63 > 16u32)) {
										v434 = (cx.fp as u64).wrapping_add(22536);
										v435 = (((v434 as u64)) as *const i64).read_unaligned();
										v436 = (((v412 as u64)) as *const i64).read_unaligned();
										if ((v435 >= v436)) {
											v440 = (((v434 as u64)) as *const i64).read_unaligned();
											v441 = (v440 as u64);
											v442 = (((v412 as u64)) as *const i64).read_unaligned();
											if ((v441.wrapping_sub(((v442 as u64))) >= 262144u64)) {
												'b93: {
													v448 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(1u32);
													v451 = (cx.fp as u64).wrapping_add(28932);
													(((v451 as u64)) as *mut u32).write_unaligned(3u32);
													v453 = (cx.fp as u64).wrapping_add(28936);
													(((v453 as u64)) as *mut u32).write_unaligned(4u32);
													v455 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v455 as u64) as *mut u8, 0, 12);
													(((v455 as u64)) as *mut u32).write_unaligned(3u32);
													v458 = (cx.fp as u64).wrapping_add(29444);
													(((v458 as u64)) as *mut u32).write_unaligned(4u32);
													v460 = (cx.fp as u64).wrapping_add(29448);
													(((v460 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
													v463 = (((v379 as u64)) as *const u32).read_unaligned();
													v464 = (((v381 as u64)) as *const u32).read_unaligned();
													v471 = bsl_r(v251, add_r(splat(v463 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v464 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v260);
													v472 = (words1(v471)[first(&v251) & 15] as u32);
													v473 = (cx.fp as u64).wrapping_add(40192);
													ia85c3f83a9768aa2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a0, v429, 0u32, v63, v472);
													v475 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v475 as u64) as *const u8, (v473 as u64) as *mut u8, 88);
													v477 = (cx.fp as u64).wrapping_add(32256);
													i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v473, 4294967295u32);
													v479 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v479 as u64) as *const u8, (v477 as u64) as *mut u8, 248);
													v481 = (cx.fp as u64).wrapping_add(30208);
													ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, v477);
													v483 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v483 as u64) as *const u8, (v481 as u64) as *mut u8, 64);
													v485 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v481 as u64) as *const u8, (v485 as u64) as *mut u8, 64);
													v487 = (((v485 as u64)) as *const u32).read_unaligned();
													if ((v487 == 0u32)) {
														v511 = bsl_w(v251, splat64(0u64 as u64), v261);
														v521 = v511;
														break 'b93;
													} else {
														v513 = (cx.fp as u64).wrapping_add(57392);
														v514 = (((v513 as u64)) as *const u64).read_unaligned();
														v515 = (cx.fp as u64).wrapping_add(57400);
														v516 = (((v515 as u64)) as *const u64).read_unaligned();
														v519 = bsl_w(v251, splat64(8u64.wrapping_mul(v514.wrapping_add(v516)) as u64), v261);
														v521 = v519;
														break 'b93;
													}
												}
												'b109: {
													v522 = bsl_w(v251, v521, v262);
													v523 = add64(v522, splat64(128u64 as u64));
													v524 = (v430 != 0u32);
													if v524 {
														v526 = ia446ae0ff86e6347(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v251, a0, v429, v63);
														v527 = bsl_r(v251, splat(if v526 { u32::MAX } else { 0 }), splat(if v524 { u32::MAX } else { 0 }));
														v530 = v527;
														break 'b109;
													} else {
														v530 = splat(if v524 { u32::MAX } else { 0 });
														break 'b109;
													}
												}
												'b117: {
													if v351 {
														(v532, v533, v534, v535, v536, v537, v538) = (v251, splat(0u32 as u32), v263, v264, v265, v523, splat(3u32 as u32));
														'l116: loop {
															'b123: {
																v539 = cgt_r(v533, splat(0u32 as u32));
																v541 = and_r(v539, splat(if ((v430 == 0u32)) { u32::MAX } else { 0 }));
																v542 = ceq_r(v533, splat(1u32 as u32));
																v547 = orr_r(v541, and_r(and_r(v542, splat(if ((v430 != 2u32)) { u32::MAX } else { 0 })), v530));
																v548 = and_r(v532, v547);
																v549 = bic_r(v532, v548);
																v550 = bic_r(v549, v257);
																v551 = any(&v550);
																if v551 {
																	v563 = mul64(cat_w(v533, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v565 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v550, v533), 4);
																	(v576, v577, v578, v579, v580, v581) = (v550, v565, v534, v535, v536, splat64(0u64 as u64));
																	'l122: loop {
																		'b134: {
																			v582 = any(&v576);
																			if v582 {
																				v596 = ld_u32((0u64.wrapping_add((v455 as u64))) as *const u8, ix_on(v576, v533), 4);
																				v598 = clt_r(v577, v596);
																				v599 = and_r(v576, v598);
																				v600 = any(&v599);
																				if v600 {
																					'b144: {
																						core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
																						v604 = (((v379 as u64)) as *const u32).read_unaligned();
																						v605 = (((v381 as u64)) as *const u32).read_unaligned();
																						v612 = bsl_r(v599, add_r(splat(v604 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v605 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v577), splat(128u32 as u32))), v578);
																						v613 = (words1(v612)[first(&v599) & 15] as u32);
																						v614 = (cx.fp as u64).wrapping_add(54016);
																						v615 = (words1(v252)[first(&v599) & 15] as u32);
																						v616 = (words1(v577)[first(&v599) & 15] as u32);
																						ia85c3f83a9768aa2(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, a0, v615, v616, v63, v613);
																						core::ptr::copy((v475 as u64) as *const u8, (v614 as u64) as *mut u8, 88);
																						v619 = (cx.fp as u64).wrapping_add(46080);
																						i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, v614, 4294967295u32);
																						core::ptr::copy((v479 as u64) as *const u8, (v619 as u64) as *mut u8, 248);
																						v622 = (cx.fp as u64).wrapping_add(44032);
																						ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v599, v619);
																						core::ptr::copy((v483 as u64) as *const u8, (v622 as u64) as *mut u8, 64);
																						core::ptr::copy((v622 as u64) as *const u8, (v485 as u64) as *mut u8, 64);
																						v626 = (((v485 as u64)) as *const u32).read_unaligned();
																						if ((v626 == 0u32)) {
																							v630 = bsl_w(v599, splat64(0u64 as u64), v579);
																							v640 = v630;
																							break 'b144;
																						} else {
																							v632 = (cx.fp as u64).wrapping_add(57392);
																							v633 = (((v632 as u64)) as *const u64).read_unaligned();
																							v634 = (cx.fp as u64).wrapping_add(57400);
																							v635 = (((v634 as u64)) as *const u64).read_unaligned();
																							v638 = bsl_w(v599, splat64(8u64.wrapping_mul(v633.wrapping_add(v635)) as u64), v579);
																							v640 = v638;
																							break 'b144;
																						}
																					}
																					v641 = bsl_w(v599, v640, v580);
																					v644 = bsl_w(v599, add64(v581, add64(v641, splat64(128u64 as u64))), v581);
																					v645 = bic_r(v599, v257);
																					v646 = any(&v645);
																					if v646 {
																						v649 = bsl_r(v645, add_r(v577, splat(1u32 as u32)), v577);
																						(v576, v577, v578, v579, v580, v581) = (v645, v649, v612, v640, v641, v644);
																						continue 'l122;
																					} else {
																						(v584, v585, v586, v587) = (v644, v612, v640, v641);
																						break 'b134;
																					}
																				} else {
																					(v584, v585, v586, v587) = (v581, v578, v579, v580);
																					break 'b134;
																				}
																			} else {
																				(v584, v585, v586, v587) = (v581, v578, v579, v580);
																				break 'b134;
																			}
																		}
																		v588 = bic_r(v550, v257);
																		v590 = lt64(v584, v537);
																		v591 = and_r(v588, v590);
																		v592 = bsl_w(v591, v584, v537);
																		v593 = bsl_r(v591, v533, v538);
																		(v568, v569, v570, v571, v572) = (v585, v586, v587, v592, v593);
																		break 'b123;
																	}
																} else {
																	(v568, v569, v570, v571, v572) = (v534, v535, v536, v537, v538);
																	break 'b123;
																}
															}
															v573 = bic_r(v532, v257);
															v574 = any(&v573);
															if v574 {
																v653 = bsl_r(v573, add_r(v533, splat(1u32 as u32)), v533);
																if v574 {
																	v656 = (words1(v653)[first(&v573) & 15] as u32);
																	if ((v656 < 3u32)) {
																		(v532, v533, v534, v535, v536, v537, v538) = (v573, v653, v568, v569, v570, v571, v572);
																		continue 'l116;
																	} else {
																		(v553, v554, v555, v556) = (v572, v568, v569, v570);
																		break 'b117;
																	}
																} else {
																	(v553, v554, v555, v556) = (v572, v568, v569, v570);
																	break 'b117;
																}
															} else {
																(v553, v554, v555, v556) = (v572, v568, v569, v570);
																break 'b117;
															}
														}
													} else {
														(v553, v554, v555, v556) = (splat(3u32 as u32), v263, v264, v265);
														break 'b117;
													}
												}
												v557 = bic_r(v251, v257);
												v558 = any(&v557);
												if v558 {
													core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
													v663 = (((v379 as u64)) as *const u32).read_unaligned();
													v664 = (((v381 as u64)) as *const u32).read_unaligned();
													v671 = bsl_r(v557, add_r(splat(v663 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v664 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v266);
													v672 = (words1(v671)[first(&v557) & 15] as u32);
													v676 = (((v51.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v553, splat(3u32 as u32));
													v679 = ceq_r(v553, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v430 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v557, v685);
													v687 = any(&v686);
													if v687 {
														'b137: {
															v690 = (cx.fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v448 as u64), mul64(cat_w(v553, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v686, v553), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
															v696 = (((v379 as u64)) as *const u32).read_unaligned();
															v697 = (((v381 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v697 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v694), splat(128u32 as u32))), v267);
															v705 = (words1(v704)[first(&v686) & 15] as u32);
															i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v51, v705);
															core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
															i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v391, 4294967295u32);
															core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
															ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v395);
															core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
															core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v713 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v403 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (cx.fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v268);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v719, v553), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v377 as u64) as *mut u8, 104);
																v727 = (((v379 as u64)) as *const u32).read_unaligned();
																v728 = (((v381 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(mul_r(add_r(mul_r(v252, splat(v728 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), v725), splat(128u32 as u32))), v269);
																v736 = (words1(v735)[first(&v719) & 15] as u32);
																i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v51, v736);
																core::ptr::copy((v393 as u64) as *const u8, (v391 as u64) as *mut u8, 88);
																i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v391, 4294967295u32);
																core::ptr::copy((v397 as u64) as *const u8, (v395 as u64) as *mut u8, 248);
																ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v395);
																core::ptr::copy((v401 as u64) as *const u8, (v399 as u64) as *mut u8, 64);
																core::ptr::copy((v399 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
																v744 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v403 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b137;
															} else {
																(v749, v750) = (v720, v269);
																break 'b137;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 15] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v553, splat(1u32 as u32)))[first(&v686) & 15] != 0);
														v754 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v690, v716, v753);
														v755 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v376, v376, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v408 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v270));
															v762 = (words1(v761)[first(&v686) & 15] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v553, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v271));
															v770 = (words1(v769)[first(&v686) & 15] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v448 as u64))) as *const u8, ix_on(v686, v553), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v272);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v448 as u64))), ix_on(v719, v553), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 15] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, v763, v771, v773, v779, v471, v521, v522, v554, v555, v556, v671, v704, v749, v750, v761, v769, v777);
															break 'b62;
														} else {
															(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v671, v704, v749, v750, v270, v271, v272);
															break 'b62;
														}
													} else {
														(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v671, v267, v268, v269, v270, v271, v272);
														break 'b62;
													}
												} else {
													(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v557, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v471, v521, v522, v554, v555, v556, v266, v267, v268, v269, v270, v271, v272);
													break 'b62;
												}
											} else {
												(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
												break 'b62;
											}
										} else {
											(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
											break 'b62;
										}
									} else {
										(v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v251, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
										break 'b62;
									}
								}
								v509 = any(&v491);
								if v509 {
									v782 = add_r(v274, splat(0u32 as u32));
									{ let i = words1(v782); stj_u32(v491, v492, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v786 = add_r(v274, splat(4u32 as u32));
									{ let i = words1(v786); stj_u32(v491, v493, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v791 = (words1(add_r(v274, splat(8u32 as u32)))[first(&v491) & 15] as u32);
									v792 = (words1(v252)[first(&v491) & 15] as u32);
									v793 = (words1(v494)[first(&v491) & 15] as u32);
									v794 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v491, a1, v50, v791, v408, 0u32, v792, v793, 0u32, a2);
									v796 = ceq_r(v794, R([vdupq_n_u32(0); 1]));
									v797 = and_r(v491, v796);
									v798 = orr_r(v257, v797);
									v799 = bic_r(v491, v798);
									v800 = any(&v799);
									if v800 {
										'b104: {
											v803 = cne_r(v492, splat(0u32 as u32));
											v804 = v803;
											v805 = and_r(v799, v804);
											v806 = any(&v805);
											if v806 {
												v810 = (words1(add_r(v274, splat(72u32 as u32)))[first(&v805) & 15] as u32);
												v811 = (words1(v252)[first(&v805) & 15] as u32);
												v812 = (words1(v495)[first(&v805) & 15] as u32);
												v813 = i85af66020427900b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v805, a1, v50, v810, v410, 0u32, v811, v812, 0u32, a2);
												v815 = bsl_r(v805, ceq_r(v813, R([vdupq_n_u32(0); 1])), v803);
												v818 = v815;
												break 'b104;
											} else {
												v818 = v803;
												break 'b104;
											}
										}
										v819 = v818;
										v820 = and_r(v799, v819);
										v821 = orr_r(v798, v820);
										(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v821, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
										break 'b51;
									} else {
										(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v798, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
										break 'b51;
									}
								} else {
									(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v253, v254, v255, v256, v389, v422, v496, v497, v498, v499, v500, v501, v502, v503, v504, v505, v506, v507, v508);
									break 'b51;
								}
							} else {
								(v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302) = (v257, v253, v254, v255, v256, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272);
								break 'b51;
							}
						}
					}
					v303 = bic_r(v251, v283);
					v304 = any(&v303);
					if v304 {
						v824 = bsl_r(v303, add_r(v252, splat(1u32 as u32)), v252);
						if v304 {
							v827 = (words1(v824)[first(&v303) & 15] as u32);
							if ((v827 < v59)) {
								(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267, v268, v269, v270, v271, v272) = (v303, v824, v284, v285, v286, v287, v283, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301, v302);
								continue 'l20;
							} else {
								v277 = v283;
								break 'b21;
							}
						} else {
							v277 = v283;
							break 'b21;
						}
					} else {
						v277 = v283;
						break 'b21;
					}
				}
			} else {
				v277 = v20;
				break 'b21;
			}
		}
		v278 = bic_r(v9, v277);
		v279 = any(&v278);
		if v279 {
			if v279 {
				if v73 {
					(v835, v836, v837, v838, v839, v840) = (v278, splat(0u32 as u32), splat(v19 as u32), v277, splat(v19 as u32), splat(v19 as u32));
					'l65: loop {
						'b88: {
							v842 = add_r(splat(v152 as u32), mul_r(v836, splat(200u32 as u32)));
							v843 = add_r(v842, splat(8u32 as u32));
							v844 = (cx.fp as u64).wrapping_add(57344);
							if any(&v835) { core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104); }
							v846 = (cx.fp as u64).wrapping_add(57392);
							v847 = (((base_on(&v835, (v846 as u64)) as u64)) as *const u32).read_unaligned();
							v848 = mul_r(splat(2u32 as u32), v836);
							v852 = bsl_r(v835, add_r(splat(v847 as u32), mul_r(add_r(v848, splat(0u32 as u32)), splat(128u32 as u32))), v837);
							v853 = (words1(v852)[first(&v835) & 15] as u32);
							v854 = (cx.fp as u64).wrapping_add(67840);
							i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v853);
							v856 = (cx.fp as u64).wrapping_add(76288);
							if any(&v835) { core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88); }
							v858 = (cx.fp as u64).wrapping_add(59904);
							i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
							v860 = (cx.fp as u64).wrapping_add(88064);
							if any(&v835) { core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248); }
							v862 = (cx.fp as u64).wrapping_add(57856);
							ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
							v864 = (cx.fp as u64).wrapping_add(85504);
							if any(&v835) { core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v866 = (cx.fp as u64).wrapping_add(70656);
							if any(&v835) { core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64); }
							v868 = (cx.fp as u64).wrapping_add(13312);
							if any(&v835) { core::ptr::copy((v866 as u64) as *const u8, (v868 as u64) as *mut u8, 64); }
							v870 = (words1(v843)[first(&v835) & 15] as u32);
							v871 = (words1(v836)[first(&v835) & 15] as u32);
							v872 = id424b9894f949f7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v870, v868, 1u32, v871, 0u32, 0u32, a2);
							if ((!v872)) {
								v879 = orr_r(v838, v835);
								(v883, v884, v885) = (v879, v839, v840);
								break 'b88;
							} else {
								v881 = any(&v835);
								if v881 {
									v889 = add_r(v842, splat(72u32 as u32));
									core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104);
									v891 = (((v846 as u64)) as *const u32).read_unaligned();
									v895 = bsl_r(v835, add_r(splat(v891 as u32), mul_r(add_r(v848, splat(1u32 as u32)), splat(128u32 as u32))), v839);
									v896 = (words1(v895)[first(&v835) & 15] as u32);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v896);
									core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88);
									i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
									core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
									core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64);
									core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64);
									v904 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v866 as u64) as *const u8, (v904 as u64) as *mut u8, 64);
									v906 = (words1(v889)[first(&v835) & 15] as u32);
									v907 = id424b9894f949f7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v906, v904, 1u32, v871, 1u32, 0u32, a2);
									if ((!v907)) {
										v911 = orr_r(v838, v835);
										(v883, v884, v885) = (v911, v895, v840);
										break 'b88;
									} else {
										if v881 {
											v914 = add_r(v842, splat(136u32 as u32));
											v916 = add_r(splat(v59.wrapping_add(v65) as u32), v836);
											core::ptr::copy((v50 as u64) as *const u8, (v844 as u64) as *mut u8, 104);
											v918 = (cx.fp as u64).wrapping_add(57384);
											v919 = (((v918 as u64)) as *const u32).read_unaligned();
											v920 = (cx.fp as u64).wrapping_add(57440);
											v921 = (((v920 as u64)) as *const u32).read_unaligned();
											v928 = bsl_r(v835, add_r(splat(v919 as u32), mul_r(add_r(mul_r(add_r(mul_r(v916, splat(v921 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), v840);
											v929 = (words1(v928)[first(&v835) & 15] as u32);
											i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v51, v929);
											core::ptr::copy((v856 as u64) as *const u8, (v854 as u64) as *mut u8, 88);
											i124baec9a6eeeb31(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v854, 4294967295u32);
											core::ptr::copy((v860 as u64) as *const u8, (v858 as u64) as *mut u8, 248);
											ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v835, v858);
											core::ptr::copy((v864 as u64) as *const u8, (v862 as u64) as *mut u8, 64);
											core::ptr::copy((v862 as u64) as *const u8, (v866 as u64) as *mut u8, 64);
											v937 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v866 as u64) as *const u8, (v937 as u64) as *mut u8, 64);
											v939 = (words1(v914)[first(&v835) & 15] as u32);
											v940 = (words1(v916)[first(&v835) & 15] as u32);
											v941 = id424b9894f949f7e(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v835, a1, v50, v939, v937, 0u32, v940, 0u32, 0u32, a2);
											if ((!v941)) {
												v945 = orr_r(v838, v835);
												(v883, v884, v885) = (v945, v895, v928);
												break 'b88;
											} else {
												(v883, v884, v885) = (v838, v895, v928);
												break 'b88;
											}
										} else {
											(v883, v884, v885) = (v838, v895, v840);
											break 'b88;
										}
									}
								} else {
									(v883, v884, v885) = (v838, v839, v840);
									break 'b88;
								}
							}
						}
						v886 = bic_r(v835, v883);
						v887 = any(&v886);
						if v887 {
							v949 = bsl_r(v886, add_r(v836, splat(1u32 as u32)), v836);
							if v887 {
								v952 = (words1(v949)[first(&v886) & 15] as u32);
								if ((v952 < v55)) {
									(v835, v836, v837, v838, v839, v840) = (v886, v949, v852, v883, v884, v885);
									continue 'l65;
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

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i25709a38e922258f(cx: Cx) {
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
	id4209800982c53bb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i257df368bcc6bdc9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v22: R<1>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = add64(a0, splat64(8u64 as u64));
			v13 = lda_u64(v12, v0);
			v14 = add64(a0, splat64(32u64 as u64));
			v15 = lda_u64(v12, v0);
			v16 = i573bde501e16ef9f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v13, v14, v15, a1);
			v18 = ceq_r(v16, splat(4294967295u32 as u32));
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, v16, splat(4294967295u32 as u32));
			v24 = v20;
			break 'b3;
		} else {
			v22 = i7935a4e114c95c6e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v24 = v22;
			break 'b3;
		}
	}
	return v24;
}

