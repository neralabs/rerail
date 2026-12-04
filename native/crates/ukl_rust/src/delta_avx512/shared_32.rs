//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a5c931458ff8a6e(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v67: u64;
	let mut v73: u32;
	let mut v76: u32;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v99: R<1>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v146: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v152: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v183: u32;
	let mut v281: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v188: R<1>;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v208: R<1>;
	let mut v205: u32;
	let mut v206: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v265: u32;
	let mut v266: u32;
	let mut v232: u32;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: u32;
	let mut v257: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v25 = 0u32;
	(v27, v28, v29, v30, v31, v32) = (v0, v2, splat(v25 as u32), splat(v25 as u32), splat(v25 as u32), splat(v25 as u32));
	'l1: loop {
		(v34, v35, v36) = (v27, v28, v29);
		'l2: loop {
			'b7: {
				v37 = any(&v34);
				if v37 {
					'b8: {
						v43 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == 3u32);
						if v44 {
							v48 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v50 = bsl_r(v34, splat(if ((v48 != 0u32)) { u32::MAX } else { 0 }), splat(if v44 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b8;
						} else {
							v53 = splat(if v44 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v54 = v53;
					v55 = and_r(v34, v54);
					v56 = any(&v55);
					if v56 {
						'b23: {
							v58 = a0.wrapping_add(324u64);
							v59 = (((v58 as u64)) as *const u32).read_unaligned();
							v60 = v59.wrapping_sub(1u32);
							v61 = a0.wrapping_add(184u64);
							v63 = (((v61.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v64 = v63.wrapping_add(v60);
							v65 = (((v61 as u64)) as *const u64).read_unaligned();
							v67 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v73 = (((v65.wrapping_add(((v67.wrapping_add(((4u32.wrapping_mul(v60) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v58 as u64)) as *mut u32).write_unaligned(v73);
							v76 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v77 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v55, splat64(a0 as u64), splat64(v61 as u64), splat(v64 as u32), splat(v76 as u32));
							v79 = cne_r(v77, splat((0i64 as i32) as u32));
							v80 = and_r(v55, v79);
							v81 = bic_r(v55, v80);
							v82 = bic_r(v81, v35);
							v83 = any(&v82);
							if v83 {
								v87 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v89 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v90 = i937f47fc0b3b6c7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v82, splat64(a0 as u64), splat(v87 as u32), splat(v89 as u32), splat64(v61 as u64), splat(v64 as u32));
								v91 = v90;
								v92 = and_r(v82, v91);
								v93 = bsl_r(v92, splat(v64 as u32), v36);
								v94 = orr_r(v35, v92);
								(v97, v98) = (v94, v93);
								break 'b23;
							} else {
								(v97, v98) = (v35, v36);
								break 'b23;
							}
						}
						v99 = bic_r(v55, v97);
						(v34, v35, v36) = (v99, v97, v98);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v39 = bic_r(v27, v35);
				v40 = any(&v39);
				if v40 {
					'b20: {
						if v40 {
							v129 = a0.wrapping_add(324u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = a0.wrapping_add(328u64);
							v132 = (((v131 as u64)) as *const u32).read_unaligned();
							if ((v130 < v132)) {
								(v111, v112, v113, v114, v115, v116) = (v39, v30, v31, v32, v35, v36);
								'l24: loop {
									'b31: {
										v117 = a0.wrapping_add(316u64);
										v118 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v118 == 1u32)) {
											v139 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v141 = (((base_on(&v111, (a0.wrapping_add(320u64) as u64)) as u64)) as *const u32).read_unaligned();
											v142 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
											v143 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v139 as u64), 0u32, splat(v141 as u32), splat(v142 as u32));
											v144 = bsl_r(v111, v143, v112);
											(v149, v150, v151) = (v144, v113, v114);
											break 'b31;
										} else {
											'b38: {
												v146 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v146 == 4u32)) {
													v171 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
													v173 = (((base_on(&v111, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
													v175 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
													v180 = (((base_on(&v111, (v173.wrapping_add(((v175.wrapping_add(4u32.wrapping_mul(v171)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v181 = bsl_r(v111, splat(v180 as u32), v113);
													(v186, v187) = (v181, v114);
													break 'b38;
												} else {
													'b44: {
														v183 = (((base_on(&v111, (v117 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v183 == 5u32)) {
															v190 = a0.wrapping_add(184u64);
															v192 = (((base_on(&v111, (v190.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
															v194 = (((base_on(&v111, (v190.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
															v196 = (((base_on(&v111, (a0.wrapping_add(336u64) as u64)) as u64)) as *const u32).read_unaligned();
															v198 = v194.wrapping_add(((v196 as u64)));
															v199 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v200 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v111, splat64(v198 as u64), splat(v199 as u32));
															v203 = bsl_r(v111, add_r(splat(v192 as u32), (lo::<1, 2>(v200))), v114);
															v208 = v203;
															break 'b44;
														} else {
															v205 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
															v206 = bsl_r(v111, splat(v205 as u32), v114);
															v208 = v206;
															break 'b44;
														}
													}
													v209 = bsl_r(v111, v208, v113);
													(v186, v187) = (v209, v208);
													break 'b38;
												}
											}
											v188 = bsl_r(v111, v186, v112);
											(v149, v150, v151) = (v188, v186, v187);
											break 'b31;
										}
									}
									'b43: {
										v152 = (((base_on(&v111, (v129 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v111) { (((v129 as u64)) as *mut u32).write_unaligned(v152.wrapping_add(1u32)); }
										v155 = a0.wrapping_add(184u64);
										v157 = (((base_on(&v111, (v155.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v158 = clt_r(v149, splat(v157 as u32));
										v159 = v158;
										v160 = bic_r(v111, v159);
										v162 = (((base_on(&v160, (v155.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v165 = orr_r(v158, cge_r(v149, splat(v162 as u32)));
										v166 = and_r(v111, v165);
										v167 = bic_r(v111, v166);
										v168 = bic_r(v167, v115);
										v169 = any(&v168);
										if v169 {
											'b45: {
												v211 = (((v117 as u64)) as *const u32).read_unaligned();
												v212 = (v211 == 0u32);
												if v212 {
													v221 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
													v222 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v168, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v221 as u32));
													v224 = bsl_r(v168, cne_r(v222, splat((0i64 as i32) as u32)), splat(if v212 { u32::MAX } else { 0 }));
													v227 = v224;
													break 'b45;
												} else {
													v227 = splat(if v212 { u32::MAX } else { 0 });
													break 'b45;
												}
											}
											'b52: {
												v228 = v227;
												v229 = and_r(v168, v228);
												v230 = any(&v229);
												if v230 {
													v232 = (((v131 as u64)) as *const u32).read_unaligned();
													(((v129 as u64)) as *mut u32).write_unaligned(v232);
													v234 = orr_r(v166, v229);
													v237 = v234;
													break 'b52;
												} else {
													v237 = v166;
													break 'b52;
												}
											}
											v238 = bic_r(v168, v237);
											v239 = bic_r(v238, v115);
											v240 = any(&v239);
											if v240 {
												v243 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
												v244 = i87a0ee76edd6f381(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v239, splat64(a0 as u64), splat64(v155 as u64), v149, splat(v243 as u32));
												v246 = cne_r(v244, splat((0i64 as i32) as u32));
												v247 = and_r(v239, v246);
												v248 = orr_r(v237, v247);
												v249 = bic_r(v239, v248);
												v250 = bic_r(v249, v115);
												v251 = any(&v250);
												if v251 {
													v255 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v257 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
													v258 = i937f47fc0b3b6c7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v250, splat64(a0 as u64), splat(v255 as u32), splat(v257 as u32), splat64(v155 as u64), v149);
													v259 = v258;
													v260 = and_r(v250, v259);
													v261 = bsl_r(v260, v149, v116);
													v262 = orr_r(v115, v260);
													(v215, v216) = (v262, v261);
													break 'b43;
												} else {
													(v215, v216) = (v115, v116);
													break 'b43;
												}
											} else {
												(v215, v216) = (v115, v116);
												break 'b43;
											}
										} else {
											(v215, v216) = (v115, v116);
											break 'b43;
										}
									}
									v217 = bic_r(v111, v215);
									v218 = any(&v217);
									if v218 {
										v265 = (((v129 as u64)) as *const u32).read_unaligned();
										v266 = (((v131 as u64)) as *const u32).read_unaligned();
										if ((v265 < v266)) {
											(v111, v112, v113, v114, v115, v116) = (v217, v149, v150, v151, v215, v216);
											continue 'l24;
										} else {
											(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
											break 'b20;
										}
									} else {
										(v121, v122, v123, v124, v125) = (v215, v216, v149, v150, v151);
										break 'b20;
									}
								}
							} else {
								(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
								break 'b20;
							}
						} else {
							(v121, v122, v123, v124, v125) = (v35, v36, v30, v31, v32);
							break 'b20;
						}
					}
					v126 = bic_r(v39, v121);
					v127 = any(&v126);
					if v127 {
						v272 = a0.wrapping_add(312u64);
						v273 = (((v272 as u64)) as *const u32).read_unaligned();
						if ((v273 == 4294967295u32)) {
							v277 = bsl_r(v126, splat(4294967295u32 as u32), v122);
							v278 = orr_r(v121, v126);
							(v103, v104, v105, v106, v107) = (v278, v277, v123, v124, v125);
							break 'b15;
						} else {
							if v127 {
								v281 = (((v272 as u64)) as *const u32).read_unaligned();
								i8e8dd795430d88af(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v126, splat64(a0 as u64), splat(v281 as u32));
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							} else {
								(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
								break 'b15;
							}
						}
					} else {
						(v103, v104, v105, v106, v107) = (v121, v122, v123, v124, v125);
						break 'b15;
					}
				} else {
					(v103, v104, v105, v106, v107) = (v35, v36, v30, v31, v32);
					break 'b15;
				}
			}
			v108 = bic_r(v27, v103);
			v109 = any(&v108);
			if v109 {
				(v27, v28, v29, v30, v31, v32) = (v108, v103, v104, v105, v106, v107);
				continue 'l1;
			} else {
				return v104;
			}
		}
	}
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a8f044fc8b41228(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i7f7cab56413352e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `k0_pass_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a997efcf27da0b9(cx: Cx) {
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
	ie119040a2e005e83(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ac1fd6380e894ce(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v71: bool;
	let mut v88: u64;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v123: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v283: bool;
	let mut v243: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v292: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v346: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v306: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v321: bool;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v405: bool;
	let mut v331: R<1>;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v378: u32;
	let mut v379: bool;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v414: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v448: bool;
	let mut v340: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v400: R<1>;
	let mut v436: R<1>;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: bool;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v640: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v509: bool;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v659: bool;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v632: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v522: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v541: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: bool;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v695: R<1>;
	let mut v696: R<2>;
	let mut v697: R<1>;
	let mut v698: R<2>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v1122: bool;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v567: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v726: u64;
	let mut v727: u32;
	let mut v728: u32;
	let mut v729: u32;
	let mut v730: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v1133: R<2>;
	let mut v1135: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v598: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v609: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v758: bool;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v1143: R<2>;
	let mut v615: u64;
	let mut v616: u32;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v620: bool;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<1>;
	let mut v628: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v1091: R<1>;
	let mut v625: R<1>;
	let mut v766: R<1>;
	let mut v771: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v780: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v795: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v806: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v818: R<2>;
	let mut v819: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v836: bool;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v838: R<1>;
	let mut v1087: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: bool;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v852: R<2>;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v891: R<1>;
	let mut v895: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v919: R<1>;
	let mut v927: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v928: bool;
	let mut v1007: bool;
	let mut v930: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: bool;
	let mut v947: R<1>;
	let mut v1020: R<1>;
	let mut v1024: R<1>;
	let mut v1028: R<1>;
	let mut v1032: R<1>;
	let mut v1036: R<1>;
	let mut v1037: R<1>;
	let mut v1039: R<1>;
	let mut v1042: R<1>;
	let mut v1044: R<1>;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: bool;
	let mut v953: u64;
	let mut v954: u32;
	let mut v955: u32;
	let mut v956: u32;
	let mut v957: u32;
	let mut v958: bool;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: bool;
	let mut v1051: R<1>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1054: u32;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1057: bool;
	let mut v1058: R<1>;
	let mut v1061: R<1>;
	let mut v1080: R<2>;
	let mut v1081: R<1>;
	let mut v963: R<1>;
	let mut v966: R<1>;
	let mut v974: R<1>;
	let mut v1062: R<1>;
	let mut v1063: R<1>;
	let mut v1065: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: bool;
	let mut v975: bool;
	let mut v1075: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: bool;
	let mut v983: R<1>;
	let mut v991: R<1>;
	let mut v992: bool;
	let mut v995: R<1>;
	v28 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v59 = 0u32;
	v71 = false;
	v88 = (l64(a3)[first(&v28)] as u64);
	v90 = eq64(a3, splat64(v88 as u64));
	v91 = bic_r(v28, v90);
	v92 = any(&v91);
	if v92 {
		v94 = (cx.fp as u64 + 7936);
		v95 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v97 = (cx.fp as u64 + 62464);
		{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v95 as u64) as *mut u8, 176); }
		{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v28)] as *const u8, (v94 as u64) as *mut u8, 176); }
		v100 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
		v102 = ceq_r(v100, splat(4294967295u32 as u32));
		v103 = and_r(v28, v102);
		v104 = bic_r(v28, v103);
		v105 = any(&v104);
		if v105 {
			'b7: {
				v109 = (words1(v100)[first(&v104)] as u32);
				v110 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v104, a5, a3, v109);
				v112 = lda_u32(add64(a3, splat64(12u64 as u64)), v104);
				v117 = bsl_w(v104, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v100, v112), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v119 = lda_u32(add64(a3, splat64(16u64 as u64)), v104);
				v123 = bsl_w(v104, add64(splat64(a2 as u64), cat_w(mul_r(v100, v119), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v129 = mul64(cat_w(mul_r(v100, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v131 = bsl_w(v104, add64(splat64(a4 as u64), v129), splat64(a4 as u64));
				v133 = bsl_w(v104, add64(splat64(a5 as u64), v129), splat64(a5 as u64));
				v136 = add_r(mul_r(sub_r(splat(a27 as u32), v110), splat(16u32 as u32)), a28);
				v137 = lda_u32(a3, v104);
				v142 = lda_u32(add64(v131, mul64(cat_w(add_r(splat(0u32 as u32), v137), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v104);
				v143 = cge_r(v136, v142);
				v144 = v143;
				v145 = bic_r(v104, v144);
				v146 = any(&v145);
				if v146 {
					v150 = lda_u32(add64(v133, splat64(360u64 as u64)), v145);
					v151 = cne_r(v150, splat(0u32 as u32));
					v152 = v151;
					v153 = bic_r(v145, v152);
					v155 = lda_u32(add64(v133, splat64(364u64 as u64)), v153);
					v158 = bsl_r(v145, orr_r(v151, cne_r(v155, splat(0u32 as u32))), v143);
					v161 = v158;
					break 'b7;
				} else {
					v161 = v143;
					break 'b7;
				}
			}
			v162 = v161;
			v163 = and_r(v104, v162);
			v164 = orr_r(v103, v163);
			v165 = bic_r(v104, v164);
			v166 = any(&v165);
			if v166 {
				v169 = cne_r(v136, splat(0u32 as u32));
				v170 = and_r(v165, v169);
				v171 = orr_r(v164, v170);
				v172 = bic_r(v165, v171);
				v173 = any(&v172);
				if v173 {
					'b14: {
						v176 = fla(cx.fp as u64 + 19968, 208);
						v177 = fla(cx.fp as u64 + 26624, 208);
						v178 = (l64(v123)[first(&v172)] as u64);
						v180 = eq64(v123, splat64(v178 as u64));
						v181 = bic_r(v172, v180);
						v182 = any(&v181);
						if v182 {
							i7717e3a9e47519a6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
							v186 = fla(cx.fp as u64 + 59904, 208);
							cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 59904), &v172, 208);
							break 'b14;
						} else {
							ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v178);
							v190 = (cx.fp as u64 + 59904);
							cpy(at((cx.fp as u64 + 26624), iota(0), 208), [(v190 as u64); 16], &v172, 208);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v172, 208);
					v195 = lda_u32(add64(v117, splat64(40u64 as u64)), v172);
					v196 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, v94, v195);
					v197 = id042868f1661f654(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v172, splat64(v94 as u64), v123);
					v199 = lda_u32(add64(v196, splat64(484u64 as u64)), v172);
					v201 = lda_u32(add64(v196, splat64(480u64 as u64)), v172);
					v203 = lda_u32(add64(v196, splat64(488u64 as u64)), v172);
					v204 = add64(v196, splat64(504u64 as u64));
					v205 = lda_u32(v204, v172);
					(v207, v208, v209) = (v172, splat(0u32 as u32), splat(v59 as u32));
					'l15: loop {
						'b20: {
							v210 = any(&v207);
							if v210 {
								v213 = clt_r(v208, v197);
								v214 = and_r(v207, v213);
								v215 = any(&v214);
								if v215 {
									'b27: {
										v219 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v208));
										v222 = lda_u32(add64(v196, cat_w(v219, R([vdupq_n_u32(0); 1]))), v214);
										v226 = lda_u32(add64(v196, cat_w(add_r(v219, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v214);
										v230 = lda_u32(add64(v196, cat_w(add_r(v219, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v214);
										v231 = ceq_r(v230, splat(0u32 as u32));
										v234 = and_r(v231, cgt_r(v226, splat(0u32 as u32)));
										v235 = and_r(v214, v234);
										v236 = any(&v235);
										if v236 {
											'b31: {
												v243 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v222)), R([vdupq_n_u32(0); 1]))), v235);
												v247 = lda_u32(add64(v196, cat_w(add_r(v243, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v235);
												v248 = cne_r(v247, splat(0u32 as u32));
												v249 = v248;
												v250 = and_r(v235, v249);
												v251 = any(&v250);
												if v251 {
													v267 = (l64(v196)[first(&v250)] as u64);
													v268 = (words1(v243)[first(&v250)] as u32);
													v269 = ie400200122a37830(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v250, v267, v268);
													v270 = bsl_r(v250, splat(if v269 { u32::MAX } else { 0 }), v248);
													v273 = v270;
													break 'b31;
												} else {
													v273 = v248;
													break 'b31;
												}
											}
											v274 = bsl_r(v235, v273, splat(if false { u32::MAX } else { 0 }));
											v254 = v274;
											break 'b27;
										} else {
											v254 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v257 = add64(v196, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
									v258 = v254;
									v259 = and_r(v214, v258);
									v260 = bic_r(v214, v258);
									v262 = bsl_r(v260, splat(0u32 as u32), bsl_r(v259, splat(1u32 as u32), v209));
									sta_u32(v257, v214, v262);
									v264 = bic_r(v214, v171);
									v265 = any(&v264);
									if v265 {
										v277 = bsl_r(v264, add_r(v208, splat(1u32 as u32)), v208);
										(v207, v208, v209) = (v264, v277, v262);
										continue 'l15;
									} else {
										(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
										break 'b20;
									}
								} else {
									(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
									break 'b20;
								}
							} else {
								(v280, v281, v282) = (v172, splat(0u32 as u32), splat(v59 as u32));
								break 'b20;
							}
						}
						'l20: loop {
							'b30: {
								v283 = any(&v280);
								if v283 {
									v286 = clt_r(v281, v197);
									v287 = and_r(v280, v286);
									v288 = any(&v287);
									if v288 {
										'b38: {
											v292 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v281));
											v295 = add64(v196, cat_w(add_r(v292, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
											v296 = lda_u32(v295, v287);
											v298 = cne_r(and_r(v296, splat(1u32 as u32)), splat(0u32 as u32));
											v299 = v298;
											v300 = and_r(v287, v299);
											v301 = any(&v300);
											if v301 {
												v306 = lda_u32(add64(v196, cat_w(v292, R([vdupq_n_u32(0); 1]))), v300);
												v311 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v306)), R([vdupq_n_u32(0); 1]))), v300);
												v315 = lda_u32(add64(v196, cat_w(add_r(v311, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v300);
												v316 = bsl_r(v300, v315, v282);
												v317 = (l64(v196)[first(&v300)] as u64);
												v318 = (words1(v197)[first(&v300)] as u32);
												v319 = (words1(v203)[first(&v300)] as u32);
												v320 = (words1(v316)[first(&v300)] as u32);
												v321 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v300, v317, v318, v319, v320, v320);
												v322 = bsl_r(v300, splat(if v321 { u32::MAX } else { 0 }), v298);
												(v325, v326) = (v322, v316);
												break 'b38;
											} else {
												(v325, v326) = (v298, v282);
												break 'b38;
											}
										}
										'b48: {
											v327 = v325;
											v328 = and_r(v287, v327);
											v329 = any(&v328);
											if v329 {
												v331 = lda_u32(v295, v328);
												sta_u32(v295, v328, orr_r(v331, splat(2u32 as u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v336 = bic_r(v287, v171);
										v337 = any(&v336);
										if v337 {
											v340 = bsl_r(v336, add_r(v281, splat(1u32 as u32)), v281);
											(v280, v281, v282) = (v336, v340, v326);
											continue 'l20;
										} else {
											(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
											break 'b30;
										}
									} else {
										(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b30;
									}
								} else {
									(v343, v344, v345) = (v172, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b30;
								}
							}
							'l30: loop {
								'b41: {
									v346 = any(&v343);
									if v346 {
										v349 = clt_r(v344, v197);
										v350 = and_r(v343, v349);
										v351 = any(&v350);
										if v351 {
											'b49: {
												v355 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v344));
												v359 = lda_u32(add64(v196, cat_w(add_r(v355, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v350);
												v360 = ceq_r(v359, splat(0u32 as u32));
												v361 = v360;
												v362 = and_r(v350, v361);
												v366 = lda_u32(add64(v196, cat_w(add_r(v355, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v369 = bsl_r(v350, and_r(v360, cgt_r(v366, splat(0u32 as u32))), v345);
												v370 = v369;
												v371 = and_r(v350, v370);
												v372 = any(&v371);
												if v372 {
													v375 = (l64(v196)[first(&v371)] as u64);
													v376 = (words1(v197)[first(&v371)] as u32);
													v377 = (words1(v203)[first(&v371)] as u32);
													v378 = (words1(v344)[first(&v371)] as u32);
													v379 = i148025da1d3824a9(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v371, v375, v376, v377, v378);
													v380 = bsl_r(v371, splat(if v379 { u32::MAX } else { 0 }), v369);
													v383 = v380;
													break 'b49;
												} else {
													v383 = v369;
													break 'b49;
												}
											}
											'b61: {
												v384 = v383;
												v385 = and_r(v350, v384);
												v386 = any(&v385);
												if v386 {
													v390 = add64(v196, cat_w(add_r(v355, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
													v391 = lda_u32(v390, v385);
													sta_u32(v390, v385, orr_r(v391, splat(8u32 as u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v396 = bic_r(v350, v171);
											v397 = any(&v396);
											if v397 {
												v400 = bsl_r(v396, add_r(v344, splat(1u32 as u32)), v344);
												(v343, v344, v345) = (v396, v400, v369);
												continue 'l30;
											} else {
												(v403, v404) = (v172, splat(0u32 as u32));
												break 'b41;
											}
										} else {
											(v403, v404) = (v172, splat(0u32 as u32));
											break 'b41;
										}
									} else {
										(v403, v404) = (v172, splat(0u32 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b52: {
										v405 = any(&v403);
										if v405 {
											v408 = clt_r(v404, v197);
											v409 = and_r(v403, v408);
											v410 = any(&v409);
											if v410 {
												'b62: {
													v414 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v404));
													v418 = lda_u32(add64(v196, cat_w(add_r(v414, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v409);
													v421 = cne_r(and_r(v418, splat(8u32 as u32)), splat(0u32 as u32));
													v422 = and_r(v409, v421);
													v423 = any(&v422);
													if v423 {
														sta_u32(add64(v196, cat_w(add_r(v414, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v422, splat(9u32 as u32));
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v432 = bic_r(v409, v171);
												v433 = any(&v432);
												if v433 {
													v436 = bsl_r(v432, add_r(v404, splat(1u32 as u32)), v404);
													(v403, v404) = (v432, v436);
													continue 'l41;
												} else {
													(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v172, splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v448 = any(&v439);
											if v448 {
												v457 = clt_r(v440, v197);
												v458 = and_r(v439, v457);
												v459 = any(&v458);
												if v459 {
													'b75: {
														v463 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v440));
														v466 = lda_u32(add64(v196, cat_w(v463, R([vdupq_n_u32(0); 1]))), v458);
														v470 = lda_u32(add64(v196, cat_w(add_r(v463, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v458);
														v474 = lda_u32(add64(v196, cat_w(add_r(v463, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v458);
														v476 = cne_r(v474, splat(0u32 as u32));
														v477 = and_r(v458, v476);
														v478 = bic_r(v458, v477);
														v479 = bic_r(v478, v171);
														v480 = any(&v479);
														if v480 {
															v483 = (l64(v196)[first(&v479)] as u64);
															v484 = (words1(v197)[first(&v479)] as u32);
															v485 = (words1(v203)[first(&v479)] as u32);
															v486 = (words1(v440)[first(&v479)] as u32);
															v487 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v479, v483, v484, v485, v486);
															(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v479, splat(0u32 as u32), v441, v442, v443, v444, v445, v446, v447);
															'l74: loop {
																v509 = any(&v500);
																if v509 {
																	v512 = clt_r(v501, v470);
																	v513 = and_r(v500, v512);
																	v514 = any(&v513);
																	if v514 {
																		'b94: {
																			v522 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), add_r(v466, v501))), R([vdupq_n_u32(0); 1]))), v513);
																			v526 = lda_u32(add64(v196, cat_w(add_r(v522, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v513);
																			v528 = ceq_r(v526, splat(0u32 as u32));
																			v529 = and_r(v513, v528);
																			v530 = bsl_r(v529, splat(0u32 as u32), v502);
																			v531 = bic_r(v513, v529);
																			v533 = ceq_r(v526, splat(2u32 as u32));
																			v534 = and_r(v531, v533);
																			v535 = bsl_r(v534, splat(3u32 as u32), v530);
																			v536 = orr_r(v529, v534);
																			v537 = bic_r(v531, v536);
																			v541 = lda_u32(add64(v196, cat_w(add_r(v522, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v537);
																			v543 = ceq_r(v541, splat(4294967295u32 as u32));
																			v544 = and_r(v537, v543);
																			v545 = bic_r(v537, v543);
																			v547 = bsl_r(v545, splat(2u32 as u32), bsl_r(v544, splat(1u32 as u32), v503));
																			v548 = bsl_r(v537, v547, v535);
																			if v487 {
																				v552 = bsl_r(v513, ceq_r(v548, splat(3u32 as u32)), splat(if v487 { u32::MAX } else { 0 }));
																				v555 = v552;
																				break 'b94;
																			} else {
																				v555 = splat(if v487 { u32::MAX } else { 0 });
																				break 'b94;
																			}
																		}
																		'b105: {
																			v556 = v555;
																			v557 = and_r(v513, v556);
																			v558 = bic_r(v513, v557);
																			v559 = bic_r(v558, v171);
																			v560 = any(&v559);
																			if v560 {
																				'b112: {
																					v563 = ceq_r(v548, splat(0u32 as u32));
																					v564 = and_r(v559, v563);
																					v565 = bic_r(v559, v563);
																					v567 = bsl_r(v564, add_r(v504, splat(1u32 as u32)), v504);
																					v569 = ceq_r(v548, splat(1u32 as u32));
																					v570 = and_r(v565, v569);
																					v571 = bic_r(v565, v569);
																					v573 = bsl_r(v570, add_r(v505, splat(1u32 as u32)), v505);
																					v574 = ceq_r(v548, splat(2u32 as u32));
																					v575 = v574;
																					v576 = and_r(v571, v575);
																					v577 = bic_r(v571, v575);
																					v579 = bsl_r(v576, add_r(v506, splat(1u32 as u32)), v506);
																					v581 = bsl_r(v577, add_r(v507, splat(1u32 as u32)), v507);
																					v582 = and_r(v559, v575);
																					v583 = any(&v582);
																					if v583 {
																						'b119: {
																							v598 = lda_u32(add64(v196, cat_w(add_r(add_r(v522, splat(48u32 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v582);
																							v602 = lda_u32(add64(v196, cat_w(add_r(v522, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v582);
																							v603 = ceq_r(v598, v602);
																							v604 = v603;
																							v605 = bic_r(v582, v604);
																							v606 = any(&v605);
																							if v606 {
																								v615 = (l64(v196)[first(&v605)] as u64);
																								v616 = (words1(v197)[first(&v605)] as u32);
																								v617 = (words1(v203)[first(&v605)] as u32);
																								v618 = (words1(v598)[first(&v605)] as u32);
																								v619 = (words1(v602)[first(&v605)] as u32);
																								v620 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v605, v615, v616, v617, v618, v619);
																								v621 = bsl_r(v605, splat(if v620 { u32::MAX } else { 0 }), v603);
																								v624 = v621;
																								break 'b119;
																							} else {
																								v624 = v603;
																								break 'b119;
																							}
																						}
																						v625 = bsl_r(v582, v624, v574);
																						v609 = v625;
																						break 'b112;
																					} else {
																						v609 = v574;
																						break 'b112;
																					}
																				}
																				v610 = v609;
																				v611 = and_r(v559, v610);
																				v613 = bsl_r(v611, add_r(v508, splat(1u32 as u32)), v508);
																				(v586, v587, v588, v589, v590) = (v567, v573, v579, v581, v613);
																				break 'b105;
																			} else {
																				(v586, v587, v588, v589, v590) = (v504, v505, v506, v507, v508);
																				break 'b105;
																			}
																		}
																		v591 = bic_r(v513, v171);
																		v592 = any(&v591);
																		if v592 {
																			v628 = bsl_r(v591, add_r(v501, splat(1u32 as u32)), v501);
																			(v500, v501, v502, v503, v504, v505, v506, v507, v508) = (v591, v628, v548, v547, v586, v587, v588, v589, v590);
																			continue 'l74;
																		} else {
																			(v490, v491, v492, v493, v494, v495, v496) = (v548, v547, v586, v587, v588, v589, v590);
																			break 'b75;
																		}
																	} else {
																		(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																		break 'b75;
																	}
																} else {
																	(v490, v491, v492, v493, v494, v495, v496) = (v502, v503, v504, v505, v506, v507, v508);
																	break 'b75;
																}
															}
														} else {
															(v490, v491, v492, v493, v494, v495, v496) = (v441, v442, v443, v444, v445, v446, v447);
															break 'b75;
														}
													}
													v497 = bic_r(v458, v171);
													v498 = any(&v497);
													if v498 {
														v632 = bsl_r(v497, add_r(v440, splat(1u32 as u32)), v440);
														(v439, v440, v441, v442, v443, v444, v445, v446, v447) = (v497, v632, v490, v491, v492, v493, v494, v495, v496);
														continue 'l52;
													} else {
														(v450, v451, v452, v453, v454) = (v492, v493, v494, v496, v495);
														break 'b65;
													}
												} else {
													(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
													break 'b65;
												}
											} else {
												(v450, v451, v452, v453, v454) = (v443, v444, v445, v447, v446);
												break 'b65;
											}
										}
										if v173 {
											v636 = add_r(v205, mul_r(splat(4u32 as u32), v450));
											v638 = add_r(v636, mul_r(splat(4u32 as u32), v451));
											v640 = add_r(v638, mul_r(splat(4u32 as u32), v452));
											(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v172, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v59 as u32), splat(v59 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, splat(0u32 as u32), splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v659 = any(&v643);
													if v659 {
														v670 = clt_r(v644, v197);
														v671 = and_r(v643, v670);
														v672 = any(&v671);
														if v672 {
															'b95: {
																v676 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v644));
																v679 = lda_u32(add64(v196, cat_w(v676, R([vdupq_n_u32(0); 1]))), v671);
																v683 = lda_u32(add64(v196, cat_w(add_r(v676, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v671);
																v687 = lda_u32(add64(v196, cat_w(add_r(v676, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v671);
																v689 = cne_r(v687, splat(0u32 as u32));
																v690 = and_r(v671, v689);
																v691 = any(&v690);
																if v691 {
																	v695 = bsl_r(v690, add_r(v645, splat(1u32 as u32)), v645);
																	v696 = fla(cx.fp as u64 + 20144, 208);
																	v697 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v698 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v697, v644, 0u32);
																	v699 = lo::<1, 2>(v698);
																	v700 = ld_u32(((cx.fp as u64 + 20144)) as *const u8, iota(0), 208);
																	v701 = i321d6cce1407f050(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v690, v94, v700, v644, 1u32);
																	v702 = lo::<1, 2>(v701);
																	v703 = ceq_r(v646, splat(0u32 as u32));
																	v705 = orr_r(v703, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v699.0[r]), vreinterpretq_s32_u32(v647.0[r])))));
																	v706 = ceq_r(v699, v647);
																	v710 = orr_r(v705, and_r(v706, clt_r(v702, v648)));
																	v711 = and_r(v690, v710);
																	v712 = bsl_r(v711, v699, v647);
																	v713 = bsl_r(v711, v702, v648);
																	v714 = bsl_r(v711, v687, v646);
																	(v717, v718, v719, v720, v721) = (v690, v695, v714, v712, v713);
																	break 'b95;
																} else {
																	(v717, v718, v719, v720, v721) = (v58, v645, v646, v647, v648);
																	break 'b95;
																}
															}
															'b107: {
																v722 = bic_r(v671, v717);
																v723 = bic_r(v722, v171);
																v724 = any(&v723);
																if v724 {
																	v726 = (l64(v196)[first(&v723)] as u64);
																	v727 = (words1(v197)[first(&v723)] as u32);
																	v728 = (words1(v203)[first(&v723)] as u32);
																	v729 = (words1(v644)[first(&v723)] as u32);
																	v730 = idf91583f8af6f884(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v723, v726, v727, v728, v729);
																	(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v723, splat(0u32 as u32), v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	'l106: loop {
																		v758 = any(&v746);
																		if v758 {
																			v761 = clt_r(v747, v683);
																			v762 = and_r(v746, v761);
																			v763 = any(&v762);
																			if v763 {
																				'b124: {
																					v766 = add_r(v679, v747);
																					v771 = lda_u32(add64(v196, cat_w(add_r(v203, mul_r(splat(4u32 as u32), v766)), R([vdupq_n_u32(0); 1]))), v762);
																					v775 = lda_u32(add64(v196, cat_w(add_r(v771, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v762);
																					v776 = add_r(v771, splat(48u32 as u32));
																					v780 = lda_u32(add64(v196, cat_w(add_r(v771, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v762);
																					v782 = ceq_r(v780, splat(0u32 as u32));
																					v783 = and_r(v762, v782);
																					v784 = bsl_r(v783, splat(0u32 as u32), v748);
																					v785 = bic_r(v762, v783);
																					v787 = ceq_r(v780, splat(2u32 as u32));
																					v788 = and_r(v785, v787);
																					v789 = bsl_r(v788, splat(3u32 as u32), v784);
																					v790 = orr_r(v783, v788);
																					v791 = bic_r(v785, v790);
																					v795 = lda_u32(add64(v196, cat_w(add_r(v771, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v791);
																					v797 = ceq_r(v795, splat(4294967295u32 as u32));
																					v798 = and_r(v791, v797);
																					v799 = bic_r(v791, v797);
																					v801 = bsl_r(v799, splat(2u32 as u32), bsl_r(v798, splat(1u32 as u32), v749));
																					v802 = bsl_r(v791, v801, v789);
																					if v730 {
																						v806 = bsl_r(v762, ceq_r(v802, splat(3u32 as u32)), splat(if v730 { u32::MAX } else { 0 }));
																						v809 = v806;
																						break 'b124;
																					} else {
																						v809 = splat(if v730 { u32::MAX } else { 0 });
																						break 'b124;
																					}
																				}
																				'b128: {
																					v810 = v809;
																					v811 = and_r(v762, v810);
																					v812 = bic_r(v762, v811);
																					v813 = bic_r(v812, v171);
																					v814 = any(&v813);
																					if v814 {
																						v818 = add64(v196, cat_w(add_r(v771, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																						v819 = lda_u32(v818, v813);
																						(v833, v834, v835) = (v813, splat(0u32 as u32), splat(4294967295u32 as u32));
																						'l127: loop {
																							'b135: {
																								v836 = any(&v833);
																								if v836 {
																									v864 = clt_r(v834, splat(8u32 as u32));
																									v867 = and_r(v864, ceq_r(v835, splat(4294967295u32 as u32)));
																									v868 = and_r(v833, v867);
																									v869 = any(&v868);
																									if v869 {
																										v872 = cne_r(v819, splat(0u32 as u32));
																										v873 = v872;
																										v874 = and_r(v868, v873);
																										v880 = lda_u32(add64(v196, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v834))), R([vdupq_n_u32(0); 1]))), v874);
																										v883 = and_r(v872, ceq_r(v880, v819));
																										v884 = and_r(v868, v883);
																										v885 = bsl_r(v884, v834, v835);
																										v886 = bic_r(v868, v171);
																										v887 = any(&v886);
																										if v887 {
																											v891 = bsl_r(v886, add_r(v834, splat(1u32 as u32)), v834);
																											(v833, v834, v835) = (v886, v891, v885);
																											continue 'l127;
																										} else {
																											v838 = v885;
																											break 'b135;
																										}
																									} else {
																										v838 = v835;
																										break 'b135;
																									}
																								} else {
																									v838 = v835;
																									break 'b135;
																								}
																							}
																							'b140: {
																								sta_u32(add64(v196, cat_w(add_r(v771, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v813, v838);
																								v843 = ceq_r(v838, splat(4294967295u32 as u32));
																								v844 = ceq_r(v802, splat(0u32 as u32));
																								v846 = and_r(v843, v844);
																								v847 = and_r(v813, v846);
																								v849 = bsl_r(v847, add_r(v750, splat(1u32 as u32)), v750);
																								v852 = add64(v196, cat_w(add_r(v771, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
																								v853 = lda_u32(v852, v813);
																								v855 = cgt_r(v853, v751);
																								v856 = and_r(v813, v855);
																								v857 = lda_u32(v852, v856);
																								v858 = bsl_r(v856, v857, v751);
																								v859 = v844;
																								v860 = and_r(v813, v859);
																								v861 = bic_r(v813, v859);
																								v862 = any(&v860);
																								if v862 {
																									v895 = bsl_r(v860, add_r(v752, splat(1u32 as u32)), v752);
																									sta_u32(add64(v196, cat_w(add_r(v205, mul_r(splat(4u32 as u32), v752)), R([vdupq_n_u32(0); 1]))), v860, v766);
																									v903 = v895;
																									break 'b140;
																								} else {
																									v903 = v752;
																									break 'b140;
																								}
																							}
																							'b145: {
																								v904 = any(&v861);
																								if v904 {
																									'b146: {
																										v907 = ceq_r(v802, splat(1u32 as u32));
																										v908 = and_r(v861, v907);
																										v909 = bic_r(v861, v907);
																										v910 = any(&v908);
																										if v910 {
																											v919 = bsl_r(v908, add_r(v753, splat(1u32 as u32)), v753);
																											sta_u32(add64(v196, cat_w(add_r(v636, mul_r(splat(4u32 as u32), v753)), R([vdupq_n_u32(0); 1]))), v908, v766);
																											v927 = v919;
																											break 'b146;
																										} else {
																											v927 = v753;
																											break 'b146;
																										}
																									}
																									v928 = any(&v909);
																									if v928 {
																										'b159: {
																											v930 = ceq_r(v802, splat(2u32 as u32));
																											v931 = v930;
																											v932 = and_r(v909, v931);
																											v933 = any(&v932);
																											if v933 {
																												'b164: {
																													v939 = lda_u32(add64(v196, cat_w(add_r(v776, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v932);
																													v940 = lda_u32(v818, v932);
																													v941 = ceq_r(v939, v940);
																													v942 = v941;
																													v943 = bic_r(v932, v942);
																													v944 = any(&v943);
																													if v944 {
																														v953 = (l64(v196)[first(&v943)] as u64);
																														v954 = (words1(v197)[first(&v943)] as u32);
																														v955 = (words1(v203)[first(&v943)] as u32);
																														v956 = (words1(v939)[first(&v943)] as u32);
																														v957 = (words1(v940)[first(&v943)] as u32);
																														v958 = ia88cb292b5850eca(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v943, v953, v954, v955, v956, v957);
																														v959 = bsl_r(v943, splat(if v958 { u32::MAX } else { 0 }), v941);
																														v962 = v959;
																														break 'b164;
																													} else {
																														v962 = v941;
																														break 'b164;
																													}
																												}
																												v963 = bsl_r(v932, v962, v930);
																												v947 = v963;
																												break 'b159;
																											} else {
																												v947 = v930;
																												break 'b159;
																											}
																										}
																										'b168: {
																											v948 = v947;
																											v949 = and_r(v909, v948);
																											v950 = bic_r(v909, v948);
																											v951 = any(&v949);
																											if v951 {
																												v966 = bsl_r(v949, add_r(v754, splat(1u32 as u32)), v754);
																												sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v754)), R([vdupq_n_u32(0); 1]))), v949, v766);
																												v974 = v966;
																												break 'b168;
																											} else {
																												v974 = v754;
																												break 'b168;
																											}
																										}
																										v975 = any(&v950);
																										if v975 {
																											'b175: {
																												v977 = and_r(v950, v931);
																												v978 = bic_r(v950, v931);
																												v979 = any(&v977);
																												if v979 {
																													v983 = bsl_r(v977, add_r(v755, splat(1u32 as u32)), v755);
																													sta_u32(add64(v196, cat_w(add_r(v638, mul_r(splat(4u32 as u32), v755)), R([vdupq_n_u32(0); 1]))), v977, v766);
																													v991 = v983;
																													break 'b175;
																												} else {
																													v991 = v755;
																													break 'b175;
																												}
																											}
																											v992 = any(&v978);
																											if v992 {
																												v995 = bsl_r(v978, add_r(v756, splat(1u32 as u32)), v756);
																												sta_u32(add64(v196, cat_w(add_r(v640, mul_r(splat(4u32 as u32), v756)), R([vdupq_n_u32(0); 1]))), v978, v766);
																												(v913, v914, v915, v916) = (v927, v974, v991, v995);
																												break 'b145;
																											} else {
																												(v913, v914, v915, v916) = (v927, v974, v991, v756);
																												break 'b145;
																											}
																										} else {
																											(v913, v914, v915, v916) = (v927, v974, v755, v756);
																											break 'b145;
																										}
																									} else {
																										(v913, v914, v915, v916) = (v927, v754, v755, v756);
																										break 'b145;
																									}
																								} else {
																									(v913, v914, v915, v916) = (v753, v754, v755, v756);
																									break 'b145;
																								}
																							}
																							(v1003, v1004, v1005, v1006) = (v813, splat(0u32 as u32), v776, v757);
																							'l147: loop {
																								'b156: {
																									v1007 = any(&v1003);
																									if v1007 {
																										v1013 = clt_r(v1004, v775);
																										v1014 = and_r(v1003, v1013);
																										v1015 = any(&v1014);
																										if v1015 {
																											'b167: {
																												v1020 = lda_u32(add64(v196, cat_w(v1005, R([vdupq_n_u32(0); 1]))), v1014);
																												v1024 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1028 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1032 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1036 = lda_u32(add64(v196, cat_w(add_r(v1005, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v1014);
																												v1037 = cne_r(v1020, splat(5u32 as u32));
																												v1039 = and_r(v1037, cne_r(v1020, splat(7u32 as u32)));
																												v1042 = and_r(v1039, ceq_r(and_r(v1032, splat(255u32 as u32)), splat(255u32 as u32)));
																												v1044 = and_r(v1042, cne_r(v1036, splat(0u32 as u32)));
																												v1045 = v1044;
																												v1046 = and_r(v1014, v1045);
																												v1047 = any(&v1046);
																												if v1047 {
																													v1051 = orr_r(v1028, R(core::array::from_fn(|r| vshlq_u32(v1036.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																													v1052 = (l64(v196)[first(&v1046)] as u64);
																													v1053 = (words1(v199)[first(&v1046)] as u32);
																													v1054 = (words1(v201)[first(&v1046)] as u32);
																													v1055 = (words1(v1024)[first(&v1046)] as u32);
																													v1056 = (words1(v1051)[first(&v1046)] as u32);
																													v1057 = ic54616cb27ebf801(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v1046, v1052, v1053, v1054, v1055, v1056);
																													v1058 = bsl_r(v1046, splat(if v1057 { u32::MAX } else { 0 }), v1044);
																													v1061 = v1058;
																													break 'b167;
																												} else {
																													v1061 = v1044;
																													break 'b167;
																												}
																											}
																											v1062 = v1061;
																											v1063 = and_r(v1014, v1062);
																											v1065 = bsl_r(v1063, add_r(v1006, splat(1u32 as u32)), v1006);
																											v1070 = bsl_r(v1014, add_r(v1005, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v1028)))), v1005);
																											v1071 = bic_r(v1014, v171);
																											v1072 = any(&v1071);
																											if v1072 {
																												v1075 = bsl_r(v1071, add_r(v1004, splat(1u32 as u32)), v1004);
																												(v1003, v1004, v1005, v1006) = (v1071, v1075, v1070, v1065);
																												continue 'l147;
																											} else {
																												(v1009, v1010) = (v1070, v1065);
																												break 'b156;
																											}
																										} else {
																											(v1009, v1010) = (v1005, v1006);
																											break 'b156;
																										}
																									} else {
																										(v1009, v1010) = (v1005, v1006);
																										break 'b156;
																									}
																								}
																								if v730 {
																									v1080 = add64(v196, cat_w(add_r(v1009, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
																									v1081 = lda_u32(v1080, v813);
																									sta_u32(v1080, v813, orr_r(v1081, splat(16777216u32 as u32)));
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								} else {
																									(v822, v823, v824, v825, v826, v827, v828, v829) = (v849, v858, v903, v913, v914, v915, v916, v1010);
																									break 'b128;
																								}
																							}
																						}
																					} else {
																						(v822, v823, v824, v825, v826, v827, v828, v829) = (v750, v751, v752, v753, v754, v755, v756, v757);
																						break 'b128;
																					}
																				}
																				v830 = bic_r(v762, v171);
																				v831 = any(&v830);
																				if v831 {
																					v1087 = bsl_r(v830, add_r(v747, splat(1u32 as u32)), v747);
																					(v746, v747, v748, v749, v750, v751, v752, v753, v754, v755, v756, v757) = (v830, v1087, v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					continue 'l106;
																				} else {
																					(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v802, v801, v822, v823, v824, v825, v826, v827, v828, v829);
																					break 'b107;
																				}
																			} else {
																				(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																				break 'b107;
																			}
																		} else {
																			(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v748, v749, v750, v751, v752, v753, v754, v755, v756, v757);
																			break 'b107;
																		}
																	}
																} else {
																	(v733, v734, v735, v736, v737, v738, v739, v740, v741, v742) = (v649, v650, v651, v652, v653, v654, v655, v656, v657, v658);
																	break 'b107;
																}
															}
															v743 = bic_r(v671, v171);
															v744 = any(&v743);
															if v744 {
																v1091 = bsl_r(v743, add_r(v644, splat(1u32 as u32)), v644);
																(v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658) = (v743, v1091, v718, v719, v720, v721, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742);
																continue 'l76;
															} else {
																(v661, v662, v663, v664, v665, v666, v667) = (v742, v718, v736, v735, v719, v720, v721);
																break 'b87;
															}
														} else {
															(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
															break 'b87;
														}
													} else {
														(v661, v662, v663, v664, v665, v666, v667) = (v658, v645, v652, v651, v646, v647, v648);
														break 'b87;
													}
												}
												if v173 {
													'b102: {
														sta_u32(add64(v196, splat64(476u64 as u64)), v172, v661);
														sta_u32(add64(v196, splat64(460u64 as u64)), v172, v662);
														sta_u32(add64(v196, splat64(496u64 as u64)), v172, v663);
														sta_u32(add64(v196, splat64(500u64 as u64)), v172, v450);
														sta_u32(v204, v172, v205);
														sta_u32(add64(v196, splat64(512u64 as u64)), v172, v451);
														sta_u32(add64(v196, splat64(516u64 as u64)), v172, v636);
														sta_u32(add64(v196, splat64(520u64 as u64)), v172, v452);
														sta_u32(add64(v196, splat64(524u64 as u64)), v172, v638);
														sta_u32(add64(v196, splat64(528u64 as u64)), v172, v454);
														sta_u32(add64(v196, splat64(532u64 as u64)), v172, v640);
														sta_u32(add64(v196, splat64(508u64 as u64)), v172, v664);
														sta_u32(add64(v196, splat64(536u64 as u64)), v172, v453);
														v1120 = cne_r(v665, splat(0u32 as u32));
														v1121 = and_r(v172, v1120);
														v1122 = any(&v1121);
														if v1122 {
															sta_u32(add64(v196, splat64(464u64 as u64)), v1121, v665);
															sta_u32(add64(v196, splat64(468u64 as u64)), v1121, v666);
															sta_u32(add64(v196, splat64(472u64 as u64)), v1121, v667);
															break 'b102;
														} else {
															break 'b102;
														}
													}
													v1133 = add64(v133, splat64(408u64 as u64));
													v1135 = lda_u32(add64(v196, splat64(492u64 as u64)), v172);
													sta_u32(v1133, v172, sub_r(v1135, splat(320u32 as u32)));
													v1139 = cne_r(v662, splat(0u32 as u32));
													v1140 = and_r(v172, v1139);
													v1141 = any(&v1140);
													if v1141 {
														v1143 = add64(v133, splat64(360u64 as u64));
														sta_u32(v1143, v1140, orr_r(splat(2147483648u32 as u32), v665));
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
								}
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
	} else {
		ia81c051df1bf1d96(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v28, a0, a1, a2, v88, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ace49fdfad6ad6a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v58: R<1>;
	'b3: {
		v0 = k;
		v8 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			i57d368e9ee64534f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
			v19 = fla(cx.fp as u64 + 7168, 24);
			cpyb((cx.fp as u64 + 2560), (cx.fp as u64 + 7168), &v0, 24);
			break 'b3;
		} else {
			if851e96b9efccea7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, v12, a1);
			v23 = fla(cx.fp as u64 + 7168, 24);
			cpyb((cx.fp as u64 + 2560), (cx.fp as u64 + 7168), &v0, 24);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v27 = fla(cx.fp as u64 + 817, 56);
		v28 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v28, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 816, 56);
		v33 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v34 = v33;
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v38 = cge_r(v9, splat(51u32 as u32));
				v39 = v38;
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v53 = i7d2186338e1bce36(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, a0, a1);
					v54 = bsl_r(v40, v53, v38);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v38;
					break 'b9;
				}
			}
			v58 = bsl_r(v35, v57, v33);
			v44 = v58;
			break 'b8;
		} else {
			v44 = v33;
			break 'b8;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v44, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 818, 56);
	v48 = i8cbdd31f6880d529(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v48, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v50 = fla(cx.fp as u64 + 3584, 56);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 768), &v0, 56);
	return ;
}

/// `ix_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4af6531d100bbf3b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v95: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v107: bool;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v149: R<1>;
	'b5: {
		v0 = k;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(20u64 as u64));
			v25 = lda_u32(v24, v0);
			v26 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v27 = lda_u32(v24, v0);
			v28 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v30 = cne_r(v26, v28);
			v31 = and_r(v0, v30);
			v32 = clt_r(v26, v28);
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = add64(a0, splat64(32u64 as u64));
					v41 = lda_u32(v40, v33);
					v43 = cge_r(v26, v41);
					v44 = and_r(v33, v43);
					v45 = any(&v44);
					if v45 {
						v49 = lda_u64(add64(a0, splat64(256u64 as u64)), v44);
						v50 = lda_u32(v40, v44);
						v52 = i88cb842b4a7a3b0a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v49, sub_r(v26, v50));
						v53 = add64(a0, splat64(40u64 as u64));
						v54 = lda_u32(v24, v44);
						v56 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a1); let w1 = words1(v54); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v57 = lda_u32(v24, v44);
						v59 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v44, v53, bsl_r(v44, { let w0 = words1(a2); let w1 = words1(v57); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v52);
						v61 = ne64(v56, v59);
						v62 = bic_r(v44, v61);
						v64 = and_r(lt64s(v56, v59), splat(1));
						v69 = bsl_r(v44, cne_r(bsl_r(v62, and_r(clt_r(a1, a2), splat(1)), v64), R([vdupq_n_u32(0); 1])), v32);
						v70 = orr_r(v31, v44);
						(v73, v74) = (v70, v69);
						break 'b8;
					} else {
						(v73, v74) = (v31, v32);
						break 'b8;
					}
				}
				v75 = bic_r(v33, v73);
				v76 = any(&v75);
				if v76 {
					'b14: {
						v79 = lda_u32(add64(a0, splat64(28u64 as u64)), v75);
						v81 = cge_r(v26, v79);
						v82 = and_r(v75, v81);
						v83 = any(&v82);
						if v83 {
							v87 = lda_u32(add64(a0, splat64(36u64 as u64)), v82);
							v89 = add_r(v87, mul_r(v26, splat(120u32 as u32)));
							v90 = add64(a0, splat64(8u64 as u64));
							v91 = lda_u64(v90, v82);
							v95 = lda_u32(add64(v91, cat_w(add_r(v89, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v82);
							(v103, v104, v105, v106) = (v82, splat(0u32 as u32), v74, v73);
							'l13: loop {
								'b21: {
									v107 = any(&v103);
									if v107 {
										v117 = clt_r(v104, v95);
										v118 = and_r(v103, v117);
										v119 = any(&v118);
										if v119 {
											v122 = lda_u64(v90, v118);
											v125 = add64(add64(v122, cat_w(v89, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
											v129 = lda_u16(add64(v125, cat_w(mul_r(splat(2u32 as u32), v104), R([vdupq_n_u32(0); 1]))), v118);
											v130 = v129;
											v131 = add64(a0, splat64(40u64 as u64));
											v132 = lda_u32(v24, v118);
											v134 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a1); let w1 = words1(v132); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v135 = lda_u32(v24, v118);
											v137 = i8c1f9041eaaa06fc(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v118, v131, bsl_r(v118, { let w0 = words1(a2); let w1 = words1(v135); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v130);
											v139 = ne64(v134, v137);
											v140 = and_r(v118, v139);
											v142 = bsl_r(v140, lt64s(v134, v137), v105);
											v143 = orr_r(v106, v140);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v149 = bsl_r(v144, add_r(v104, splat(1u32 as u32)), v104);
												(v103, v104, v105, v106) = (v144, v149, v142, v143);
												continue 'l13;
											} else {
												(v109, v110) = (v143, v142);
												break 'b21;
											}
										} else {
											(v109, v110) = (v106, v105);
											break 'b21;
										}
									} else {
										(v109, v110) = (v106, v105);
										break 'b21;
									}
								}
								v111 = bic_r(v82, v109);
								v113 = bsl_r(v111, clt_r(a1, a2), v110);
								v114 = orr_r(v109, v111);
								(v98, v99) = (v114, v113);
								break 'b14;
							}
						} else {
							(v98, v99) = (v73, v74);
							break 'b14;
						}
					}
					v100 = bic_r(v75, v98);
					v101 = any(&v100);
					if v101 {
						v152 = lda_u64(a0, v100);
						v153 = add64(a0, splat64(16u64 as u64));
						v154 = lda_u32(v153, v100);
						v159 = lda_u64(add64(v152, cat_w(add_r(v154, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v100);
						v160 = lo::<1, 2>(v159);
						v161 = add64(a0, splat64(24u64 as u64));
						v162 = lda_u32(v161, v100);
						v163 = and_r(v160, v162);
						v164 = lda_u64(a0, v100);
						v165 = lda_u32(v153, v100);
						v170 = lda_u64(add64(v164, cat_w(add_r(v165, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v100);
						v171 = lo::<1, 2>(v170);
						v172 = lda_u32(v161, v100);
						v173 = and_r(v171, v172);
						v175 = cne_r(v163, v173);
						v176 = and_r(v100, v175);
						v178 = bsl_r(v176, clt_r(v163, v173), v99);
						v179 = orr_r(v98, v176);
						v180 = bic_r(v100, v179);
						v182 = bsl_r(v180, clt_r(a1, a2), v178);
						v38 = v182;
						break 'b5;
					} else {
						v38 = v99;
						break 'b5;
					}
				} else {
					v38 = v74;
					break 'b5;
				}
			} else {
				v38 = v32;
				break 'b5;
			}
		} else {
			v36 = i169524a75f421a4d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4afb330f40440f33(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v10 = (l64(a0)[first(&v0)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v17 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
			v18 = lda_u32(v17, v0);
			v19 = ceq_r(v18, splat(6u32 as u32));
			v22 = orr_r(v19, ceq_r(v18, splat(8u32 as u32)));
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				v30 = lda_u32(v17, v23);
				v32 = ceq_r(v30, splat(4u32 as u32));
				v33 = bic_r(v23, v32);
				v35 = ceq_r(v30, splat(7u32 as u32));
				v36 = bic_r(v33, v35);
				v38 = ceq_r(v30, splat(8u32 as u32));
				v39 = bic_r(v36, v38);
				v43 = bsl_r(v23, bsl_r(v33, bsl_r(v36, bsl_r(v39, v30, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
				v28 = v43;
				break 'b5;
			} else {
				v28 = splat(5u32 as u32);
				break 'b5;
			}
		} else {
			v26 = i5b43cad45b912764(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b09cf2ca1ef6b94(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v109: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v181: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v190: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v133: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v333: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v176: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v228: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v357: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v274: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v261: R<1>;
	let mut v282: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v300: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v28 = (l64(a0)[first(&v6)] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6)] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<1, 2>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v56 = add64(a0, splat64(336u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 1]))), v6);
			sta_u32(v56, v6, (lo::<1, 2>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 1]))), v70);
				v84 = lo::<1, 2>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v113);
									v122 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v156);
										v165 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(300u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words1(v186)[first(&v206)] as u32);
								v211 = ie0639914a765b180(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 1]))), v104);
					v200 = lo::<1, 2>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<1, 2>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 1]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = i3f74f9dab7c6c36e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 1]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = i3f74f9dab7c6c36e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(324u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = i3f74f9dab7c6c36e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = i3f74f9dab7c6c36e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(324u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		iecff8fc6a4e62d49(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `ch_rules`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b0d18586a6da961(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = (l64(a1)[first(&v0)] as u64);
		v12 = eq64(a1, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = orr_r(v9, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v0);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v0, v19);
			v24 = ceq_r(bsl_r(v20, (lo::<1, 2>(v17)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
			v25 = bic_r(v0, v24);
			v26 = any(&v25);
			if v26 {
				v32 = lda_u64(a1, v25);
				v34 = eq64(v32, splat64(18446744073709551615u64 as u64));
				v35 = bic_r(v25, v34);
				v38 = i5e2ab2b362a5857c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v25, a0, bsl_r(v35, (lo::<1, 2>(v32)), splat(4294967295u32 as u32)));
				v39 = bsl_r(v25, v38, splat(0u32 as u32));
				v30 = v39;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i364be799cc2ea38c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, v10);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

