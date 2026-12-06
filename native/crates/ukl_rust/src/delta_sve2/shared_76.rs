//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `chains_names_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if741e7fa76d493b6(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v28: R<2>;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: u64;
	let mut v146: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u64;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v177: u32;
	let mut v185: u32;
	let mut v198: R<2>;
	let mut v230: u32;
	let mut v194: u64;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u64;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: u32;
	let mut v247: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v209: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v222: u32;
	let mut v294: u32;
	let mut v214: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v295: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v302: u32;
	let mut v304: u32;
	let mut v306: u32;
	let mut v312: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v323: u32;
	let mut v328: u32;
	let mut v336: u32;
	v28 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (fp as u64).wrapping_add(7936);
	v79 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(24576), v28);
	v81 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = ia215259217eebe44(cx, fp.wrapping_add(24576), v28, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = i6506bd37c82c5674(cx, fp.wrapping_add(24576), v28, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v102 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v28, v122);
			v124 = bic_r(v28, v123);
			v125 = any(&v124);
			if v125 {
				'b13: {
					v128 = (((v92.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v124, v78, v128);
					v131 = (((v92.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v132 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v124, v78, v131);
					v133 = (fp as u64).wrapping_add(20480);
					v135 = (((v92.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v136 = if4d177b29973b08b(cx, fp.wrapping_add(24576), v124, v78, v135);
					v137 = (fp as u64).wrapping_add(24832);
					core::ptr::write_bytes((v137 as u64) as *mut u8, 0, 16);
					(((v137 as u64)) as *mut u64).write_unaligned(v136);
					v140 = (fp as u64).wrapping_add(24840);
					v142 = (((v136.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v140 as u64)) as *mut u32).write_unaligned(v142);
					v144 = (fp as u64).wrapping_add(25600);
					core::ptr::copy((v137 as u64) as *const u8, (v144 as u64) as *mut u8, 16);
					v146 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v144 as u64) as *const u8, (v146 as u64) as *mut u8, 16);
					core::ptr::copy((v146 as u64) as *const u8, (v133 as u64) as *mut u8, 16);
					if v125 {
						v151 = 0u32;
						'l12: loop {
							v152 = (fp as u64).wrapping_add(21760);
							v154 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v156 = v154.wrapping_sub(33u32).wrapping_add(v151);
							v157 = (fp as u64).wrapping_add(22528);
							i80b2d8b1a3349126(cx, fp.wrapping_add(24576), v124, v132, v156);
							v159 = (fp as u64).wrapping_add(27136);
							core::ptr::copy((v159 as u64) as *const u8, (v157 as u64) as *mut u8, 24);
							core::ptr::copy((v157 as u64) as *const u8, (v152 as u64) as *mut u8, 24);
							v162 = i94bdf671354b281c(cx, fp.wrapping_add(24576), v124, v152);
							v163 = i5e61fc44749ccd03(cx, fp.wrapping_add(24576), v124, v133, v152, v162);
							v167 = v129.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v151)) as u64)));
							v169 = ceq_r(v163, splat(4294967295u32 as u32));
							v170 = bic_r(v124, v169);
							(((v167 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v170, v163, splat(0u32 as u32)))[last(&v124)] as u32));
							if v125 {
								v177 = v151.wrapping_add(1u32);
								if v125 {
									if ((v177 < 33u32)) {
										v151 = v177;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v125 {
						v185 = 0u32;
						'l20: loop {
							'b30: {
								if ((v185 != 0u32)) {
									if ((v185 != 111u32)) {
										'b39: {
											v194 = (fp as u64).wrapping_add(22016);
											if ((v185 < 111u32)) {
												v209 = v185.wrapping_sub(1u32);
												v213 = v209;
												break 'b39;
											} else {
												v211 = v185.wrapping_sub(2u32);
												v213 = v211;
												break 'b39;
											}
										}
										v214 = (fp as u64).wrapping_add(22784);
										i80b2d8b1a3349126(cx, fp.wrapping_add(24576), v124, v132, v213);
										v216 = (fp as u64).wrapping_add(27136);
										core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 24);
										core::ptr::copy((v214 as u64) as *const u8, (v194 as u64) as *mut u8, 24);
										v219 = i94bdf671354b281c(cx, fp.wrapping_add(24576), v124, v194);
										v220 = i5e61fc44749ccd03(cx, fp.wrapping_add(24576), v124, v133, v194, v219);
										v198 = v220;
										break 'b30;
									} else {
										v198 = splat(4294967295u32 as u32);
										break 'b30;
									}
								} else {
									v198 = splat(4294967295u32 as u32);
									break 'b30;
								}
							}
							v202 = v129.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(v185)) as u64)));
							v204 = ceq_r(v198, splat(4294967295u32 as u32));
							v205 = bic_r(v124, v204);
							(((v202 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v205, v198, splat(0u32 as u32)))[last(&v124)] as u32));
							if v125 {
								v222 = v185.wrapping_add(1u32);
								if v125 {
									if ((v222 < 156u32)) {
										v185 = v222;
										continue 'l20;
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						}
					} else {
						break 'b21;
					}
				}
				'b32: {
					if v125 {
						v230 = 0u32;
						'l31: loop {
							'b43: {
								v231 = (fp as u64).wrapping_add(21760);
								v232 = v132.wrapping_add(332u64);
								v233 = (((v232 as u64)) as *const u32).read_unaligned();
								v236 = v233.wrapping_sub(33u32).wrapping_sub(83u32).wrapping_add(v230);
								v237 = (fp as u64).wrapping_add(22528);
								i80b2d8b1a3349126(cx, fp.wrapping_add(24576), v124, v132, v236);
								v239 = (fp as u64).wrapping_add(27136);
								core::ptr::copy((v239 as u64) as *const u8, (v237 as u64) as *mut u8, 24);
								core::ptr::copy((v237 as u64) as *const u8, (v231 as u64) as *mut u8, 24);
								v242 = i94bdf671354b281c(cx, fp.wrapping_add(24576), v124, v231);
								v243 = i5e61fc44749ccd03(cx, fp.wrapping_add(24576), v124, v133, v231, v242);
								v245 = 1232u32.wrapping_add(16u32.wrapping_mul(v230));
								v247 = v129.wrapping_add(((v245 as u64)));
								v249 = ceq_r(v243, splat(4294967295u32 as u32));
								v250 = bic_r(v124, v249);
								(((v247 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v250, v243, splat(0u32 as u32)))[last(&v124)] as u32));
								if v125 {
									v294 = 0u32;
									'l42: loop {
										v295 = v245.wrapping_add(4u32);
										v299 = v129.wrapping_add(((v295.wrapping_add(4u32.wrapping_mul(v294)) as u64)));
										v301 = (((v132.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v302 = (((v232 as u64)) as *const u32).read_unaligned();
										v304 = 336u32.wrapping_add(4u32.wrapping_mul(v301));
										v306 = v304.wrapping_add(4u32.wrapping_mul(v302));
										v312 = (((v132.wrapping_add(((v304.wrapping_add(4u32.wrapping_mul(v302.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v314 = v306.wrapping_add(v312).wrapping_add(3u32);
										v316 = (v314 & ((!3u32)));
										v323 = (((v132.wrapping_add(((v316.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v230).wrapping_add(v294))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v299 as u64)) as *mut u32).write_unaligned(v323);
										if v125 {
											v328 = v294.wrapping_add(1u32);
											if v125 {
												if ((v328 < 3u32)) {
													v294 = v328;
													continue 'l42;
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								} else {
									break 'b43;
								}
							}
							if v125 {
								v336 = v230.wrapping_add(1u32);
								if v125 {
									if ((v336 < 83u32)) {
										v230 = v336;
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
				(((v129.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(576u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v129.wrapping_add(588u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_seeds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if75d0692c8d57fef(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<2>;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	'b10: {
		'b5: {
			v10 = k;
			v22 = (((a2.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(568u64) as u64)) as *const u32).read_unaligned();
								v63 = i230de73d656ef0a5(cx, fp.wrapping_add(2048), v10, a0, a2);
								v64 = v62.wrapping_sub(v63);
								v37 = v64;
								break 'b10;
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
				if v51 {
					v69 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
					v70 = i230de73d656ef0a5(cx, fp.wrapping_add(2048), v10, a0, a2);
					v71 = v69.wrapping_sub(v70);
					v37 = v71;
					break 'b10;
				} else {
					'b26: {
						if ((a4 == 4u32)) {
							v76 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v76 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					}
					if ((v22 != 0u32)) {
						v85 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v87 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v88 = v85.wrapping_mul(v87);
						v37 = v88;
						break 'b10;
					} else {
						v91 = (((a0.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
						v93 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v94 = v91.wrapping_mul(v93);
						v37 = v94;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if765c9ecae63e92c(cx: Cx) {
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
	idaef30afedfc12dd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7e78e64b1f3417f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v29: R<2>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v126: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v145: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v168: u32;
	let mut v172: u32;
	let mut v196: R<2>;
	let mut v217: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v193: bool;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v205: bool;
	let mut v206: R<2>;
	let mut v209: u32;
	let mut v236: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v262: u32;
	let mut v249: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: bool;
	let mut v254: u32;
	let mut v281: u32;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v349: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v351: u32;
	let mut v354: u64;
	let mut v355: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v291: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v371: u32;
	let mut v389: R<2>;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v399: u32;
	let mut v402: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v381: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v439: bool;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v308: u32;
	let mut v309: bool;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v441: bool;
	let mut v573: R<2>;
	let mut v574: u32;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v314: u32;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v553: u32;
	let mut v590: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v601: u32;
	let mut v975: u64;
	let mut v976: R<2>;
	let mut v1003: u64;
	let mut v1009: R<2>;
	let mut v1010: R<2>;
	let mut v1011: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v637: R<2>;
	let mut v638: R<4>;
	let mut v639: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v655: bool;
	let mut v324: bool;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v458: u32;
	let mut v459: u32;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v657: bool;
	let mut v1022: u64;
	let mut v1024: u32;
	let mut v1028: R<2>;
	let mut v1029: R<2>;
	let mut v1030: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v967: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v481: bool;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v672: u32;
	let mut v677: u32;
	let mut v681: u32;
	let mut v682: u32;
	let mut v683: u32;
	let mut v341: u32;
	let mut v545: u32;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v708: bool;
	let mut v524: u32;
	let mut v528: u32;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v505: R<2>;
	let mut v700: R<2>;
	let mut v701: bool;
	let mut v712: u64;
	let mut v713: u32;
	let mut v716: R<2>;
	let mut v717: u32;
	let mut v718: R<2>;
	let mut v542: R<2>;
	let mut v539: bool;
	let mut v540: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v510: R<2>;
	let mut v959: u32;
	let mut v719: bool;
	let mut v543: R<2>;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v747: bool;
	let mut v721: R<2>;
	let mut v751: R<2>;
	let mut v754: R<2>;
	let mut v722: R<2>;
	let mut v727: R<2>;
	let mut v728: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v733: R<2>;
	let mut v736: u64;
	let mut v737: u32;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v745: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: bool;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v796: R<2>;
	let mut v797: R<2>;
	let mut v798: bool;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v808: bool;
	let mut v767: u32;
	let mut v774: R<2>;
	let mut v893: R<2>;
	let mut v813: u32;
	let mut v814: u32;
	let mut v815: bool;
	let mut v818: R<2>;
	let mut v771: R<2>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v881: R<2>;
	let mut v882: u32;
	let mut v894: bool;
	let mut v828: R<2>;
	let mut v825: bool;
	let mut v826: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: bool;
	let mut v778: u32;
	let mut v883: R<2>;
	let mut v886: R<2>;
	let mut v891: R<2>;
	let mut v909: R<2>;
	let mut v912: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v834: R<2>;
	let mut v840: R<2>;
	let mut v901: u32;
	let mut v913: R<2>;
	let mut v914: R<2>;
	let mut v915: bool;
	let mut v841: bool;
	let mut v917: bool;
	let mut v920: R<2>;
	let mut v925: u32;
	let mut v929: u32;
	let mut v931: u32;
	let mut v935: u32;
	let mut v936: bool;
	let mut v939: R<2>;
	let mut v921: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v946: R<2>;
	let mut v944: R<2>;
	let mut v940: R<2>;
	let mut v951: R<2>;
	let mut v953: R<4>;
	let mut v954: R<2>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v949: R<2>;
	let mut v866: R<2>;
	let mut v868: R<2>;
	let mut v874: R<2>;
	let mut v876: R<2>;
	v29 = k;
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(46080), v29);
	v94 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v94 as u64) as *const u8, (v92 as u64) as *mut u8, 176);
	core::ptr::copy((v92 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v97 = ia215259217eebe44(cx, fp.wrapping_add(46080), v29, a27);
	if ((v97 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v101 = i6506bd37c82c5674(cx, fp.wrapping_add(46080), v29, v97);
			v105 = a1.wrapping_add((((v97.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v108 = a2.wrapping_add(((v97.wrapping_mul(v89) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = a4.wrapping_add(v114);
			v116 = a5.wrapping_add(v114);
			v117 = v116.wrapping_add(360u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = (v118 != 0u32);
			if v119 {
				v126 = v119;
				break 'b5;
			} else {
				v123 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v124 = (v123 != 0u32);
				v126 = v124;
				break 'b5;
			}
		}
		if v126 {
			return ;
		} else {
			v131 = add_r(splat(a27.wrapping_sub(v101).wrapping_mul(8u32) as u32), a28);
			v136 = (((v115.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v138 = cge_r(v131, splat(v136 as u32));
			v139 = and_r(v29, v138);
			v140 = bic_r(v29, v139);
			v141 = any(&v140);
			if v141 {
				'b14: {
					v143 = (fp as u64).wrapping_add(26880);
					i42a04ba904ef2a7c(cx, fp.wrapping_add(46080), v140, v91, v108);
					v145 = (fp as u64).wrapping_add(60928);
					core::ptr::copy((v145 as u64) as *const u8, (v143 as u64) as *mut u8, 216);
					v148 = (((v143.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v150 = (((v105.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v151 = if4d177b29973b08b(cx, fp.wrapping_add(46080), v140, v91, v150);
					v152 = iec780672dc8ebec8(cx, fp.wrapping_add(46080), v140, v91, v108);
					v154 = (((v151.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v155 = v151.wrapping_add(536u64);
					v156 = (((v155 as u64)) as *const u32).read_unaligned();
					if v141 {
						if ((0u32 < v152)) {
							v159 = 0u32;
							'l15: loop {
								'b25: {
									v161 = 2560u32.wrapping_add(24u32.wrapping_mul(v159));
									v164 = (((v151.wrapping_add(((v161 as u64))) as u64)) as *const u32).read_unaligned();
									v168 = (((v151.wrapping_add(((v161.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v172 = (((v151.wrapping_add(((v161.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v172 == 0u32)) {
										if ((v168 > 0u32)) {
											v188 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v164)) as u64))) as u64)) as *const u32).read_unaligned();
											v192 = (((v151.wrapping_add(((v188.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v193 = (v192 != 0u32);
											if v193 {
												v205 = ia0b503ca5bd77804(cx, fp.wrapping_add(46080), v140, v151, v188);
												v206 = bsl_r(v140, splat(if v205 { u32::MAX } else { 0 }), splat(if v193 { u32::MAX } else { 0 }));
												v196 = v206;
												break 'b25;
											} else {
												v196 = splat(if v193 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v196 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v196 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v199 = v151.wrapping_add(((v161.wrapping_add(8u32) as u64)));
								v200 = v196;
								v201 = bic_r(v140, v200);
								(((v199 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32)))[last(&v140)] as u32));
								if v141 {
									v209 = v159.wrapping_add(1u32);
									if v141 {
										if ((v209 < v152)) {
											v159 = v209;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v141 {
						if ((0u32 < v152)) {
							v217 = 0u32;
							'l26: loop {
								'b42: {
									v219 = 2560u32.wrapping_add(24u32.wrapping_mul(v217));
									v222 = v151.wrapping_add(((v219.wrapping_add(8u32) as u64)));
									v223 = (((v222 as u64)) as *const u32).read_unaligned();
									if ((((v223 & 1u32)) != 0u32)) {
										v236 = (((v151.wrapping_add(((v219 as u64))) as u64)) as *const u32).read_unaligned();
										v241 = (((v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v236)) as u64))) as u64)) as *const u32).read_unaligned();
										v245 = (((v151.wrapping_add(((v241.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v246 = i0c1d066585f8bdbd(cx, fp.wrapping_add(48128), v140, v151, v152, v154, v245, v245);
										if v246 {
											v249 = (((v222 as u64)) as *const u32).read_unaligned();
											(((v222 as u64)) as *mut u32).write_unaligned(((v249 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v141 {
									v254 = v217.wrapping_add(1u32);
									if v141 {
										if ((v254 < v152)) {
											v217 = v254;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v141 {
						if ((0u32 < v152)) {
							v262 = 0u32;
							'l43: loop {
								'b57: {
									v264 = 2560u32.wrapping_add(24u32.wrapping_mul(v262));
									v267 = v151.wrapping_add(((v264.wrapping_add(12u32) as u64)));
									v268 = (((v267 as u64)) as *const u32).read_unaligned();
									v269 = (v268 == 0u32);
									if v269 {
										v281 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v283 = bsl_r(v140, splat(if ((v281 > 0u32)) { u32::MAX } else { 0 }), splat(if v269 { u32::MAX } else { 0 }));
										v286 = v283;
										break 'b57;
									} else {
										v286 = splat(if v269 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v287 = v286;
									v288 = and_r(v140, v287);
									v289 = any(&v288);
									if v289 {
										v291 = i82ee502eaa09d725(cx, fp.wrapping_add(46080), v288, v151, v152, v154, v262);
										v292 = bsl_r(v288, splat(if v291 { u32::MAX } else { 0 }), v286);
										v295 = v292;
										break 'b70;
									} else {
										v295 = v286;
										break 'b70;
									}
								}
								'b85: {
									v296 = v295;
									v297 = and_r(v140, v296);
									v298 = any(&v297);
									if v298 {
										v302 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v303 = (((v302 as u64)) as *const u32).read_unaligned();
										(((v302 as u64)) as *mut u32).write_unaligned(((v303 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v308 = (((v267 as u64)) as *const u32).read_unaligned();
									v309 = (v308 == 0u32);
									if v309 {
										v314 = (((v151.wrapping_add(((v264.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v316 = bsl_r(v140, splat(if ((v314 > 0u32)) { u32::MAX } else { 0 }), splat(if v309 { u32::MAX } else { 0 }));
										v319 = v316;
										break 'b105;
									} else {
										v319 = splat(if v309 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v320 = v319;
									v321 = and_r(v140, v320);
									v322 = any(&v321);
									if v322 {
										v324 = iebe095204e9d4913(cx, fp.wrapping_add(46080), v321, v151, v152, v154, v262);
										v325 = bsl_r(v321, splat(if v324 { u32::MAX } else { 0 }), v319);
										v328 = v325;
										break 'b123;
									} else {
										v328 = v319;
										break 'b123;
									}
								}
								'b141: {
									v329 = v328;
									v330 = and_r(v140, v329);
									v331 = any(&v330);
									if v331 {
										v335 = v151.wrapping_add(((v264.wrapping_add(8u32) as u64)));
										v336 = (((v335 as u64)) as *const u32).read_unaligned();
										(((v335 as u64)) as *mut u32).write_unaligned(((v336 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v141 {
									v341 = v262.wrapping_add(1u32);
									if v141 {
										if ((v341 < v152)) {
											v262 = v341;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v141 {
						if ((0u32 < v152)) {
							v349 = 0u32;
							'l58: loop {
								'b71: {
									v351 = 2560u32.wrapping_add(24u32.wrapping_mul(v349));
									v354 = v151.wrapping_add(((v351.wrapping_add(8u32) as u64)));
									v355 = (((v354 as u64)) as *const u32).read_unaligned();
									if ((((v355 & 8u32)) != 0u32)) {
										(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v371 = (((v354 as u64)) as *const u32).read_unaligned();
										if ((((v371 & 16u32)) != 0u32)) {
											(((v151.wrapping_add(((v351.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(13u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v141 {
									v381 = v349.wrapping_add(1u32);
									if v141 {
										if ((v381 < v152)) {
											v349 = v381;
											continue 'l58;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v141 {
						if ((0u32 < v152)) {
							(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v140, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v399 = 2560u32.wrapping_add(24u32.wrapping_mul(v390));
									v402 = (((base_on(&v389, (v151.wrapping_add(((v399 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v406 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v389, (v151.wrapping_add(((v399.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v410 != 0u32)) {
										(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
										break 'b88;
									} else {
										v439 = any(&v389);
										if v439 {
											v441 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(46080), v389, v151, v152, v154, v390);
											if v439 {
												if ((0u32 < v406)) {
													(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v389, 0u32, v391, v392, v393, v394, v395, v396, v397);
													'l118: loop {
														'b142: {
															'b136: {
																v458 = (((base_on(&v444, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v402.wrapping_add(v445))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v459 = i9db91dd0de896f66(cx, fp.wrapping_add(46080), v444, v151, v458);
																if v441 {
																	if ((v459 == 3u32)) {
																		(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v481 = any(&v444);
															if v481 {
																'b160: {
																	if ((v459 == 0u32)) {
																		v487 = bsl_r(v444, add_r(v446, splat(1u32 as u32)), v446);
																		(v491, v492, v493, v494, v495, v496) = (v487, v447, v448, v449, v450, v451);
																		break 'b160;
																	} else {
																		if ((v459 == 1u32)) {
																			v500 = bsl_r(v444, add_r(v447, splat(1u32 as u32)), v447);
																			(v491, v492, v493, v494, v495, v496) = (v446, v500, v448, v449, v450, v451);
																			break 'b160;
																		} else {
																			if ((v459 == 2u32)) {
																				v505 = bsl_r(v444, add_r(v448, splat(1u32 as u32)), v448);
																				(v491, v492, v493, v494, v495, v496) = (v446, v447, v505, v449, v450, v451);
																				break 'b160;
																			} else {
																				if ((v459 == 3u32)) {
																					v510 = bsl_r(v444, add_r(v449, splat(1u32 as u32)), v449);
																					(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v510, v450, v451);
																					break 'b160;
																				} else {
																					if ((v459 == 4u32)) {
																						v515 = bsl_r(v444, add_r(v450, splat(1u32 as u32)), v450);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v515, v451);
																						break 'b160;
																					} else {
																						v518 = bsl_r(v444, add_r(v451, splat(1u32 as u32)), v451);
																						(v491, v492, v493, v494, v495, v496) = (v446, v447, v448, v449, v450, v518);
																						break 'b160;
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v497 = (v459 == 2u32);
																	if v497 {
																		'b185: {
																			v524 = (((v151.wrapping_add(((v458.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v528 = (((v151.wrapping_add(((v458.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v529 = (v524 == v528);
																			if v529 {
																				v542 = splat(if v529 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v539 = i0c1d066585f8bdbd(cx, fp.wrapping_add(48128), v444, v151, v152, v154, v524, v528);
																				v540 = bsl_r(v444, splat(if v539 { u32::MAX } else { 0 }), splat(if v529 { u32::MAX } else { 0 }));
																				v542 = v540;
																				break 'b185;
																			}
																		}
																		v543 = bsl_r(v444, v542, splat(if v497 { u32::MAX } else { 0 }));
																		v532 = v543;
																		break 'b179;
																	} else {
																		v532 = splat(if v497 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v533 = v532;
																v534 = and_r(v444, v533);
																v536 = bsl_r(v534, add_r(v452, splat(1u32 as u32)), v452);
																(v466, v467, v468, v469, v470, v471, v472) = (v491, v492, v493, v494, v495, v496, v536);
																break 'b142;
															} else {
																(v466, v467, v468, v469, v470, v471, v472) = (v446, v447, v448, v449, v450, v451, v452);
																break 'b142;
															}
														}
														v473 = bic_r(v444, v139);
														v474 = any(&v473);
														if v474 {
															v545 = v445.wrapping_add(1u32);
															if v474 {
																if ((v545 < v406)) {
																	(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v473, v545, v466, v467, v468, v469, v470, v471, v472);
																	continue 'l118;
																} else {
																	(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																	break 'b88;
																}
															} else {
																(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
																break 'b88;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434) = (v466, v467, v468, v469, v470, v471, v472);
															break 'b88;
														}
													}
												} else {
													(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
													break 'b88;
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
												break 'b88;
											}
										} else {
											(v428, v429, v430, v431, v432, v433, v434) = (v391, v392, v393, v394, v395, v396, v397);
											break 'b88;
										}
									}
								}
								v435 = bic_r(v389, v139);
								v436 = any(&v435);
								if v436 {
									v553 = v390.wrapping_add(1u32);
									if v436 {
										if ((v553 < v152)) {
											(v389, v390, v391, v392, v393, v394, v395, v396, v397) = (v435, v553, v428, v429, v430, v431, v432, v433, v434);
											continue 'l74;
										} else {
											(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
											break 'b69;
										}
									} else {
										(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
										break 'b69;
									}
								} else {
									(v413, v414, v415, v416, v417, v418, v419) = (v428, v429, v430, v431, v432, v434, v433);
									break 'b69;
								}
							}
						} else {
							(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v413, v414, v415, v416, v417, v418, v419) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v420 = bic_r(v140, v139);
				v421 = any(&v420);
				if v421 {
					'b93: {
						v562 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v413));
						v564 = add_r(v562, mul_r(splat(4u32 as u32), v414));
						v566 = add_r(v564, mul_r(splat(4u32 as u32), v415));
						v568 = add_r(v566, mul_r(splat(4u32 as u32), v416));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v417));
						if v421 {
							if ((0u32 < v152)) {
								(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v420, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v418, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v590 = 2560u32.wrapping_add(24u32.wrapping_mul(v574));
										v593 = (((base_on(&v573, (v151.wrapping_add(((v590 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v597 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v601 = (((base_on(&v573, (v151.wrapping_add(((v590.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v601 != 0u32)) {
											v637 = bsl_r(v573, add_r(v575, splat(1u32 as u32)), v575);
											v638 = ibf69c089c19b898a(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 0u32);
											v639 = lo::<2, 4>(v638);
											v640 = ibf69c089c19b898a(cx, fp.wrapping_add(46080), v573, v91, v148, v574, 1u32);
											v641 = lo::<2, 4>(v640);
											v642 = ceq_r(v576, splat(0u32 as u32));
											v644 = orr_r(v642, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v639.0[r]), vreinterpretq_s32_u32(v577.0[r])))));
											v645 = ceq_r(v639, v577);
											v649 = orr_r(v644, and_r(v645, clt_r(v641, v578)));
											v650 = and_r(v573, v649);
											v651 = bsl_r(v650, v639, v577);
											v652 = bsl_r(v650, v641, v578);
											v653 = bsl_r(v650, splat(v601 as u32), v576);
											(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v637, v653, v651, v652, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
											break 'b119;
										} else {
											v655 = any(&v573);
											if v655 {
												v657 = i34c8e9d26b0ac1c4(cx, fp.wrapping_add(46080), v573, v151, v152, v154, v574);
												if v655 {
													if ((0u32 < v597)) {
														(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v573, 0u32, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														'l147: loop {
															'b174: {
																'b165: {
																	v672 = v593.wrapping_add(v661);
																	v677 = (((base_on(&v660, (v151.wrapping_add(((v154.wrapping_add(4u32.wrapping_mul(v672)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v681 = (((base_on(&v660, (v151.wrapping_add(((v677.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v682 = v677.wrapping_add(48u32);
																	v683 = i9db91dd0de896f66(cx, fp.wrapping_add(46080), v660, v151, v677);
																	if v657 {
																		if ((v683 == 3u32)) {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v708 = any(&v660);
																if v708 {
																	v712 = v151.wrapping_add(((v677.wrapping_add(8u32) as u64)));
																	v713 = (((v712 as u64)) as *const u32).read_unaligned();
																	(v716, v717, v718) = (v660, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b196: {
																			v719 = any(&v716);
																			if v719 {
																				'b197: {
																					v747 = (v717 < 8u32);
																					if v747 {
																						v751 = bsl_r(v716, ceq_r(v718, splat(4294967295u32 as u32)), splat(if v747 { u32::MAX } else { 0 }));
																						v754 = v751;
																						break 'b197;
																					} else {
																						v754 = splat(if v747 { u32::MAX } else { 0 });
																						break 'b197;
																					}
																				}
																				v755 = v754;
																				v756 = and_r(v716, v755);
																				v757 = any(&v756);
																				if v757 {
																					'b213: {
																						if ((v713 != 0u32)) {
																							v767 = (((v151.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v717))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v767 == v713)) {
																								v771 = bsl_r(v756, splat(v717 as u32), v718);
																								v774 = v771;
																								break 'b213;
																							} else {
																								v774 = v718;
																								break 'b213;
																							}
																						} else {
																							v774 = v718;
																							break 'b213;
																						}
																					}
																					v775 = bic_r(v756, v139);
																					v776 = any(&v775);
																					if v776 {
																						v778 = v717.wrapping_add(1u32);
																						(v716, v717, v718) = (v775, v778, v774);
																						continue 'l184;
																					} else {
																						v721 = v774;
																						break 'b196;
																					}
																				} else {
																					v721 = v718;
																					break 'b196;
																				}
																			} else {
																				v721 = v718;
																				break 'b196;
																			}
																		}
																		'b202: {
																			v722 = bic_r(v660, v139);
																			if any(&v722) { (((v151.wrapping_add(((v677.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v721)[last(&v722)] as u32)); }
																			v727 = ceq_r(v721, splat(4294967295u32 as u32));
																			v728 = (v683 == 0u32);
																			v730 = and_r(v727, splat(if v728 { u32::MAX } else { 0 }));
																			v731 = and_r(v722, v730);
																			v733 = bsl_r(v731, add_r(v662, splat(1u32 as u32)), v662);
																			v736 = v151.wrapping_add(((v677.wrapping_add(28u32) as u64)));
																			v737 = (((base_on(&v722, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v739 = cgt_r(splat(v737 as u32), v663);
																			v740 = and_r(v722, v739);
																			v741 = (((base_on(&v740, (v736 as u64)) as u64)) as *const u32).read_unaligned();
																			v742 = bsl_r(v740, splat(v741 as u32), v663);
																			v743 = i970536bf45044709(cx, fp.wrapping_add(46080), v722, v151, v677);
																			v745 = bsl_r(v722, add_r(v664, splat(v743 as u32)), v664);
																			if v728 {
																				v782 = bsl_r(v722, add_r(v665, splat(1u32 as u32)), v665);
																				v784 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v665));
																				{ let i = words2(v784); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v791, v792, v793, v794, v795, v796, v797) = (v782, v666, v667, v668, v669, v670, v671);
																				break 'b202;
																			} else {
																				if ((v683 == 1u32)) {
																					v801 = bsl_r(v722, add_r(v666, splat(1u32 as u32)), v666);
																					v803 = add_r(v562, mul_r(splat(4u32 as u32), v666));
																					{ let i = words2(v803); stj_u32(v722, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v791, v792, v793, v794, v795, v796, v797) = (v665, v801, v667, v668, v669, v670, v671);
																					break 'b202;
																				} else {
																					'b219: {
																						v808 = (v683 == 2u32);
																						if v808 {
																							'b225: {
																								v813 = (((base_on(&v722, (v151.wrapping_add(((v682.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v814 = (((base_on(&v722, (v712 as u64)) as u64)) as *const u32).read_unaligned();
																								v815 = (v813 == v814);
																								if v815 {
																									v828 = splat(if v815 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v825 = i0c1d066585f8bdbd(cx, fp.wrapping_add(48128), v722, v151, v152, v154, v813, v814);
																									v826 = bsl_r(v722, splat(if v825 { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																									v828 = v826;
																									break 'b225;
																								}
																							}
																							v829 = bsl_r(v722, v828, splat(if v808 { u32::MAX } else { 0 }));
																							v818 = v829;
																							break 'b219;
																						} else {
																							v818 = splat(if v808 { u32::MAX } else { 0 });
																							break 'b219;
																						}
																					}
																					'b231: {
																						v819 = v818;
																						v820 = and_r(v722, v819);
																						v821 = bic_r(v722, v819);
																						v822 = any(&v820);
																						if v822 {
																							v832 = bsl_r(v820, add_r(v667, splat(1u32 as u32)), v667);
																							v834 = add_r(v564, mul_r(splat(4u32 as u32), v667));
																							{ let i = words2(v834); stj_u32(v820, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v840 = v832;
																							break 'b231;
																						} else {
																							v840 = v667;
																							break 'b231;
																						}
																					}
																					v841 = any(&v821);
																					if v841 {
																						if v808 {
																							v846 = bsl_r(v821, add_r(v668, splat(1u32 as u32)), v668);
																							v848 = add_r(v564, mul_r(splat(4u32 as u32), v668));
																							{ let i = words2(v848); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v846, v669, v670, v671);
																							break 'b202;
																						} else {
																							if ((v683 == 3u32)) {
																								v856 = bsl_r(v821, add_r(v669, splat(1u32 as u32)), v669);
																								v858 = add_r(v566, mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v858); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v856, v670, v671);
																								break 'b202;
																							} else {
																								if ((v683 == 4u32)) {
																									v866 = bsl_r(v821, add_r(v670, splat(1u32 as u32)), v670);
																									v868 = add_r(v568, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v868); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v866, v671);
																									break 'b202;
																								} else {
																									v874 = bsl_r(v821, add_r(v671, splat(1u32 as u32)), v671);
																									v876 = add_r(v570, mul_r(splat(4u32 as u32), v671));
																									{ let i = words2(v876); stj_u32(v821, splat(v672 as u32), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v874);
																									break 'b202;
																								}
																							}
																						}
																					} else {
																						(v791, v792, v793, v794, v795, v796, v797) = (v665, v666, v840, v668, v669, v670, v671);
																						break 'b202;
																					}
																				}
																			}
																		}
																		'b216: {
																			v798 = any(&v722);
																			if v798 {
																				if ((0u32 < v681)) {
																					(v881, v882) = (splat(v682 as u32), 0u32);
																					'l222: loop {
																						v883 = add_r(v881, splat(8u32 as u32));
																						v886 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v722, v883), 1);
																						v891 = bsl_r(v722, add_r(v881, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v886)))), v881);
																						if v798 {
																							v901 = v882.wrapping_add(1u32);
																							if v798 {
																								if ((v901 < v681)) {
																									(v881, v882) = (v891, v901);
																									continue 'l222;
																								} else {
																									v893 = v891;
																									break 'b216;
																								}
																							} else {
																								v893 = v891;
																								break 'b216;
																							}
																						} else {
																							v893 = v891;
																							break 'b216;
																						}
																					}
																				} else {
																					v893 = splat(v682 as u32);
																					break 'b216;
																				}
																			} else {
																				v893 = splat(v682 as u32);
																				break 'b216;
																			}
																		}
																		'b230: {
																			v894 = (v683 < 4u32);
																			if v894 {
																				v909 = bsl_r(v722, splat(if v657 { u32::MAX } else { 0 }), splat(if v894 { u32::MAX } else { 0 }));
																				v912 = v909;
																				break 'b230;
																			} else {
																				v912 = splat(if v894 { u32::MAX } else { 0 });
																				break 'b230;
																			}
																		}
																		'b242: {
																			v913 = v912;
																			v914 = bic_r(v722, v913);
																			v915 = any(&v914);
																			if v915 {
																				'b247: {
																					v917 = (v683 >= 4u32);
																					if v917 {
																						'b252: {
																							v925 = i703ee810fa35d6f3(cx, fp.wrapping_add(47616), v914, v151, v677);
																							v929 = (((v151.wrapping_add(((v925.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v931 = ((v929 & 234881024u32)).wrapping_shr(25u32 as u32);
																							v935 = (((v151.wrapping_add(((v677.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v936 = (v935 == 3u32);
																							if v936 {
																								v946 = splat(if v936 { u32::MAX } else { 0 });
																								break 'b252;
																							} else {
																								v944 = bsl_r(v914, splat(if ((v931 == 3u32)) { u32::MAX } else { 0 }), splat(if v936 { u32::MAX } else { 0 }));
																								v946 = v944;
																								break 'b252;
																							}
																						}
																						v949 = bsl_r(v914, orr_r(v946, splat(if ((v931 == 4u32)) { u32::MAX } else { 0 })), splat(if v917 { u32::MAX } else { 0 }));
																						v939 = v949;
																						break 'b247;
																					} else {
																						v939 = splat(if v917 { u32::MAX } else { 0 });
																						break 'b247;
																					}
																				}
																				v940 = bsl_r(v914, v939, v912);
																				v920 = v940;
																				break 'b242;
																			} else {
																				v920 = v912;
																				break 'b242;
																			}
																		}
																		v921 = v920;
																		v922 = and_r(v722, v921);
																		v923 = any(&v922);
																		if v923 {
																			v951 = add_r(v893, splat(12u32 as u32));
																			v953 = add64(splat64(v151 as u64), cat_w(v951, R([vdupq_n_u32(0); 2])));
																			v954 = ld_u32((0u64.wrapping_add((v151 as u64))) as *const u8, ix_on(v922, v951), 1);
																			{ let i = words2(v951); stj_u32(v922, orr_r(v954, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		} else {
																			(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v733, v742, v745, v791, v792, v793, v794, v795, v796, v797);
																			break 'b174;
																		}
																	}
																} else {
																	(v690, v691, v692, v693, v694, v695, v696, v697, v698, v699) = (v662, v663, v664, v665, v666, v667, v668, v669, v670, v671);
																	break 'b174;
																}
															}
															v700 = bic_r(v660, v139);
															v701 = any(&v700);
															if v701 {
																v959 = v661.wrapping_add(1u32);
																if v701 {
																	if ((v959 < v597)) {
																		(v660, v661, v662, v663, v664, v665, v666, v667, v668, v669, v670, v671) = (v700, v959, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		continue 'l147;
																	} else {
																		(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																		break 'b119;
																	}
																} else {
																	(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																	break 'b119;
																}
															} else {
																(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699);
																break 'b119;
															}
														}
													} else {
														(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
														break 'b119;
													}
												} else {
													(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
													break 'b119;
												}
											} else {
												(v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632) = (v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588);
												break 'b119;
											}
										}
									}
									v633 = bic_r(v573, v139);
									v634 = any(&v633);
									if v634 {
										v967 = v574.wrapping_add(1u32);
										if v634 {
											if ((v967 < v152)) {
												(v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588) = (v633, v967, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632);
												continue 'l102;
											} else {
												(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
												break 'b93;
											}
										} else {
											(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
											break 'b93;
										}
									} else {
										(v604, v605, v606, v607, v608, v609, v610) = (v619, v624, v623, v625, v620, v621, v622);
										break 'b93;
									}
								}
							} else {
								(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v604, v605, v606, v607, v608, v609, v610) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v611 = bic_r(v420, v139);
					v612 = any(&v611);
					if v612 {
						'b122: {
							v975 = v151.wrapping_add(508u64);
							v976 = i66e4c1fbc11e3adb(cx, fp.wrapping_add(46080), v611, v151, v152);
							(((v975 as u64)) as *mut u32).write_unaligned((words2(v976)[last(&v611)] as u32));
							(((v151.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v611)] as u32));
							(((v151.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v605)[last(&v611)] as u32));
							(((v151.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v413)[last(&v611)] as u32));
							(((v155 as u64)) as *mut u32).write_unaligned(v156);
							(((v151.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v414)[last(&v611)] as u32));
							(((v151.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v562)[last(&v611)] as u32));
							(((v151.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v415)[last(&v611)] as u32));
							(((v151.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v564)[last(&v611)] as u32));
							(((v151.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v416)[last(&v611)] as u32));
							(((v151.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v566)[last(&v611)] as u32));
							(((v151.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v611)] as u32));
							(((v151.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v611)] as u32));
							(((v151.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v607)[last(&v611)] as u32));
							v1003 = v151.wrapping_add(576u64);
							(((v1003 as u64)) as *mut u32).write_unaligned((words2(add_r(v417, v419))[last(&v611)] as u32));
							(((v151.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v568)[last(&v611)] as u32));
							v1009 = cne_r(v608, splat(0u32 as u32));
							v1010 = and_r(v611, v1009);
							v1011 = any(&v1010);
							if v1011 {
								(((v151.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v1010)] as u32));
								(((v151.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v609)[last(&v1010)] as i32));
								(((v151.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v610)[last(&v1010)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1022 = v116.wrapping_add(412u64);
						v1024 = (((v151.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1022 as u64)) as *mut u32).write_unaligned(v1024.wrapping_sub(320u32));
						v1028 = cne_r(v604, splat(0u32 as u32));
						v1029 = and_r(v611, v1028);
						v1030 = any(&v1029);
						if v1030 {
							(((v117 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v608))[last(&v1029)] as u32));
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
	}
}

/// `packed_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8177728a1e20933(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = id133974328ec98cb(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i584246addcc95b94(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = id133974328ec98cb(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = i584246addcc95b94(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = icb491d0a44d44f99(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = icb491d0a44d44f99(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if842355bbf901a96(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i64618baa36f00cb9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7f330379017412f1(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if84f065f722f5e69(cx: Cx) {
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
	i4891b038e12b3f4c(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `atoms_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if850e9f16921dc56(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v20: u32;
	let mut v25: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v20 = (v14.wrapping_add(v17.wrapping_mul((8i64 as i32))) as u32);
	v25 = (((v8.wrapping_add(((v20.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `clif_f16_column`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8530aaee686e8be(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = ica858ac3c5e66a55(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = ica858ac3c5e66a55(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = i9cf8d582d511bb00(cx, fp.wrapping_add(0), v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `wave_source_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8596757dbef1462(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8654a2cc31b73db(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<4>;
	let mut v182: R<4>;
	let mut v225: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = ia215259217eebe44(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i6506bd37c82c5674(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					ia1e38f2d97e30a90(cx, fp.wrapping_add(84480), v104, v55, v69, v72, false);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = if4d177b29973b08b(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					i22d96c7c8f2830dc(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = if4d177b29973b08b(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v135 = if4d177b29973b08b(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					i144163cf7ba8b1da(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<4> = v170; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v164, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v164, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v164, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v164, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						iad73f55bfd637c86(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					ib58a75888912f26c(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i5857178ef385935d(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i9a10bee460ee146e(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i9a10bee460ee146e(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					id528af0afc429620(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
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

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8a145dd9853a732(cx: Cx) {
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
	i0f643fd1fb18bebd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_waits`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8b5602b4def16bf(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: bool;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v120: u32;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: u32;
	'b4: {
		v4 = k;
		v16 = lda_u64(a1, v4);
		v17 = add64(a1, splat64(72u64 as u64));
		v18 = i21558bbe6d4d75ad(cx, fp.wrapping_add(13824), v4, a0, v16, v17, a2);
		v19 = lda_u64(a1, v4);
		v20 = i7e8ba81dc8ba1982(cx, fp.wrapping_add(13824), v4, a0, v19, v17, v18);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(a1, v24);
			v28 = ie88e4af6db9b90c3(cx, fp.wrapping_add(13824), v24, a0, v27, v17, v18);
			v29 = lda_u64(a1, v24);
			v33 = lda_u32_o(add64(v29, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
			(v38, v39, v40, v41) = (v24, 0u32, v23, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v33);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							'b13: {
								v55 = lda_u64(a1, v51);
								v56 = add_r(v28, splat(40u32 as u32));
								v61 = lda_u64(add64(v55, cat_w(add_r(v56, splat(8u32.wrapping_mul(v39) as u32)), R([vdupq_n_u32(0); 2]))), v51);
								v62 = i210ae068ae1623c2(cx, fp.wrapping_add(13824), v51, a0, a1, v61, a3);
								v63 = v62;
								v64 = and_r(v51, v63);
								v65 = bic_r(v51, v64);
								v66 = bic_r(v65, v40);
								v67 = any(&v66);
								if v67 {
									(v77, v78, v79, v80) = (v66, 0u32, v41, v40);
									'l12: loop {
										v81 = any(&v77);
										if v81 {
											v84 = lda_u32(add64(a1, splat64(52u64 as u64)), v77);
											v86 = clt_r(splat(v78 as u32), v84);
											v87 = and_r(v77, v86);
											v88 = any(&v87);
											if v88 {
												'b22: {
													v91 = cne_r(splat(v78 as u32), a2);
													v92 = (v78 as u64);
													v96 = and_r(v91, eq64(and_r(shr64(a3, (v92 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v97 = v96;
													v98 = and_r(v87, v97);
													v99 = any(&v98);
													if v99 {
														v102 = lda_u64(a1, v98);
														v103 = lda_u64(a1, v98);
														v104 = i21558bbe6d4d75ad(cx, fp.wrapping_add(13824), v98, a0, v103, v17, splat(v78 as u32));
														v105 = if6a0579b101f974b(cx, fp.wrapping_add(13824), v98, a0, v102, v17, v104, v61);
														v106 = bsl_r(v98, v105, v96);
														v109 = v106;
														break 'b22;
													} else {
														v109 = v96;
														break 'b22;
													}
												}
												v110 = v109;
												v111 = and_r(v87, v110);
												v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v79);
												v113 = orr_r(v80, v111);
												v114 = bic_r(v87, v113);
												v115 = any(&v114);
												if v115 {
													v117 = v78.wrapping_add(1u32);
													(v77, v78, v79, v80) = (v114, v117, v112, v113);
													continue 'l12;
												} else {
													(v72, v73) = (v113, v112);
													break 'b13;
												}
											} else {
												(v72, v73) = (v80, v79);
												break 'b13;
											}
										} else {
											(v72, v73) = (v80, v79);
											break 'b13;
										}
									}
								} else {
									(v72, v73) = (v40, v41);
									break 'b13;
								}
							}
							v74 = bic_r(v51, v72);
							v75 = any(&v74);
							if v75 {
								v120 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v74, v120, v72, v73);
								continue 'l3;
							} else {
								(v44, v45) = (v72, v73);
								break 'b9;
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v24, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v36;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8e85ea33c31be9e(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i5a8dd9637af2a82e(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `text_len`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8f5522cbcf4d8fd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (fp as u64).wrapping_add(1024);
		v10 = i0f88ce094599383f(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i0f88ce094599383f(cx, fp.wrapping_add(2560), v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

