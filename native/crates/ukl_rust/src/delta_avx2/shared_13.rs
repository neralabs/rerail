//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3673ed4a58bdbfb7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i8fc22134e6f4a94a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36a172335a27f12c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v24: u32;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v56: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: u32;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v153: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v154: R<1>;
	let mut v205: bool;
	let mut v171: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v207: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v254: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = 0u32;
		v39 = (cx.fp as u64).wrapping_add(9984);
		v40 = (cx.fp as u64).wrapping_add(47360);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		v42 = v40.wrapping_add(200u64);
		core::ptr::copy((a6 as u64) as *const u8, (v42 as u64) as *mut u8, 48);
		v44 = (cx.fp as u64).wrapping_add(55296);
		v45 = v44.wrapping_add(0u64);
		v46 = v40.wrapping_add(0u64);
		core::ptr::copy((v46 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
		v48 = v44.wrapping_add(200u64);
		core::ptr::copy((v42 as u64) as *const u8, (v48 as u64) as *mut u8, 48);
		(((v44.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(a1);
		(((v44.wrapping_add(184u64) as u64)) as *mut u64).write_unaligned(a4);
		(((v44.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(a7);
		v56 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v44 as u64) as *const u8, (v56 as u64) as *mut u8, 248);
		core::ptr::copy((v56 as u64) as *const u8, (v39 as u64) as *mut u8, 248);
		v61 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v62 = ceq_r(v61, splat(6u32 as u32));
		v65 = orr_r(v62, ceq_r(v61, splat(8u32 as u32)));
		v66 = and_r(v4, v65);
		v67 = any(&v66);
		if v67 {
			if ((a11 != 0u64)) {
				i26fde7639e103423(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v66, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v72, v73) = (v66, 1u32);
				break 'b5;
			} else {
				(v72, v73) = (v66, 1u32);
				break 'b5;
			}
		} else {
			(v72, v73) = (v18, v24);
			break 'b5;
		}
	}
	'b10: {
		v74 = bic_r(v4, v72);
		v75 = any(&v74);
		if v75 {
			'b11: {
				v80 = a7.wrapping_add(324u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v81 as u32), a8), splat(0u32 as u32))));
				v88 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v74, v85), 1);
				v89 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v74, a1, v88);
				v91 = cne_r(v89, splat(0u32 as u32));
				v92 = and_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					v98 = i7dedcb76050051c3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v92, v39, a8, a5, a9, a11, a12);
					v99 = bsl_r(v92, v98, splat(v73 as u32));
					v100 = orr_r(v72, v92);
					(v103, v104) = (v100, v99);
					break 'b11;
				} else {
					(v103, v104) = (v72, splat(v73 as u32));
					break 'b11;
				}
			}
			v105 = bic_r(v74, v103);
			v106 = any(&v105);
			if v106 {
				'b16: {
					v108 = (((v80 as u64)) as *const u32).read_unaligned();
					v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v108 as u32), a8), splat(1u32 as u32))));
					v115 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v105, v112), 1);
					v116 = fla((cx.fp as u64).wrapping_add(26112), 168);
					v117 = fla((cx.fp as u64).wrapping_add(31488), 168);
					i08bca339298b47d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a0, a2, v115, a3);
					v119 = fla((cx.fp as u64).wrapping_add(51200), 168);
					cpyb((cx.fp as u64).wrapping_add(31488), (cx.fp as u64).wrapping_add(51200), &v105, 168);
					cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(31488), &v105, 168);
					v125 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v115), splat(0u32 as u32))));
					v128 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v105, v125), 1);
					v129 = v128;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v106 {
								'b30: {
									if ((a10 == 3u32)) {
										v188 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v189 = lo::<1, 2>(v188);
										v191 = lo::<1, 2>(shr64(v188, (32u64 as u32) % 64));
										v192 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v191, v189);
										(v201, v202, v203, v204) = (v105, v192, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v205 = any(&v201);
												if v205 {
													v210 = cne_r(v202, splat(4294967295u32 as u32));
													v211 = and_r(v201, v210);
													v212 = any(&v211);
													if v212 {
														v215 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v211, a1, v116, v129, a7, a8, a9, v202);
														v216 = v215;
														v217 = and_r(v211, v216);
														v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v203);
														v219 = orr_r(v204, v217);
														v220 = bic_r(v211, v219);
														v221 = bic_r(v220, v103);
														v222 = any(&v221);
														if v222 {
															v225 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v221, v116, v191, v189, v202);
															(v201, v202, v203, v204) = (v221, v225, v218, v219);
															continue 'l29;
														} else {
															v207 = v218;
															break 'b42;
														}
													} else {
														v207 = v203;
														break 'b42;
													}
												} else {
													v207 = v203;
													break 'b42;
												}
											}
											if v106 {
												v228 = and_r(v207, splat(1));
												v229 = add_r(a9, splat(12u32 as u32));
												v232 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v229), 1);
												v238 = cne_r(v228, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v232.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v239 = bic_r(v105, v238);
												v240 = bsl_r(v239, splat(0u32 as u32), splat(1u32 as u32));
												v199 = v240;
												break 'b30;
											} else {
												v199 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v194 = i3536f3126c426e93(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
										v195 = v194;
										v196 = bic_r(v105, v195);
										v197 = bsl_r(v196, splat(0u32 as u32), splat(1u32 as u32));
										v199 = v197;
										break 'b30;
									}
								}
								if v106 {
									'b52: {
										v243 = ceq_r(v199, splat(1u32 as u32));
										v246 = and_r(v243, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v247 = and_r(v105, v246);
										v248 = any(&v247);
										if v248 {
											i26fde7639e103423(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v247, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v254 = bsl_r(v105, v199, v104);
									v96 = v254;
									break 'b10;
								} else {
									v96 = v104;
									break 'b10;
								}
							} else {
								v96 = v104;
								break 'b10;
							}
						}
					}
				}
				v133 = add_r(a9, splat(24u32 as u32));
				v136 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v105, v133), 1);
				v137 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, a1, v116, v129, a7, a8, a9);
				v138 = lo::<1, 2>(v137);
				v140 = lo::<1, 2>(shr64(v137, (32u64 as u32) % 64));
				v141 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v105, v116, v140, v138);
				(v148, v149, v150) = (v105, v141, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v151 = any(&v148);
						if v151 {
							v157 = cne_r(v149, splat(4294967295u32 as u32));
							v158 = and_r(v148, v157);
							v159 = any(&v158);
							if v159 {
								'b39: {
									v162 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v158, a1, v116, v129, a7, a8, a9, v149);
									v163 = v162;
									v164 = and_r(v158, v163);
									v165 = any(&v164);
									if v165 {
										'b45: {
											if ((a11 != 0u64)) {
												ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v164, a7, a8, a11, add_r(splat(a12 as u32), v150), splat((1i64 as i32) as u32), v136, v149);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v180 = bsl_r(v164, add_r(v150, splat(1u32 as u32)), v150);
										v171 = v180;
										break 'b39;
									} else {
										v171 = v150;
										break 'b39;
									}
								}
								v172 = bic_r(v158, v103);
								v173 = any(&v172);
								if v173 {
									v182 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v172, v116, v140, v138, v149);
									(v148, v149, v150) = (v172, v182, v171);
									continue 'l19;
								} else {
									v153 = v171;
									break 'b28;
								}
							} else {
								v153 = v150;
								break 'b28;
							}
						} else {
							v153 = v150;
							break 'b28;
						}
					}
					v154 = bsl_r(v105, v153, v104);
					v96 = v154;
					break 'b10;
				}
			} else {
				v96 = v104;
				break 'b10;
			}
		} else {
			v96 = splat(v73 as u32);
			break 'b10;
		}
	}
	return v96;
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36da41f9e1926105(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = idd6cfa323f5ba4bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i364385105e38803d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v51, v123, v126, a3, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 7] as u32);
											iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, v76, a3, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v85, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36e97270abb1495b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i97eaee290e52a05a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = if5ac9218dbbf2fae(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `sk_group_emit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36f0487b493a73e0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) -> R<1> {
	let mut v9: R<1>;
	let mut v17: u32;
	let mut v25: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v107: R<1>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v142: R<1>;
	let mut v153: bool;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v155: R<1>;
	let mut v174: R<1>;
	let mut v165: R<1>;
	let mut v156: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v190: u32;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v347: bool;
	let mut v208: u32;
	let mut v211: bool;
	let mut v353: bool;
	let mut v545: u64;
	let mut v549: u64;
	let mut v547: u64;
	let mut v215: u64;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v238: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v355: R<1>;
	let mut v225: u64;
	let mut v228: u64;
	let mut v230: i64;
	let mut v232: i64;
	let mut v233: i64;
	let mut v236: u64;
	let mut v364: u64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v356: u32;
	let mut v553: u32;
	let mut v246: u32;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v392: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v242: u32;
	let mut v243: u64;
	let mut v248: i64;
	let mut v249: u64;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v559: bool;
	let mut v244: u32;
	let mut v268: u32;
	let mut v302: R<1>;
	let mut v397: R<1>;
	let mut v399: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: bool;
	let mut v561: R<1>;
	let mut v256: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v270: R<1>;
	let mut v305: R<1>;
	let mut v341: R<1>;
	let mut v402: u64;
	let mut v573: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v562: u32;
	let mut v266: u32;
	let mut v285: u32;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v405: u32;
	let mut v406: u64;
	let mut v409: u32;
	let mut v584: R<1>;
	let mut v587: R<1>;
	let mut v590: R<1>;
	let mut v277: u64;
	let mut v310: u64;
	let mut v313: u64;
	let mut v315: i64;
	let mut v317: i64;
	let mut v318: i64;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: i64;
	let mut v327: R<1>;
	let mut v407: u32;
	let mut v410: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v333: u32;
	let mut v415: u64;
	let mut v423: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v604: i64;
	let mut v606: i64;
	let mut v607: i64;
	let mut v611: R<1>;
	let mut v600: u64;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v470: bool;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v616: u32;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v472: R<1>;
	let mut v517: R<1>;
	let mut v622: u64;
	let mut v631: i64;
	let mut v633: i64;
	let mut v634: i64;
	let mut v637: u64;
	let mut v641: u32;
	let mut v484: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v491: R<1>;
	let mut v492: R<2>;
	let mut v493: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v644: u32;
	let mut v645: R<1>;
	let mut v488: R<2>;
	let mut v494: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<2>;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v530: R<1>;
	let mut v649: u32;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v496: R<1>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v653: u64;
	let mut v508: R<1>;
	let mut v497: R<1>;
	let mut v499: R<1>;
	let mut v537: u32;
	let mut v512: R<2>;
	'b4: {
		v9 = k;
		v17 = 0u32;
		v25 = 0u64;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i1e907207c98d5119(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v65, a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 1])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words1(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111, v112, v113) = (0u32, splat64(v25 as u64), splat(v17 as u32), splat(v84 as u32));
	'l23: loop {
		'b30: {
			v114 = add_r(splat(v110 as u32), a3);
			v115 = clt_r(v114, splat(256u32 as u32));
			v116 = v115;
			v117 = and_r(v9, v116);
			v118 = bic_r(v9, v116);
			v119 = any(&v117);
			if v119 {
				v123 = a0.wrapping_add(336u64);
				v127 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v117, v114), 4);
				v128 = sx64(v127);
				v129 = shl64(v128, ((1i64 as i64) as u32) % 64);
				v133 = bsl_w(v117, eor_r(v129, sar64(v128, ((63i64 as i64) as u32) % 64)), v111);
				v136 = v133;
				break 'b30;
			} else {
				v136 = v111;
				break 'b30;
			}
		}
		'b34: {
			v137 = bsl_w(v118, splat64(0u64 as u64), v136);
			v138 = fla((cx.fp as u64).wrapping_add(2816), 8);
			if v119 {
				(v150, v151, v152) = (v117, v137, splat(1u32 as u32));
				'l33: loop {
					'b41: {
						v153 = any(&v150);
						if v153 {
							v159 = ge64(v151, splat64(128u64 as u64));
							v160 = and_r(v150, v159);
							v161 = any(&v160);
							if v161 {
								v165 = bsl_r(v160, add_r(v152, splat(1u32 as u32)), v152);
								if v161 {
									v169 = bsl_w(v160, shr64(v151, (7u64 as u32) % 64), v151);
									(v150, v151, v152) = (v160, v169, v165);
									continue 'l33;
								} else {
									v155 = v165;
									break 'b41;
								}
							} else {
								v155 = v152;
								break 'b41;
							}
						} else {
							v155 = v152;
							break 'b41;
						}
					}
					v156 = bsl_r(v117, v155, v112);
					v142 = v156;
					break 'b34;
				}
			} else {
				v142 = v112;
				break 'b34;
			}
		}
		'b42: {
			v143 = bsl_r(v118, splat(0u32 as u32), v142);
			v144 = fla((cx.fp as u64).wrapping_add(3072), 8);
			ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v143, a3, a4, a5);
			v146 = fla((cx.fp as u64).wrapping_add(7680), 8);
			cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v9, 8);
			cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v9, 8);
			if v48 {
				v174 = v115;
				break 'b42;
			} else {
				v174 = splat(if v48 { u32::MAX } else { 0 });
				break 'b42;
			}
		}
		'b47: {
			v175 = v174;
			v176 = and_r(v9, v175);
			v177 = any(&v176);
			if v177 {
				v179 = add_r(splat(a2 as u32), v113);
				v180 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v182 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v176, a1, add_r(v179, v180), v137);
				break 'b47;
			} else {
				break 'b47;
			}
		}
		'b52: {
			v185 = fla((cx.fp as u64).wrapping_add(2820), 8);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v187 = add_r(v113, v186);
			v188 = any(&v9);
			if v188 {
				v190 = v110.wrapping_add(a4);
				if v188 {
					if ((v190 < 256u32)) {
						(v110, v111, v112, v113) = (v190, v137, v143, v187);
						continue 'l23;
					} else {
						break 'b52;
					}
				} else {
					break 'b52;
				}
			} else {
				break 'b52;
			}
		}
		'b127: {
			if ((v37 == 0u32)) {
				'b62: {
					v199 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v200 = (v199 as u32);
					v201 = (v200 as u64);
					if ((v201 >= 128u64)) {
						(v206, v207) = (1u32, v201);
						'l61: loop {
							v208 = v206.wrapping_add(1u32);
							if v188 {
								v215 = v207.wrapping_shr(7u64 as u32);
								if v188 {
									if ((v215 >= 128u64)) {
										(v206, v207) = (v208, v215);
										continue 'l61;
									} else {
										v210 = v208;
										break 'b62;
									}
								} else {
									v210 = v208;
									break 'b62;
								}
							} else {
								v210 = v208;
								break 'b62;
							}
						}
					} else {
						v210 = 1u32;
						break 'b62;
					}
				}
				'b76: {
					v211 = (0u32 < v200);
					if v211 {
						(v223, v224) = (0u32, splat(v210 as u32));
						'l75: loop {
							'b95: {
								v225 = a0.wrapping_add(1360u64);
								v228 = v225.wrapping_add((((v223 as u64)).wrapping_mul(16u64)));
								v230 = (((v228.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v232 = (((v230 as u64)) as i64);
								v233 = v232.wrapping_shl((1i64 as i64) as u32);
								v236 = (((v233 ^ v232.wrapping_shr((63i64 as i64) as u32))) as u64);
								if v188 {
									if ((v236 >= 128u64)) {
										(v242, v243) = (1u32, v236);
										'l99: loop {
											v244 = v242.wrapping_add(1u32);
											if v188 {
												v256 = v243.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v256 >= 128u64)) {
														(v242, v243) = (v244, v256);
														continue 'l99;
													} else {
														v246 = v244;
														break 'b95;
													}
												} else {
													v246 = v244;
													break 'b95;
												}
											} else {
												v246 = v244;
												break 'b95;
											}
										}
									} else {
										v246 = 1u32;
										break 'b95;
									}
								} else {
									v246 = 1u32;
									break 'b95;
								}
							}
							'b112: {
								v248 = (((v228.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v249 = (v248 as u64);
								if v188 {
									if ((v249 >= 128u64)) {
										(v264, v265) = (1u32, v249);
										'l122: loop {
											v266 = v264.wrapping_add(1u32);
											if v188 {
												v277 = v265.wrapping_shr(7u64 as u32);
												if v188 {
													if ((v277 >= 128u64)) {
														(v264, v265) = (v266, v277);
														continue 'l122;
													} else {
														v268 = v266;
														break 'b112;
													}
												} else {
													v268 = v266;
													break 'b112;
												}
											} else {
												v268 = v266;
												break 'b112;
											}
										}
									} else {
										v268 = 1u32;
										break 'b112;
									}
								} else {
									v268 = 1u32;
									break 'b112;
								}
							}
							v270 = add_r(v224, splat(v246.wrapping_add(v268) as u32));
							if v188 {
								v285 = v223.wrapping_add(1u32);
								if v188 {
									if ((v285 < v200)) {
										(v223, v224) = (v285, v270);
										continue 'l75;
									} else {
										v238 = v270;
										break 'b76;
									}
								} else {
									v238 = v270;
									break 'b76;
								}
							} else {
								v238 = v270;
								break 'b76;
							}
						}
					} else {
						v238 = splat(v210 as u32);
						break 'b76;
					}
				}
				'b96: {
					if v48 {
						v293 = ceq_r(a3, splat(0u32 as u32));
						v296 = v293;
						break 'b96;
					} else {
						v296 = splat(if v48 { u32::MAX } else { 0 });
						break 'b96;
					}
				}
				'b115: {
					v297 = v296;
					v298 = and_r(v9, v297);
					v299 = any(&v298);
					if v299 {
						v302 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, add_r(splat(a2 as u32), v187), splat64(v201 as u64));
						if v299 {
							if v211 {
								(v307, v308, v309) = (v302, 0u32, splat64(v25 as u64));
								'l140: loop {
									v310 = a0.wrapping_add(1360u64);
									v313 = v310.wrapping_add((((v308 as u64)).wrapping_mul(16u64)));
									v315 = (((v313.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v317 = (((v315 as u64)) as i64);
									v318 = v317.wrapping_shl((1i64 as i64) as u32);
									v322 = bsl_w(v298, splat64(((((v318 ^ v317.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64), v309);
									v323 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v307, v322);
									v325 = (((v313.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v327 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v298, a1, v323, splat64(((v325 as u64)) as u64));
									if v299 {
										v333 = v308.wrapping_add(1u32);
										if v299 {
											if ((v333 < v200)) {
												(v307, v308, v309) = (v327, v333, v322);
												continue 'l140;
											} else {
												break 'b115;
											}
										} else {
											break 'b115;
										}
									} else {
										break 'b115;
									}
								}
							} else {
								break 'b115;
							}
						} else {
							break 'b115;
						}
					} else {
						break 'b115;
					}
				}
				v305 = add_r(v187, v238);
				v341 = v305;
				break 'b127;
			} else {
				if ((v37 == 2u32)) {
					v344 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v345 = (v344 as u32);
					(v349, v350, v351, v352) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l63: loop {
						'b79: {
							v353 = any(&v349);
							if v353 {
								v359 = clt_r(v350, splat(v345 as u32));
								v360 = and_r(v349, v359);
								v361 = any(&v360);
								if v361 {
									v364 = a0.wrapping_add(18768u64);
									v367 = add64(splat64(v364 as u64), mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v369 = ld_u64((0u64.wrapping_add((v364 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v360, v350), 16);
									v370 = ne64(v369, splat64((-1i64 as i64) as u64));
									v371 = v370;
									v372 = and_r(v360, v371);
									v374 = ld_u64(base_on(&v372, 0u64.wrapping_add((v364 as u64)).wrapping_add(8u64)), ix_on(v372, v350), 16);
									v377 = and_r(v370, lt64s(splat64((0i64 as i64) as u64), v374));
									v378 = and_r(v360, v377);
									v379 = bic_r(v360, v377);
									v381 = bsl_r(v379, splat(0u32 as u32), bsl_r(v378, splat(1u32 as u32), v351));
									v383 = bsl_r(v360, add_r(v352, v381), v352);
									if v361 {
										v386 = add_r(v350, splat(a4 as u32));
										(v349, v350, v351, v352) = (v360, v386, v381, v383);
										continue 'l63;
									} else {
										v355 = v383;
										break 'b79;
									}
								} else {
									v355 = v352;
									break 'b79;
								}
							} else {
								v355 = v352;
								break 'b79;
							}
						}
						'b97: {
							v356 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v355, a3, a4, a5);
							if v48 {
								v389 = ceq_r(a3, splat(0u32 as u32));
								v392 = v389;
								break 'b97;
							} else {
								v392 = splat(if v48 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b116: {
							v393 = v392;
							v394 = and_r(v9, v393);
							v395 = any(&v394);
							if v395 {
								v397 = add_r(splat(a2 as u32), v187);
								v399 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v394, a1, v397, splat64(((v356 as u64)) as u64));
								break 'b116;
							} else {
								break 'b116;
							}
						}
						'b142: {
							v402 = (v356 as u64);
							if ((v402 >= 128u64)) {
								(v405, v406) = (1u32, v402);
								'l141: loop {
									v407 = v405.wrapping_add(1u32);
									if v188 {
										v415 = v406.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v415 >= 128u64)) {
												(v405, v406) = (v407, v415);
												continue 'l141;
											} else {
												v409 = v407;
												break 'b142;
											}
										} else {
											v409 = v407;
											break 'b142;
										}
									} else {
										v409 = v407;
										break 'b142;
									}
								}
							} else {
								v409 = 1u32;
								break 'b142;
							}
						}
						v410 = add_r(v187, splat(v409 as u32));
						if ((0u32 < v345)) {
							(v423, v424, v425, v426, v427) = (0u32, splat(v17 as u32), splat(v17 as u32), splat(v17 as u32), v410);
							'l162: loop {
								'b175: {
									v428 = add_r(splat(v423 as u32), a3);
									v429 = clt_r(v428, splat(v345 as u32));
									v430 = v429;
									v431 = and_r(v9, v430);
									v432 = a0.wrapping_add(18768u64);
									v435 = add64(splat64(v432 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
									v436 = add64(v435, splat64(0u64 as u64));
									v437 = ld_u64(base_on(&v431, 0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)), ix_on(v431, v428), 16);
									v439 = and_r(v429, ne64(v437, splat64((-1i64 as i64) as u64)));
									v440 = v439;
									v441 = and_r(v9, v440);
									v442 = add64(v435, splat64(8u64 as u64));
									v443 = ld_u64(base_on(&v441, 0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)), ix_on(v441, v428), 16);
									v445 = and_r(v439, lt64s(splat64((0i64 as i64) as u64), v443));
									v446 = fla((cx.fp as u64).wrapping_add(3328), 8);
									v447 = v445;
									v448 = and_r(v9, v447);
									v449 = bic_r(v9, v447);
									v450 = any(&v448);
									if v450 {
										v454 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v448, v428), 16);
										v455 = v454;
										(v467, v468, v469) = (v448, v455, splat(1u32 as u32));
										'l174: loop {
											'b188: {
												v470 = any(&v467);
												if v470 {
													v478 = ge64(v468, splat64(128u64 as u64));
													v479 = and_r(v467, v478);
													v480 = any(&v479);
													if v480 {
														v484 = bsl_r(v479, add_r(v469, splat(1u32 as u32)), v469);
														if v480 {
															v488 = bsl_w(v479, shr64(v468, (7u64 as u32) % 64), v468);
															(v467, v468, v469) = (v479, v488, v484);
															continue 'l174;
														} else {
															v472 = v484;
															break 'b188;
														}
													} else {
														v472 = v469;
														break 'b188;
													}
												} else {
													v472 = v469;
													break 'b188;
												}
											}
											v473 = bsl_r(v448, v472, v424);
											v474 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v448, v428), 16);
											v475 = v474;
											(v491, v492, v493) = (v448, v475, splat(1u32 as u32));
											'l197: loop {
												'b210: {
													v494 = any(&v491);
													if v494 {
														v502 = ge64(v492, splat64(128u64 as u64));
														v503 = and_r(v491, v502);
														v504 = any(&v503);
														if v504 {
															v508 = bsl_r(v503, add_r(v493, splat(1u32 as u32)), v493);
															if v504 {
																v512 = bsl_w(v503, shr64(v492, (7u64 as u32) % 64), v492);
																(v491, v492, v493) = (v503, v512, v508);
																continue 'l197;
															} else {
																v496 = v508;
																break 'b210;
															}
														} else {
															v496 = v493;
															break 'b210;
														}
													} else {
														v496 = v493;
														break 'b210;
													}
												}
												v497 = bsl_r(v448, v496, v425);
												v499 = bsl_r(v448, add_r(v473, v497), v426);
												(v458, v459, v460) = (v499, v473, v497);
												break 'b175;
											}
										}
									} else {
										(v458, v459, v460) = (v426, v424, v425);
										break 'b175;
									}
								}
								'b189: {
									v461 = bsl_r(v449, splat(0u32 as u32), v458);
									v462 = fla((cx.fp as u64).wrapping_add(3584), 8);
									ia101bfe899893894(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v461, a3, a4, a5);
									cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(7680), &v9, 8);
									cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(3584), &v9, 8);
									if v48 {
										v517 = v445;
										break 'b189;
									} else {
										v517 = splat(if v48 { u32::MAX } else { 0 });
										break 'b189;
									}
								}
								'b205: {
									v518 = v517;
									v519 = and_r(v9, v518);
									v520 = any(&v519);
									if v520 {
										v522 = add_r(splat(a2 as u32), v427);
										v523 = ld_u32(((cx.fp as u64).wrapping_add(3328)) as *const u8, iota(0), 8);
										v524 = add_r(v522, v523);
										v525 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v519, v428), 16);
										v527 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v524, v525);
										v528 = ld_u64((0u64.wrapping_add((v432 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v519, v428), 16);
										v530 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v519, a1, v527, v528);
										break 'b205;
									} else {
										break 'b205;
									}
								}
								v533 = fla((cx.fp as u64).wrapping_add(3332), 8);
								v534 = ld_u32(((cx.fp as u64).wrapping_add(3332)) as *const u8, iota(0), 8);
								v535 = add_r(v427, v534);
								if v188 {
									v537 = v423.wrapping_add(a4);
									if v188 {
										if ((v537 < v345)) {
											(v423, v424, v425, v426, v427) = (v537, v459, v460, v461, v535);
											continue 'l162;
										} else {
											v341 = v535;
											break 'b127;
										}
									} else {
										v341 = v535;
										break 'b127;
									}
								} else {
									v341 = v535;
									break 'b127;
								}
							}
						} else {
							v341 = v410;
							break 'b127;
						}
					}
				} else {
					'b72: {
						v347 = (v37 == 1u32);
						if v347 {
							v545 = a0.wrapping_add(2384u64);
							v549 = v545;
							break 'b72;
						} else {
							v547 = a0.wrapping_add(51536u64);
							v549 = v547;
							break 'b72;
						}
					}
					'b92: {
						if v347 {
							v553 = 4096u32;
							break 'b92;
						} else {
							v553 = 8192u32;
							break 'b92;
						}
					}
					(v555, v556, v557, v558) = (v9, a3, splat(v17 as u32), splat(0u32 as u32));
					'l98: loop {
						'b119: {
							v559 = any(&v555);
							if v559 {
								v565 = clt_r(v556, splat(v553 as u32));
								v566 = and_r(v555, v565);
								v567 = any(&v566);
								if v567 {
									v573 = ld_u32((0u64.wrapping_add((v549 as u64))) as *const u8, ix_on(v566, v556), 4);
									v575 = cne_r(v573, splat(0u32 as u32));
									v576 = and_r(v566, v575);
									v577 = bic_r(v566, v575);
									v579 = bsl_r(v577, splat(0u32 as u32), bsl_r(v576, splat(1u32 as u32), v557));
									v581 = bsl_r(v566, add_r(v558, v579), v558);
									if v567 {
										v584 = add_r(v556, splat(a4 as u32));
										(v555, v556, v557, v558) = (v566, v584, v579, v581);
										continue 'l98;
									} else {
										v561 = v581;
										break 'b119;
									}
								} else {
									v561 = v558;
									break 'b119;
								}
							} else {
								v561 = v558;
								break 'b119;
							}
						}
						'b143: {
							v562 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v561, a3, a4, a5);
							if v48 {
								v587 = ceq_r(a3, splat(0u32 as u32));
								v590 = v587;
								break 'b143;
							} else {
								v590 = splat(if v48 { u32::MAX } else { 0 });
								break 'b143;
							}
						}
						'b165: {
							v591 = v590;
							v592 = and_r(v9, v591);
							v593 = any(&v592);
							if v593 {
								v595 = add_r(splat(a2 as u32), v187);
								v597 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v595, splat64(((v562 as u64)) as u64));
								if v347 {
									v604 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v606 = (((v604 as u64)) as i64);
									v607 = v606.wrapping_shl((1i64 as i64) as u32);
									v611 = i1bbda38c3d4e59f0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v592, a1, v597, splat64(((((v607 ^ v606.wrapping_shr((63i64 as i64) as u32))) as u64)) as u64));
									break 'b165;
								} else {
									break 'b165;
								}
							} else {
								break 'b165;
							}
						}
						'b177: {
							v600 = (v562 as u64);
							if ((v600 >= 128u64)) {
								(v614, v615) = (1u32, v600);
								'l176: loop {
									v616 = v614.wrapping_add(1u32);
									if v188 {
										v622 = v615.wrapping_shr(7u64 as u32);
										if v188 {
											if ((v622 >= 128u64)) {
												(v614, v615) = (v616, v622);
												continue 'l176;
											} else {
												v618 = v616;
												break 'b177;
											}
										} else {
											v618 = v616;
											break 'b177;
										}
									} else {
										v618 = v616;
										break 'b177;
									}
								}
							} else {
								v618 = 1u32;
								break 'b177;
							}
						}
						'b194: {
							if v347 {
								v631 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v633 = (((v631 as u64)) as i64);
								v634 = v633.wrapping_shl((1i64 as i64) as u32);
								v637 = (((v634 ^ v633.wrapping_shr((63i64 as i64) as u32))) as u64);
								if ((v637 >= 128u64)) {
									(v647, v648) = (1u32, v637);
									'l202: loop {
										v649 = v647.wrapping_add(1u32);
										if v188 {
											v653 = v648.wrapping_shr(7u64 as u32);
											if v188 {
												if ((v653 >= 128u64)) {
													(v647, v648) = (v649, v653);
													continue 'l202;
												} else {
													v641 = v649;
													break 'b194;
												}
											} else {
												v641 = v649;
												break 'b194;
											}
										} else {
											v641 = v649;
											break 'b194;
										}
									}
								} else {
									v641 = 1u32;
									break 'b194;
								}
							} else {
								v641 = 0u32;
								break 'b194;
							}
						}
						v644 = (words1(add_r(v187, splat(v618.wrapping_add(v641) as u32)))[first(&v9) & 7] as u32);
						v645 = ib5bb4cd7d2e072d6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v9, v549, v553, a1, a2, v644, a3, a4, a5);
						v341 = v645;
						break 'b127;
					}
				}
			}
		}
		return v341;
	}
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37781a193d168295(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37e9e16e0620c1d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v121: u64;
	let mut v123: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(56320);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, a5, a3, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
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
			v121 = (cx.fp as u64).wrapping_add(27648);
			ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v51, v65, v68, true);
			v123 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 208);
			core::ptr::copy((v121 as u64) as *const u8, (v120 as u64) as *mut u8, 208);
			v127 = (((v121.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v128 = (cx.fp as u64).wrapping_add(34304);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v51, v130);
			v132 = (cx.fp as u64).wrapping_add(36352);
			i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v131, v127);
			v134 = (cx.fp as u64).wrapping_add(42496);
			core::ptr::copy((v134 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
			core::ptr::copy((v132 as u64) as *const u8, (v128 as u64) as *mut u8, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v51, v137);
			i15d9517f8f20b9e2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v6, v120, v128, v138, v77, a30, a31, a27);
			return ;
		}
	}
}

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i380b1ff56bf1793c(cx: Cx) {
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
	i556ddbb53cc8d34b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i381967ab09497af3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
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
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a2);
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
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(200u64);
				v44 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(9760);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(9764);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = ide1c12f7355b3682(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v40, v17, a2, a3, a4);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i385786506e80a326(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i387372b449dd703b(cx: Cx) {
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
	ifa233280c118f6cc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38799e6de8c5698a(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i385786506e80a326(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i387e4a0911c64354(cx: Cx) {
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
	ibaaa8b7a812f7cdb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38f89d80e026f25f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = i49538264eebbb5fc(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v31 = add_r(add_r(splat(v28 as u32), mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v31), 1);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39436ca4415fcef5(cx: Cx) {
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
	i14327cc695e7ac2e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i398a675d2eba6e1e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ib0daaba4dc3eadbc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i398de0b6b9f43d0c(cx: Cx) {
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
	i6b228001c7ab090b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39dc52a86288d497(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: u32;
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
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v18 = (cx.fp as u64).wrapping_add(3584);
		core::ptr::copy((a2 as u64) as *const u8, (v18 as u64) as *mut u8, 472);
		v20 = (cx.fp as u64).wrapping_add(3804);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(splat(v21 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a3));
		v26 = add64(splat64(v15 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = cge_r(v22, splat(v27 as u32));
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpy(at((cx.fp as u64).wrapping_add(20224), iota(0), 472), [(v18 as u64); 8], &v30, 472);
			v35 = ibc895dbd370fc0ce(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v22);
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
			v49 = v18.wrapping_add(232u64);
			v50 = (((v20 as u64)) as *const u32).read_unaligned();
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(splat(v50 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = v18.wrapping_add(56u64);
			v53 = cat_w(v22, R([vdupq_n_u32(0); 1]));
			v55 = add64(splat64(v52 as u64), mul64(v53, splat64(32u64 as u64)));
			v56 = v18.wrapping_add(16u64);
			v59 = ld_u32((0u64.wrapping_add((v56 as u64))) as *const u8, ix_on(v46, v22), 4);
			v60 = i5cfac7fea312e53a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, splat64(v49 as u64), v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	{ let i = words1(v24); stj_u64(v1, v64, |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39f3474b7815b2ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v42: u32;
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
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v155: u32;
	let mut v201: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v179: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v192: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v267: u32;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v272: u32;
	let mut v351: u64;
	let mut v352: R<2>;
	let mut v353: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v296: bool;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v298: bool;
	let mut v335: u32;
	let mut v301: u32;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v307: u32;
	let mut v308: R<1>;
	let mut v309: u32;
	let mut v311: u64;
	let mut v316: R<1>;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: u32;
	let mut v324: u32;
	let mut v325: R<1>;
	let mut v326: u32;
	let mut v328: u64;
	let mut v333: R<1>;
	v12 = k;
	v42 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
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
					'b16: {
						v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v118, v62, v123);
						v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v118, v62, v126);
						v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v132 = 4u32.wrapping_add(v131);
						v133 = (((v79 as u64)) as *const u32).read_unaligned();
						if v119 {
							if ((0u32 < v129)) {
								(v136, v137, v138, v139, v140, v141, v142) = (v118, 0u32, splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v144 = (((base_on(&v136, (v127.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v145 = bsl_r(v136, splat(v144 as u32), v138);
										v146 = v144;
										v150 = 384u32.wrapping_add(4u32.wrapping_mul(v146.wrapping_mul(v137).wrapping_add(3u32)));
										v151 = bsl_r(v136, splat(v150 as u32), v139);
										v152 = v150;
										v155 = (((base_on(&v136, (v127.wrapping_add(((v152 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v155.wrapping_shr(28u32 as u32) != 3u32)) {
											(v170, v171, v172) = (v140, v141, v142);
											break 'b24;
										} else {
											v177 = any(&v136);
											if v177 {
												v179 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v136, v124, v127, v137, v133);
												if v179 {
													v184 = bsl_r(v136, add_r(v140, splat(((v155 & 268435455u32)) as u32)), v140);
													(v170, v171, v172) = (v184, v141, v142);
													break 'b24;
												} else {
													v188 = bsl_r(v136, add_r(v141, splat(((v155 & 268435455u32)) as u32)), v141);
													v190 = bsl_r(v136, add_r(v142, splat(1u32 as u32)), v142);
													(v170, v171, v172) = (v140, v188, v190);
													break 'b24;
												}
											} else {
												(v170, v171, v172) = (v140, v141, v142);
												break 'b24;
											}
										}
									}
									v173 = bic_r(v136, v117);
									v174 = any(&v173);
									if v174 {
										v192 = v137.wrapping_add(1u32);
										if v174 {
											if ((v192 < v129)) {
												(v136, v137, v138, v139, v140, v141, v142) = (v173, v192, v145, v151, v170, v171, v172);
												continue 'l17;
											} else {
												(v159, v160, v161) = (v171, v170, v172);
												break 'b16;
											}
										} else {
											(v159, v160, v161) = (v171, v170, v172);
											break 'b16;
										}
									} else {
										(v159, v160, v161) = (v171, v170, v172);
										break 'b16;
									}
								}
							} else {
								(v159, v160, v161) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v159, v160, v161) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v162 = bic_r(v118, v117);
					v163 = any(&v162);
					if v163 {
						'b27: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b27;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b27;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v132);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v159))), R([vdupq_n_u32(0); 1])))[first(&v162) & 7] as u64);
						v224 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v163 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v160))), R([vdupq_n_u32(0); 1])))[first(&v162) & 7] as u64);
								v234 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v163 {
										'b48: {
											v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v62, v241);
											v243 = (((v213 as u64)) as *const u32).read_unaligned();
											v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v62, v243);
											v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v162, v62, v246);
											if v163 {
												if ((0u32 < v129)) {
													(v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v162, 0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v217 as u32), splat(v42 as u32), splat(v42 as u32), splat(v212 as u32));
													'l49: loop {
														'b54: {
															v260 = v127.wrapping_add(324u64);
															v261 = (((base_on(&v250, (v260 as u64)) as u64)) as *const u32).read_unaligned();
															v262 = bsl_r(v250, splat(v261 as u32), v252);
															v263 = v261;
															v267 = 384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v251).wrapping_add(3u32)));
															v268 = bsl_r(v250, splat(v267 as u32), v253);
															v269 = v267;
															v272 = (((base_on(&v250, (v127.wrapping_add(((v269 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v272.wrapping_shr(28u32 as u32) != 3u32)) {
																(v286, v287, v288, v289, v290, v291) = (v254, v255, v256, v257, v258, v259);
																break 'b54;
															} else {
																v296 = any(&v250);
																if v296 {
																	v298 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v250, v124, v127, v251, v133);
																	if v298 {
																		v301 = (((v260 as u64)) as *const u32).read_unaligned();
																		v302 = bsl_r(v250, splat(v301 as u32), v254);
																		v303 = v301;
																		v307 = 384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v251).wrapping_add(3u32)));
																		v308 = bsl_r(v250, splat(v307 as u32), v255);
																		v309 = v307;
																		v311 = v127.wrapping_add(((v309 as u64)));
																		(((v311 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v256))[last(&v250)] as u32));
																		v316 = bsl_r(v250, add_r(v256, splat(((v272 & 268435455u32)) as u32)), v256);
																		(v286, v287, v288, v289, v290, v291) = (v302, v308, v316, v257, v258, v259);
																		break 'b54;
																	} else {
																		v318 = (((v260 as u64)) as *const u32).read_unaligned();
																		v319 = bsl_r(v250, splat(v318 as u32), v257);
																		v320 = v318;
																		v324 = 384u32.wrapping_add(4u32.wrapping_mul(v320.wrapping_mul(v251).wrapping_add(3u32)));
																		v325 = bsl_r(v250, splat(v324 as u32), v258);
																		v326 = v324;
																		v328 = v127.wrapping_add(((v326 as u64)));
																		(((v328 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v259))[last(&v250)] as u32));
																		v333 = bsl_r(v250, add_r(v259, splat(((v272 & 268435455u32)) as u32)), v259);
																		(v286, v287, v288, v289, v290, v291) = (v254, v255, v256, v319, v325, v333);
																		break 'b54;
																	}
																} else {
																	(v286, v287, v288, v289, v290, v291) = (v254, v255, v256, v257, v258, v259);
																	break 'b54;
																}
															}
														}
														v292 = bic_r(v250, v117);
														v293 = any(&v292);
														if v293 {
															v335 = v251.wrapping_add(1u32);
															if v293 {
																if ((v335 < v129)) {
																	(v250, v251, v252, v253, v254, v255, v256, v257, v258, v259) = (v292, v335, v262, v268, v286, v287, v288, v289, v290, v291);
																	continue 'l49;
																} else {
																	(v276, v277) = (v291, v288);
																	break 'b48;
																}
															} else {
																(v276, v277) = (v291, v288);
																break 'b48;
															}
														} else {
															(v276, v277) = (v291, v288);
															break 'b48;
														}
													}
												} else {
													(v276, v277) = (splat(v212 as u32), splat(v217 as u32));
													break 'b48;
												}
											} else {
												(v276, v277) = (splat(v212 as u32), splat(v217 as u32));
												break 'b48;
											}
										}
										v278 = bic_r(v162, v117);
										v279 = any(&v278);
										if v279 {
											(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v276)[last(&v278)] as u32));
											(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
											(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v277)[last(&v278)] as u32));
											(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
											v351 = v247.wrapping_add(336u64);
											v352 = cat_w(v161, R([vdupq_n_u32(0); 1]));
											v353 = (((v351 as u64)) as *const u64).read_unaligned();
											(((v351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v353 as u64), v352))[last(&v278)] as u64));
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

