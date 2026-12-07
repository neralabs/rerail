//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `chains_names_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9571217fa8f21d9f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v26: R<1>;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v114: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v163: u32;
	let mut v167: u64;
	let mut v175: u32;
	let mut v186: u32;
	let mut v178: u32;
	let mut v198: u32;
	let mut v231: u32;
	let mut v202: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: u32;
	let mut v232: u64;
	let mut v233: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v238: u64;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v247: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v223: u32;
	let mut v288: u32;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: u32;
	let mut v291: u32;
	let mut v292: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v299: u32;
	let mut v301: u32;
	let mut v303: u32;
	let mut v309: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v320: u32;
	let mut v325: u32;
	let mut v333: u32;
	v26 = k;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(41472);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(24576), v26, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(7936), 176);
	v81 = (l64(v80)[first(&v26) & 7] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v26, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v26, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v97 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v101 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v102 = (v101 != 0u32);
			if v102 {
				v109 = v102;
				break 'b5;
			} else {
				v106 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v107 = (v106 != 0u32);
				v109 = v107;
				break 'b5;
			}
		}
		if v109 {
			return ;
		} else {
			v114 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v26, v121);
			v123 = bic_r(v26, v122);
			v124 = any(&v123);
			if v124 {
				v127 = cne_r(v114, splat(0u32 as u32));
				v128 = and_r(v123, v127);
				v129 = orr_r(v122, v128);
				v130 = bic_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b15: {
						v135 = (((v91.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v136 = i3da52405010071fc(cx, fp.wrapping_add(24576), v130, v76, v135);
						v138 = (((v91.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v139 = i3da52405010071fc(cx, fp.wrapping_add(24576), v130, v76, v138);
						v141 = (((v91.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v142 = i3da52405010071fc(cx, fp.wrapping_add(24576), v130, v76, v141);
						v143 = (fp as u64).wrapping_add(20480);
						core::ptr::write_bytes((v143 as u64) as *mut u8, 0, 16);
						(((v143 as u64)) as *mut u64).write_unaligned(v142);
						v146 = (fp as u64).wrapping_add(20488);
						v148 = (((v142.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v146 as u64)) as *mut u32).write_unaligned(v148);
						if v131 {
							v152 = 0u32;
							'l14: loop {
								'b20: {
									v154 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
									v156 = v154.wrapping_sub(31u32).wrapping_add(v152);
									v157 = (fp as u64).wrapping_add(21760);
									v158 = (fp as u64).wrapping_add(27136);
									i728be46be3e991a4(cx, fp.wrapping_add(24576), v130, v139, v156, v157.wrapping_sub(v158));
									v161 = iaceb956aa1528065(cx, fp.wrapping_add(24576), v130, splat64(v157 as u64));
									v162 = (l64(v161)[first(&v130) & 7] as u64);
									v163 = icd458a734962ca83(cx, fp.wrapping_add(24576), v130, v143, v157, v162);
									v167 = v136.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v152)) as u64)));
									if ((v163 == 4294967295u32)) {
										v175 = 0u32;
										break 'b20;
									} else {
										v175 = v163;
										break 'b20;
									}
								}
								(((v167 as u64)) as *mut u32).write_unaligned(v175);
								if v131 {
									v178 = v152.wrapping_add(1u32);
									if v131 {
										if ((v178 < 31u32)) {
											v152 = v178;
											continue 'l14;
										} else {
											break 'b15;
										}
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							}
						} else {
							break 'b15;
						}
					}
					'b22: {
						if v131 {
							v186 = 0u32;
							'l21: loop {
								'b33: {
									if ((v186 != 0u32)) {
										if ((v186 != 111u32)) {
											'b44: {
												if ((v186 < 111u32)) {
													v210 = v186.wrapping_sub(1u32);
													v214 = v210;
													break 'b44;
												} else {
													v212 = v186.wrapping_sub(2u32);
													v214 = v212;
													break 'b44;
												}
											}
											v215 = (fp as u64).wrapping_add(22016);
											v216 = (fp as u64).wrapping_add(27136);
											i728be46be3e991a4(cx, fp.wrapping_add(24576), v130, v139, v214, v215.wrapping_sub(v216));
											v219 = iaceb956aa1528065(cx, fp.wrapping_add(24576), v130, splat64(v215 as u64));
											v220 = (l64(v219)[first(&v130) & 7] as u64);
											v221 = icd458a734962ca83(cx, fp.wrapping_add(24576), v130, v143, v215, v220);
											v198 = v221;
											break 'b33;
										} else {
											v198 = 4294967295u32;
											break 'b33;
										}
									} else {
										v198 = 4294967295u32;
										break 'b33;
									}
								}
								v202 = v136.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(v186)) as u64)));
								v204 = splat(if ((v198 == 4294967295u32)) { u32::MAX } else { 0 });
								v205 = bic_r(v130, v204);
								v207 = (words1(bsl_r(v205, splat(v198 as u32), splat(0u32 as u32)))[first(&v130) & 7] as u32);
								(((v202 as u64)) as *mut u32).write_unaligned(v207);
								if v131 {
									v223 = v186.wrapping_add(1u32);
									if v131 {
										if ((v223 < 156u32)) {
											v186 = v223;
											continue 'l21;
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
					}
					'b35: {
						if v131 {
							v231 = 0u32;
							'l34: loop {
								'b47: {
									v232 = v139.wrapping_add(332u64);
									v233 = (((v232 as u64)) as *const u32).read_unaligned();
									v236 = v233.wrapping_sub(31u32).wrapping_sub(99u32).wrapping_add(v231);
									v237 = (fp as u64).wrapping_add(21760);
									v238 = (fp as u64).wrapping_add(27136);
									i728be46be3e991a4(cx, fp.wrapping_add(24576), v130, v139, v236, v237.wrapping_sub(v238));
									v241 = iaceb956aa1528065(cx, fp.wrapping_add(24576), v130, splat64(v237 as u64));
									v242 = (l64(v241)[first(&v130) & 7] as u64);
									v243 = icd458a734962ca83(cx, fp.wrapping_add(24576), v130, v143, v237, v242);
									v245 = 1200u32.wrapping_add(16u32.wrapping_mul(v231));
									v247 = v136.wrapping_add(((v245 as u64)));
									if ((v243 == 4294967295u32)) {
										v288 = 0u32;
										break 'b47;
									} else {
										v288 = v243;
										break 'b47;
									}
								}
								'b53: {
									(((v247 as u64)) as *mut u32).write_unaligned(v288);
									if v131 {
										v291 = 0u32;
										'l52: loop {
											v292 = v245.wrapping_add(4u32);
											v296 = v136.wrapping_add(((v292.wrapping_add(4u32.wrapping_mul(v291)) as u64)));
											v298 = (((v139.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
											v299 = (((v232 as u64)) as *const u32).read_unaligned();
											v301 = 336u32.wrapping_add(4u32.wrapping_mul(v298));
											v303 = v301.wrapping_add(4u32.wrapping_mul(v299));
											v309 = (((v139.wrapping_add(((v301.wrapping_add(4u32.wrapping_mul(v299.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = v303.wrapping_add(v309).wrapping_add(3u32);
											v313 = (v311 & ((!3u32)));
											v320 = (((v139.wrapping_add(((v313.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v231).wrapping_add(v291))) as u64))) as u64)) as *const u32).read_unaligned();
											(((v296 as u64)) as *mut u32).write_unaligned(v320);
											if v131 {
												v325 = v291.wrapping_add(1u32);
												if v131 {
													if ((v325 < 3u32)) {
														v291 = v325;
														continue 'l52;
													} else {
														break 'b53;
													}
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										}
									} else {
										break 'b53;
									}
								}
								if v131 {
									v333 = v231.wrapping_add(1u32);
									if v131 {
										if ((v333 < 99u32)) {
											v231 = v333;
											continue 'l34;
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								} else {
									break 'b35;
								}
							}
						} else {
							break 'b35;
						}
					}
					(((v136.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v136.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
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

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i957ccf36dc91cf43(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9582f274820974a5(cx: Cx) {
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
	i338b509fb0d6967f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i95f583baacce5713(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(76800);
					i1a24eaf414c40895(cx, fp.wrapping_add(56832), v105, v48, v63, v66, true, v109.wrapping_sub(v110));
					v114 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v115 = v63.wrapping_add(4u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					v117 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v116);
					v118 = (fp as u64).wrapping_add(33792);
					v119 = (fp as u64).wrapping_add(59904);
					i7e58f0dc5a9ddae0(cx, fp.wrapping_add(56832), v105, v117, v114, v118.wrapping_sub(v119));
					v122 = (((v115 as u64)) as *const u32).read_unaligned();
					v123 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v122);
					v125 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v126 = i3da52405010071fc(cx, fp.wrapping_add(56832), v105, v48, v125);
					v127 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v118 as u64) as *const u8, (v127 as u64) as *mut u8, 64);
					v129 = (((v127 as u64)) as *const u64).read_unaligned();
					v131 = (((v129.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = (fp as u64).wrapping_add(38144);
					v133 = (fp as u64).wrapping_add(82944);
					ia90b8056673b751f(cx, fp.wrapping_add(56832), v105, v126, v109, v131, v132.wrapping_sub(v133));
					v136 = (fp as u64).wrapping_add(44800);
					v137 = (fp as u64).wrapping_add(89088);
					i002c47489d1af423(cx, fp.wrapping_add(56832), v105, v109, v118, v123, v132, v136.wrapping_sub(v137));
					i961f626826605467(cx, fp.wrapping_add(56832), v105, v136, v123, v74);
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

/// `po_search`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9612034df0c92858(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v14: R<1>;
	let mut v19: bool;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v124: bool;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v105: u32;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v126: R<2>;
	let mut v676: u64;
	let mut v128: R<2>;
	let mut v677: u64;
	let mut v130: R<2>;
	let mut v678: u64;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v156: u32;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v205: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v234: R<1>;
	let mut v235: u32;
	let mut v236: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v548: R<1>;
	let mut v553: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v237: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v239: R<1>;
	let mut v545: R<1>;
	let mut v568: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v282: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v570: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v283: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v285: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v597: bool;
	let mut v277: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v604: R<2>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: bool;
	let mut v599: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v355: bool;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v640: u32;
	let mut v641: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v344: u32;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v642: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v650: R<1>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v655: R<1>;
	let mut v659: R<2>;
	let mut v663: R<1>;
	let mut v666: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v389: R<1>;
	let mut v390: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v668: u32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v542: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v414: R<2>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v428: R<2>;
	let mut v429: u64;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v441: u64;
	let mut v442: u64;
	let mut v446: u64;
	let mut v447: u64;
	let mut v452: R<2>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v466: R<2>;
	let mut v680: u64;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v681: u64;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v679: u64;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v536: R<2>;
	v6 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v19 = false;
	v31 = 0u64;
	v32 = 0u32;
	(v37, v38, v39, v40, v41) = (v6, 0u32, v14, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v42 = any(&v37);
			if v42 {
				v51 = lda_u32(add64(a1, splat64(52u64 as u64)), v37);
				v53 = clt_r(splat(v38 as u32), v51);
				v54 = and_r(v37, v53);
				v55 = any(&v54);
				if v55 {
					'b11: {
						v58 = (v38 as u64);
						v61 = ne64(and_r(shr64(a2, (v58 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
						v62 = v61;
						v63 = bic_r(v54, v62);
						v64 = any(&v63);
						if v64 {
							v67 = i592c348af5638413(cx, fp.wrapping_add(18944), v63, a0, a1, splat(v38 as u32));
							v69 = bsl_r(v63, ceq_r(v67, R([vdupq_n_u32(0); 1])), v61);
							v72 = v69;
							break 'b11;
						} else {
							v72 = v61;
							break 'b11;
						}
					}
					'b20: {
						v73 = v72;
						v74 = and_r(v54, v73);
						v75 = bic_r(v54, v74);
						v76 = bic_r(v75, v39);
						v77 = any(&v76);
						if v77 {
							v80 = ceq_r(v40, splat(12u32 as u32));
							v81 = and_r(v76, v80);
							v82 = bsl_r(v81, splat(if false { u32::MAX } else { 0 }), v41);
							v83 = orr_r(v39, v81);
							v84 = bic_r(v76, v74);
							v85 = bic_r(v84, v83);
							v86 = any(&v85);
							if v86 {
								v98 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v40), R([vdupq_n_u32(0); 1])));
								sta_u8(v98, v85, splat(((v38 as u8)) as u32));
								v102 = bsl_r(v85, add_r(v40, splat(1u32 as u32)), v40);
								(v89, v90, v91) = (v83, v102, v82);
								break 'b20;
							} else {
								(v89, v90, v91) = (v83, v40, v82);
								break 'b20;
							}
						} else {
							(v89, v90, v91) = (v39, v40, v41);
							break 'b20;
						}
					}
					v92 = bic_r(v54, v89);
					v93 = any(&v92);
					if v93 {
						v105 = v38.wrapping_add(1u32);
						(v37, v38, v39, v40, v41) = (v92, v105, v89, v90, v91);
						continue 'l1;
					} else {
						(v44, v45, v46) = (v89, v90, v91);
						break 'b6;
					}
				} else {
					(v44, v45, v46) = (v39, v40, v41);
					break 'b6;
				}
			} else {
				(v44, v45, v46) = (v39, v40, v41);
				break 'b6;
			}
		}
		'b14: {
			v47 = bic_r(v6, v44);
			v48 = any(&v47);
			if v48 {
				v109 = clt_r(v45, splat(2u32 as u32));
				v110 = and_r(v47, v109);
				v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v46);
				v112 = orr_r(v44, v110);
				v113 = bic_r(v47, v112);
				v114 = any(&v113);
				if v114 {
					v119 = R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v45.0[r], vdupq_n_u32(31)))) }]);
					(v122, v123) = (v113, 0u32);
					'l17: loop {
						'b27: {
							v124 = any(&v122);
							if v124 {
								v142 = clt_r(splat(v123 as u32), v119);
								v143 = and_r(v122, v142);
								v144 = any(&v143);
								if v144 {
									sta_u64(add64(a3, cat_w(add_r(a4, splat(24u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v143, splat64(18446744073709551615u64 as u64));
									v152 = bic_r(v143, v112);
									v153 = any(&v152);
									if v153 {
										v156 = v123.wrapping_add(1u32);
										(v122, v123) = (v152, v156);
										continue 'l17;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v126 = fla((fp as u64).wrapping_add(10496), 4);
						v676 = (fp as u64).wrapping_add(10496);
						{ let v: R<2> = a2; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v128 = fla((fp as u64).wrapping_add(10752), 4);
						v677 = (fp as u64).wrapping_add(10752);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v130 = fla((fp as u64).wrapping_add(11008), 4);
						v678 = (fp as u64).wrapping_add(11008);
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v113, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v132 = i3bc1d4869541e9e0(cx, fp.wrapping_add(18944), v113, a0, a1, v676, v677, v678);
						v134 = ceq_r(v132, R([vdupq_n_u32(0); 1]));
						v135 = and_r(v113, v134);
						v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v111);
						v137 = orr_r(v112, v135);
						v138 = bic_r(v113, v137);
						v139 = any(&v138);
						if v139 {
							v159 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v160 = i0bfdc173c8d8deeb(cx, fp.wrapping_add(18944), v138, a3, a4, v45, v159);
							v162 = add_r(a4, mul_r(splat(24u32 as u32), v160));
							v164 = add64(a3, cat_w(v162, R([vdupq_n_u32(0); 1])));
							v165 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v164, v138, v165);
							v169 = add64(a3, cat_w(add_r(v162, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v170 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v169, v138, v170);
							v174 = add64(a3, cat_w(add_r(v162, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v175 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							sta_u64_o(v174, v138, v175);
							v177 = add_r(a4, splat(98304u32 as u32));
							sta_u32_o(add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v160)), R([vdupq_n_u32(0); 1]))), v138, splat(4294967295u32 as u32));
							(v185, v186, v187, v188, v189, v190) = (v138, v160, v137, splat64(v31 as u64), splat(v32 as u32), v136);
							'l32: loop {
								'b37: {
									v191 = any(&v185);
									if v191 {
										v199 = clt_r(v186, v119);
										v200 = and_r(v185, v199);
										v201 = any(&v200);
										if v201 {
											'b43: {
												v205 = add_r(a4, mul_r(splat(24u32 as u32), v186));
												v208 = lda_u64(add64(a3, cat_w(v205, R([vdupq_n_u32(0); 1]))), v200);
												v210 = eq64(v208, splat64(18446744073709551615u64 as u64));
												v211 = and_r(v200, v210);
												v212 = bic_r(v200, v211);
												v213 = bic_r(v212, v187);
												v214 = any(&v213);
												if v214 {
													v220 = lda_u64(add64(a3, cat_w(add_r(v205, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v224 = lda_u64(add64(a3, cat_w(add_r(v205, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													(v234, v235, v236) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l42: loop {
														'b53: {
															v237 = any(&v234);
															if v237 {
																v242 = clt_r(splat(v235 as u32), v45);
																v243 = and_r(v234, v242);
																v244 = any(&v243);
																if v244 {
																	'b62: {
																		v251 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v235 as u32)), R([vdupq_n_u32(0); 1]))), v243);
																		v252 = v251;
																		v255 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v235 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																		v260 = and_r(v255, eq64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v251, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v261 = v260;
																		v262 = and_r(v243, v261);
																		v263 = any(&v262);
																		if v263 {
																			v266 = ia109a12d3cc00308(cx, fp.wrapping_add(18944), v262, a0, a1, v252, v224);
																			v267 = bsl_r(v262, v266, v260);
																			v270 = v267;
																			break 'b62;
																		} else {
																			v270 = v260;
																			break 'b62;
																		}
																	}
																	v271 = v270;
																	v272 = and_r(v243, v271);
																	v273 = bsl_r(v272, splat(if true { u32::MAX } else { 0 }), v236);
																	v274 = bic_r(v243, v187);
																	v275 = any(&v274);
																	if v275 {
																		v277 = v235.wrapping_add(1u32);
																		(v234, v235, v236) = (v274, v277, v273);
																		continue 'l42;
																	} else {
																		v239 = v273;
																		break 'b53;
																	}
																} else {
																	v239 = v236;
																	break 'b53;
																}
															} else {
																v239 = v236;
																break 'b53;
															}
														}
														(v280, v281, v282) = (v213, 0u32, splat(if false { u32::MAX } else { 0 }));
														'l58: loop {
															'b72: {
																v283 = any(&v280);
																if v283 {
																	v288 = clt_r(splat(v281 as u32), v45);
																	v289 = and_r(v280, v288);
																	v290 = any(&v289);
																	if v290 {
																		'b84: {
																			v297 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v281 as u32)), R([vdupq_n_u32(0); 1]))), v289);
																			v298 = v297;
																			v301 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v281 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																			v307 = orr_r(v301, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(cat_w(v297, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v308 = and_r(v289, v307);
																			v309 = bic_r(v289, v308);
																			v310 = bic_r(v309, v187);
																			v311 = any(&v310);
																			if v311 {
																				'b90: {
																					v314 = v239;
																					v315 = and_r(v310, v314);
																					v316 = any(&v315);
																					if v316 {
																						v323 = ia109a12d3cc00308(cx, fp.wrapping_add(18944), v315, a0, a1, v298, v224);
																						v325 = bsl_r(v315, ceq_r(v323, R([vdupq_n_u32(0); 1])), v239);
																						v328 = v325;
																						break 'b90;
																					} else {
																						v328 = v239;
																						break 'b90;
																					}
																				}
																				v329 = v328;
																				v330 = and_r(v310, v329);
																				v331 = orr_r(v308, v330);
																				v332 = bic_r(v310, v331);
																				v333 = bic_r(v332, v187);
																				v334 = any(&v333);
																				if v334 {
																					v336 = fla((fp as u64).wrapping_add(13824), 4);
																					v337 = id0af8ef802182bb7(cx, fp.wrapping_add(18944), v333, a0, a1, v298, v224, v336);
																					v339 = cne_r(v337, splat(0u32 as u32));
																					v340 = and_r(v333, v339);
																					v341 = bsl_r(v340, splat(if true { u32::MAX } else { 0 }), v282);
																					v319 = v341;
																					break 'b84;
																				} else {
																					v319 = v282;
																					break 'b84;
																				}
																			} else {
																				v319 = v282;
																				break 'b84;
																			}
																		}
																		v320 = bic_r(v289, v187);
																		v321 = any(&v320);
																		if v321 {
																			v344 = v281.wrapping_add(1u32);
																			(v280, v281, v282) = (v320, v344, v319);
																			continue 'l58;
																		} else {
																			v285 = v319;
																			break 'b72;
																		}
																	} else {
																		v285 = v282;
																		break 'b72;
																	}
																} else {
																	v285 = v282;
																	break 'b72;
																}
															}
															if v214 {
																(v349, v350, v351, v352, v353, v354) = (v213, 0u32, v187, v188, v189, v190);
																'l85: loop {
																	v355 = any(&v349);
																	if v355 {
																		v358 = clt_r(splat(v350 as u32), v45);
																		v359 = and_r(v349, v358);
																		v360 = any(&v359);
																		if v360 {
																			'b108: {
																				v367 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), splat(v350 as u32)), R([vdupq_n_u32(0); 1]))), v359);
																				v368 = v367;
																				v371 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v186.0[r], vdupq_n_s32(-(((v350 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
																				v372 = cat_w(v367, R([vdupq_n_u32(0); 1]));
																				v377 = orr_r(v371, ne64(and_r(shrv64(v224, and_r(lo::<1, 2>(v372), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v378 = and_r(v359, v377);
																				v379 = bic_r(v359, v378);
																				v380 = bic_r(v379, v351);
																				v381 = any(&v380);
																				if v381 {
																					'b111: {
																						v384 = v239;
																						v385 = and_r(v380, v384);
																						v386 = any(&v385);
																						if v386 {
																							v396 = ia109a12d3cc00308(cx, fp.wrapping_add(18944), v385, a0, a1, v368, v224);
																							v398 = bsl_r(v385, ceq_r(v396, R([vdupq_n_u32(0); 1])), v239);
																							v401 = v398;
																							break 'b111;
																						} else {
																							v401 = v239;
																							break 'b111;
																						}
																					}
																					v402 = v401;
																					v403 = and_r(v380, v402);
																					v404 = orr_r(v378, v403);
																					v405 = bic_r(v380, v404);
																					v406 = bic_r(v405, v351);
																					v407 = any(&v406);
																					if v407 {
																						'b122: {
																							v409 = v285;
																							v410 = and_r(v406, v409);
																							v411 = any(&v410);
																							if v411 {
																								v414 = fla((fp as u64).wrapping_add(13824), 4);
																								v415 = id0af8ef802182bb7(cx, fp.wrapping_add(18944), v410, a0, a1, v368, v224, v414);
																								v417 = bsl_r(v410, ceq_r(v415, splat(0u32 as u32)), v285);
																								v420 = v417;
																								break 'b122;
																							} else {
																								v420 = v285;
																								break 'b122;
																							}
																						}
																						v421 = v420;
																						v422 = and_r(v406, v421);
																						v423 = orr_r(v404, v422);
																						v424 = bic_r(v406, v423);
																						v425 = bic_r(v424, v351);
																						v426 = any(&v425);
																						if v426 {
																							'b127: {
																								v428 = fla((fp as u64).wrapping_add(14080), 48);
																								v429 = (l64(a0)[first(&v425) & 7] as u64);
																								v431 = eq64(a0, splat64(v429 as u64));
																								v432 = bic_r(v425, v431);
																								v433 = (l64(a1)[first(&v425) & 7] as u64);
																								v435 = eq64(a1, splat64(v433 as u64));
																								v436 = bic_r(v425, v435);
																								v437 = orr_r(v432, v436);
																								v438 = any(&v437);
																								if v438 {
																									v441 = (fp as u64).wrapping_add(14080);
																									v442 = (fp as u64).wrapping_add(33280);
																									i70729eef3ee91181(cx, fp.wrapping_add(18944), v425, a0, a1, v368, v224, v441.wrapping_sub(v442));
																									break 'b127;
																								} else {
																									v446 = (fp as u64).wrapping_add(14080);
																									v447 = (fp as u64).wrapping_add(33280);
																									i3467ea2e721131d3(cx, fp.wrapping_add(18944), v425, v429, v433, v368, v224, v446.wrapping_sub(v447));
																									break 'b127;
																								}
																							}
																							v452 = ld_u64(((fp as u64).wrapping_add(14080).wrapping_add(8u64)) as *const u8, iota(0), 48);
																							v454 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(44u64)) as *const u8, iota(0), 48);
																							v455 = bsl_w(v425, v452, v352);
																							v456 = bsl_r(v425, v454, v353);
																							v458 = ceq_r(v456, splat(0u32 as u32));
																							v459 = and_r(v425, v458);
																							v460 = bsl_r(v459, splat(if false { u32::MAX } else { 0 }), v354);
																							v461 = orr_r(v351, v459);
																							v462 = bic_r(v425, v423);
																							v463 = bic_r(v462, v461);
																							v464 = any(&v463);
																							if v464 {
																								'b132: {
																									v466 = fla((fp as u64).wrapping_add(17152), 4);
																									v680 = (fp as u64).wrapping_add(17152);
																									v467 = id195966df0d9b9bc(cx, fp.wrapping_add(18944), v463, v428, v208, v220);
																									{ let v: R<2> = v467; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																									v469 = fla((fp as u64).wrapping_add(17408), 4);
																									v681 = (fp as u64).wrapping_add(17408);
																									v470 = ge64(splat64(4294967295u64 as u64), v220);
																									v473 = and_r(v470, ge64(splat64(4294967295u64 as u64), v455));
																									v474 = and_r(v463, v473);
																									v476 = shr64(mul64(v220, v455), (16u64 as u32) % 64);
																									v477 = bic_r(v463, v423);
																									v478 = bic_r(v477, v474);
																									v479 = any(&v478);
																									if v479 {
																										v483 = ge64(v220, v455);
																										v484 = bic_r(v478, v483);
																										v485 = bsl_w(v484, v455, v220);
																										v486 = bsl_w(v484, v220, v455);
																										v488 = if5da3d5a5da37f56(cx, fp.wrapping_add(20480), v478, shr64(v485, (16u64 as u32) % 64), v486);
																										v489 = bsl_w(v478, v488, v476);
																										v492 = v489;
																										break 'b132;
																									} else {
																										v492 = v476;
																										break 'b132;
																									}
																								}
																								{ let v: R<2> = v492; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																								v494 = fla((fp as u64).wrapping_add(17664), 4);
																								v679 = (fp as u64).wrapping_add(17664);
																								{ let v: R<2> = orr_r(v224, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v372), splat(63)))); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v463, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																								v498 = i3bc1d4869541e9e0(cx, fp.wrapping_add(18944), v463, a0, a1, v679, v680, v681);
																								v500 = ceq_r(v498, R([vdupq_n_u32(0); 1]));
																								v501 = and_r(v463, v500);
																								v502 = bsl_r(v501, splat(if false { u32::MAX } else { 0 }), v460);
																								v503 = orr_r(v461, v501);
																								v504 = bic_r(v477, v503);
																								v505 = any(&v504);
																								if v505 {
																									v507 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																									v508 = i0bfdc173c8d8deeb(cx, fp.wrapping_add(18944), v504, a3, a4, v45, v507);
																									v510 = add_r(a4, mul_r(splat(24u32 as u32), v508));
																									v511 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																									v513 = add64(a3, cat_w(v510, R([vdupq_n_u32(0); 1])));
																									v514 = lda_u64(v513, v504);
																									v516 = lt64(v511, v514);
																									v517 = and_r(v504, v516);
																									v518 = any(&v517);
																									if v518 {
																										v521 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v513, v517, v521);
																										v525 = add64(a3, cat_w(add_r(v510, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v526 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17408)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v525, v517, v526);
																										v530 = add64(a3, cat_w(add_r(v510, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																										v531 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(17664)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
																										sta_u64(v530, v517, v531);
																										v536 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v508)), R([vdupq_n_u32(0); 1])));
																										sta_u32(v536, v517, orr_r(v186, splat(v350.wrapping_shl(16u32 as u32) as u32)));
																										(v389, v390, v391, v392) = (v503, v455, v456, v502);
																										break 'b108;
																									} else {
																										(v389, v390, v391, v392) = (v503, v455, v456, v502);
																										break 'b108;
																									}
																								} else {
																									(v389, v390, v391, v392) = (v503, v455, v456, v502);
																									break 'b108;
																								}
																							} else {
																								(v389, v390, v391, v392) = (v461, v455, v456, v460);
																								break 'b108;
																							}
																						} else {
																							(v389, v390, v391, v392) = (v351, v352, v353, v354);
																							break 'b108;
																						}
																					} else {
																						(v389, v390, v391, v392) = (v351, v352, v353, v354);
																						break 'b108;
																					}
																				} else {
																					(v389, v390, v391, v392) = (v351, v352, v353, v354);
																					break 'b108;
																				}
																			}
																			v393 = bic_r(v359, v389);
																			v394 = any(&v393);
																			if v394 {
																				v542 = v350.wrapping_add(1u32);
																				(v349, v350, v351, v352, v353, v354) = (v393, v542, v389, v390, v391, v392);
																				continue 'l85;
																			} else {
																				(v227, v228, v229, v230) = (v389, v390, v391, v392);
																				break 'b43;
																			}
																		} else {
																			(v227, v228, v229, v230) = (v351, v352, v353, v354);
																			break 'b43;
																		}
																	} else {
																		(v227, v228, v229, v230) = (v351, v352, v353, v354);
																		break 'b43;
																	}
																}
															} else {
																(v227, v228, v229, v230) = (v187, v188, v189, v190);
																break 'b43;
															}
														}
													}
												} else {
													(v227, v228, v229, v230) = (v187, v188, v189, v190);
													break 'b43;
												}
											}
											v231 = bic_r(v200, v227);
											v232 = any(&v231);
											if v232 {
												v545 = add_r(v186, splat(1u32 as u32));
												(v185, v186, v187, v188, v189, v190) = (v231, v545, v227, v228, v229, v230);
												continue 'l32;
											} else {
												(v193, v194) = (v227, v230);
												break 'b37;
											}
										} else {
											(v193, v194) = (v187, v190);
											break 'b37;
										}
									} else {
										(v193, v194) = (v187, v190);
										break 'b37;
									}
								}
								v195 = bic_r(v138, v193);
								v196 = any(&v195);
								if v196 {
									v548 = sub_r(v119, splat(1u32 as u32));
									v553 = lda_u64_o(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v548)), R([vdupq_n_u32(0); 1]))), v195);
									v555 = eq64(v553, splat64(18446744073709551615u64 as u64));
									v556 = and_r(v195, v555);
									v557 = bsl_r(v556, splat(if false { u32::MAX } else { 0 }), v194);
									v558 = orr_r(v193, v556);
									v559 = bic_r(v195, v558);
									v560 = any(&v559);
									if v560 {
										(v565, v566, v567) = (v559, v548, splat(0u32 as u32));
										'l50: loop {
											'b61: {
												v568 = any(&v565);
												if v568 {
													v575 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v566)), R([vdupq_n_u32(0); 1])));
													v576 = lda_u32(v575, v565);
													v578 = cne_r(v576, splat(4294967295u32 as u32));
													v579 = and_r(v565, v578);
													v580 = any(&v579);
													if v580 {
														v584 = bsl_r(v579, add_r(v567, splat(1u32 as u32)), v567);
														v585 = bic_r(v579, v558);
														v586 = any(&v585);
														if v586 {
															v589 = lda_u32(v575, v585);
															v590 = and_r(v589, splat(65535u32 as u32));
															(v565, v566, v567) = (v585, v590, v584);
															continue 'l50;
														} else {
															v570 = v584;
															break 'b61;
														}
													} else {
														v570 = v567;
														break 'b61;
													}
												} else {
													v570 = v567;
													break 'b61;
												}
											}
											(v593, v594, v595, v596) = (v559, v548, v570, splat64(0u64 as u64));
											'l67: loop {
												'b81: {
													v597 = any(&v593);
													if v597 {
														v604 = add64(a3, cat_w(add_r(v177, mul_r(splat(4u32 as u32), v594)), R([vdupq_n_u32(0); 1])));
														v605 = lda_u32(v604, v593);
														v607 = cne_r(v605, splat(4294967295u32 as u32));
														v608 = and_r(v593, v607);
														v609 = any(&v608);
														if v609 {
															v612 = add_r(a4, splat(114688u32 as u32));
															v613 = lda_u32(v604, v608);
															v618 = lda_u8(add64(a3, cat_w(add_r(v612, R([{ let r = 0usize; vshlq_u32(v613.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }])), R([vdupq_n_u32(0); 1]))), v608);
															v620 = bsl_r(v608, sub_r(v595, splat(1u32 as u32)), v595);
															v622 = lda_u32(add64(a1, splat64(56u64 as u64)), v608);
															sta_u8(add64(a5, cat_w(add_r(add_r(v622, splat(24u32 as u32)), v620), R([vdupq_n_u32(0); 1]))), v608, v618);
															v631 = bsl_w(v608, orr_r(v596, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v618, R([vdupq_n_u32(0); 1]))), splat(63)))), v596);
															v632 = bic_r(v608, v558);
															v633 = any(&v632);
															if v633 {
																v636 = lda_u32(v604, v632);
																v637 = and_r(v636, splat(65535u32 as u32));
																(v593, v594, v595, v596) = (v632, v637, v620, v631);
																continue 'l67;
															} else {
																v599 = v631;
																break 'b81;
															}
														} else {
															v599 = v596;
															break 'b81;
														}
													} else {
														v599 = v596;
														break 'b81;
													}
												}
												'b96: {
													if v560 {
														(v640, v641) = (0u32, v570);
														'l95: loop {
															'b105: {
																v642 = (v640 as u64);
																v646 = eq64(and_r(shr64(v599, (v642 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v647 = and_r(v559, v646);
																v648 = any(&v647);
																if v648 {
																	v655 = lda_u32(add64(a1, splat64(56u64 as u64)), v647);
																	v659 = add64(a5, cat_w(add_r(add_r(v655, splat(24u32 as u32)), v641), R([vdupq_n_u32(0); 1])));
																	sta_u8(v659, v647, splat(((v640 as u8)) as u32));
																	v663 = bsl_r(v647, add_r(v641, splat(1u32 as u32)), v641);
																	v666 = v663;
																	break 'b105;
																} else {
																	v666 = v641;
																	break 'b105;
																}
															}
															if v560 {
																v668 = v640.wrapping_add(1u32);
																if v560 {
																	if ((v668 < 64u32)) {
																		(v640, v641) = (v668, v666);
																		continue 'l95;
																	} else {
																		break 'b96;
																	}
																} else {
																	break 'b96;
																}
															} else {
																break 'b96;
															}
														}
													} else {
														break 'b96;
													}
												}
												v650 = bsl_r(v559, splat(if true { u32::MAX } else { 0 }), v557);
												v117 = v650;
												break 'b14;
											}
										}
									} else {
										v117 = v557;
										break 'b14;
									}
								} else {
									v117 = v194;
									break 'b14;
								}
							}
						} else {
							v117 = v136;
							break 'b14;
						}
					}
				} else {
					v117 = v111;
					break 'b14;
				}
			} else {
				v117 = v46;
				break 'b14;
			}
		}
		return v117;
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i961f626826605467(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v247: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v208: R<1>;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v272: u32;
	let mut v273: u64;
	let mut v274: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: bool;
	let mut v302: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: u64;
	let mut v198: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v306: u32;
	let mut v317: u64;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v334: u64;
	let mut v335: u64;
	let mut v337: u64;
	let mut v338: u64;
	let mut v339: u64;
	let mut v341: u64;
	let mut v343: u64;
	let mut v345: u64;
	let mut v348: u32;
	let mut v349: u32;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v361: i64;
	let mut v363: i64;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v229: u32;
	let mut v371: bool;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v710: R<1>;
	let mut v711: u32;
	let mut v712: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v310: u32;
	let mut v374: R<2>;
	let mut v378: bool;
	let mut v427: bool;
	let mut v700: u32;
	let mut v714: u32;
	let mut v715: u32;
	let mut v716: u64;
	let mut v718: u64;
	let mut v719: u32;
	let mut v720: u32;
	let mut v723: u32;
	let mut v724: u64;
	let mut v725: u64;
	let mut v726: u64;
	let mut v728: u64;
	let mut v729: u64;
	let mut v730: u64;
	let mut v732: u64;
	let mut v733: u64;
	let mut v734: u64;
	let mut v736: u64;
	let mut v738: u64;
	let mut v740: bool;
	let mut v221: u32;
	let mut v311: bool;
	let mut v381: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v396: u32;
	let mut v397: u32;
	let mut v403: u32;
	let mut v404: u64;
	let mut v405: u64;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v413: u64;
	let mut v416: u64;
	let mut v418: u32;
	let mut v671: u32;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v747: R<1>;
	let mut v751: R<1>;
	let mut v749: bool;
	let mut v314: R<1>;
	let mut v437: u64;
	let mut v430: u64;
	let mut v431: u64;
	let mut v432: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v752: R<1>;
	let mut v753: bool;
	let mut v755: u32;
	let mut v757: u32;
	let mut v765: u64;
	let mut v767: bool;
	let mut v438: u64;
	let mut v439: bool;
	let mut v688: u32;
	let mut v689: u32;
	let mut v690: R<1>;
	let mut v692: R<1>;
	let mut v695: R<1>;
	let mut v801: u32;
	let mut v771: R<1>;
	let mut v441: bool;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v774: u32;
	let mut v776: u32;
	let mut v778: u64;
	let mut v779: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v792: u64;
	let mut v794: bool;
	let mut v798: R<1>;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v560: u32;
	let mut v561: u32;
	let mut v571: u32;
	let mut v572: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v585: u64;
	let mut v588: R<2>;
	let mut v589: R<1>;
	let mut v591: u32;
	let mut v592: u32;
	let mut v599: u32;
	let mut v603: u64;
	let mut v605: u64;
	let mut v608: u64;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v617: u32;
	let mut v618: u32;
	let mut v625: u32;
	let mut v630: u64;
	let mut v632: R<2>;
	let mut v635: R<2>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v638: bool;
	let mut v639: u64;
	let mut v640: u64;
	let mut v482: u64;
	let mut v484: u32;
	let mut v487: R<2>;
	let mut v488: R<1>;
	let mut v646: u32;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v652: u32;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v659: u32;
	let mut v660: R<1>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v516: u64;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v492: u32;
	let mut v493: u64;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v551: u32;
	let mut v495: u32;
	let mut v496: u32;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u64;
	let mut v509: u64;
	let mut v513: u32;
	let mut v538: u64;
	let mut v531: u64;
	let mut v532: u64;
	let mut v533: u64;
	let mut v534: u64;
	let mut v536: u64;
	let mut v540: u64;
	let mut v542: u32;
	let mut v545: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (fp as u64).wrapping_add(12800);
						v88 = (fp as u64).wrapping_add(62976);
						i3621b3955dded18d(cx, fp.wrapping_add(57856), v9, v51, v76, v86, v87.wrapping_sub(v88));
						v91 = (fp as u64).wrapping_add(57856);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (fp as u64).wrapping_add(57904);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						i0d41fbdce23ebda1(cx, fp.wrapping_add(57856), v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (fp as u64).wrapping_add(57856);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (fp as u64).wrapping_add(57896);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (fp as u64).wrapping_add(57952);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (fp as u64).wrapping_add(68352);
								v190 = (fp as u64).wrapping_add(76800);
								ic1404beefdabbc52(cx, fp.wrapping_add(73216), v9, v52, v188, v189.wrapping_sub(v190));
								v193 = (fp as u64).wrapping_add(60416);
								v194 = (fp as u64).wrapping_add(88576);
								i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v9, v189, 4294967295u32, v193.wrapping_sub(v194));
								v197 = (fp as u64).wrapping_add(58368);
								v198 = (fp as u64).wrapping_add(86016);
								i8bc7d036814ac328(cx, fp.wrapping_add(73216), v9, v193, v197.wrapping_sub(v198));
								v201 = (fp as u64).wrapping_add(71168);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v197 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v9, a1, v51, v176, v203, 0u32, v154, 0u32, v173, a2);
								if ((!v205)) {
									v214 = orr_r(v174, v9);
									v217 = v214;
									break 'b52;
								} else {
									v217 = v174;
									break 'b52;
								}
							}
							v218 = bic_r(v9, v217);
							v219 = any(&v218);
							if v219 {
								v221 = v173.wrapping_add(1u32);
								if v219 {
									if ((v221 < v62)) {
										(v173, v174) = (v221, v217);
										continue 'l32;
									} else {
										v208 = v217;
										break 'b33;
									}
								} else {
									v208 = v217;
									break 'b33;
								}
							} else {
								v208 = v217;
								break 'b33;
							}
						}
					} else {
						v208 = v155;
						break 'b33;
					}
				}
				v209 = bic_r(v9, v208);
				v210 = any(&v209);
				if v210 {
					v229 = v154.wrapping_add(1u32);
					if v210 {
						if ((v229 < v60)) {
							(v154, v155) = (v229, v208);
							continue 'l17;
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
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v237, v238, v239, v240, v241, v242) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v244 = v141.wrapping_add(v238.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v260 = v56.wrapping_add(v238);
								v261 = (fp as u64).wrapping_add(57856);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v263 = (fp as u64).wrapping_add(57896);
								v264 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v265 = (fp as u64).wrapping_add(57952);
								v266 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v272 = v264.wrapping_add(v238.wrapping_mul(v266).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v273 = (fp as u64).wrapping_add(17920);
								v274 = (fp as u64).wrapping_add(61440);
								ic1404beefdabbc52(cx, fp.wrapping_add(57856), v237, v52, v272, v273.wrapping_sub(v274));
								v277 = v60.wrapping_add(v260);
								if any(&v237) { core::ptr::copy((v51 as u64) as *const u8, (v261 as u64) as *mut u8, 104); }
								v279 = (((base_on(&v237, (v263 as u64)) as u64)) as *const u32).read_unaligned();
								v280 = (((base_on(&v237, (v265 as u64)) as u64)) as *const u32).read_unaligned();
								v290 = (((base_on(&v237, (v52.wrapping_add(((v279.wrapping_add(v277.wrapping_mul(v280).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v291 = (fp as u64).wrapping_add(13824);
								v292 = (fp as u64).wrapping_add(81408);
								ibd18ef896f77df6f(cx, fp.wrapping_add(57856), v237, v273, v290, v291.wrapping_sub(v292));
								v296 = (((base_on(&v237, (v291.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v297 = bsl_r(v237, splat(v296 as u32), v239);
								v298 = v244.wrapping_add(8u32);
								v299 = v296;
								v300 = (v299 == 5u32);
								if v300 {
									v306 = 2u32;
									break 'b46;
								} else {
									v306 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v300 {
									v310 = v260;
									break 'b67;
								} else {
									v310 = 0u32;
									break 'b67;
								}
							}
							v311 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v237, a1, v51, v298, v291, v306, v238, v310, 0u32, a2);
							if ((!v311)) {
								v314 = orr_r(v240, v237);
								(v253, v254, v255, v256) = (v314, v297, v241, v242);
								break 'b49;
							} else {
								(v253, v254, v255, v256) = (v240, v297, v241, v242);
								break 'b49;
							}
						} else {
							v302 = any(&v237);
							if v302 {
								'b59: {
									v317 = (fp as u64).wrapping_add(57856);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v319 = (fp as u64).wrapping_add(57896);
									v320 = (((v319 as u64)) as *const u32).read_unaligned();
									v321 = (fp as u64).wrapping_add(57952);
									v322 = (((v321 as u64)) as *const u32).read_unaligned();
									v328 = v320.wrapping_add(v238.wrapping_mul(v322).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v329 = (fp as u64).wrapping_add(68352);
									v330 = (fp as u64).wrapping_add(76800);
									v331 = v329.wrapping_sub(v330);
									ic1404beefdabbc52(cx, fp.wrapping_add(73216), v237, v52, v328, v331);
									v333 = (fp as u64).wrapping_add(60416);
									v334 = (fp as u64).wrapping_add(88576);
									v335 = v333.wrapping_sub(v334);
									i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v237, v329, 4294967295u32, v335);
									v337 = (fp as u64).wrapping_add(58368);
									v338 = (fp as u64).wrapping_add(86016);
									v339 = v337.wrapping_sub(v338);
									i8bc7d036814ac328(cx, fp.wrapping_add(73216), v237, v333, v339);
									v341 = (fp as u64).wrapping_add(13568);
									core::ptr::copy((v337 as u64) as *const u8, (v341 as u64) as *mut u8, 64);
									v343 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v337 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
									v345 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v341 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
									v348 = (((v319 as u64)) as *const u32).read_unaligned();
									v349 = (((v321 as u64)) as *const u32).read_unaligned();
									v355 = v348.wrapping_add(v238.wrapping_mul(v349).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v356 = (fp as u64).wrapping_add(25600);
									v357 = (fp as u64).wrapping_add(61440);
									ic1404beefdabbc52(cx, fp.wrapping_add(57856), v237, v52, v355, v356.wrapping_sub(v357));
									v361 = (((v356.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v363 = (((v356.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v364 = bsl_w(v237, splat64(v361 as u64), v241);
									v365 = bsl_w(v237, splat64(v363 as u64), v242);
									v366 = ie2dff35391d317a7(cx, fp.wrapping_add(57856), v237, v50, v60, v238);
									if ((v64 > 16u32)) {
										v371 = (words1(ge64s(v365, v364))[first(&v237) & 7] != 0);
										if v371 {
											v374 = v365;
											v378 = (words1(ge64(sub64(v374, v364), splat64(262144u64 as u64)))[first(&v237) & 7] != 0);
											if v378 {
												'b91: {
													v381 = (fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v381 as u64) as *mut u8, 0, 12);
													(((v381 as u64)) as *mut u32).write_unaligned(1u32);
													v384 = (fp as u64).wrapping_add(29188);
													(((v384 as u64)) as *mut u32).write_unaligned(3u32);
													v386 = (fp as u64).wrapping_add(29192);
													(((v386 as u64)) as *mut u32).write_unaligned(4u32);
													v388 = (fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v388 as u64) as *mut u8, 0, 12);
													(((v388 as u64)) as *mut u32).write_unaligned(3u32);
													v391 = (fp as u64).wrapping_add(29700);
													(((v391 as u64)) as *mut u32).write_unaligned(4u32);
													v393 = (fp as u64).wrapping_add(29704);
													(((v393 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v396 = (((v319 as u64)) as *const u32).read_unaligned();
													v397 = (((v321 as u64)) as *const u32).read_unaligned();
													v403 = v396.wrapping_add(v238.wrapping_mul(v397).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v404 = (fp as u64).wrapping_add(40448);
													v405 = (fp as u64).wrapping_add(80896);
													ib2345fd8e7cc0ca6(cx, fp.wrapping_add(57856), v237, a0, v238, 0u32, v64, v403, v404.wrapping_sub(v405));
													v408 = (fp as u64).wrapping_add(32512);
													v409 = (fp as u64).wrapping_add(73216);
													i6ff2dc20f95b5930(cx, fp.wrapping_add(57856), v237, v404, 4294967295u32, v408.wrapping_sub(v409));
													v412 = (fp as u64).wrapping_add(30464);
													v413 = (fp as u64).wrapping_add(70656);
													i8bc7d036814ac328(cx, fp.wrapping_add(57856), v237, v408, v412.wrapping_sub(v413));
													v416 = (fp as u64).wrapping_add(57856);
													core::ptr::copy((v412 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
													v418 = (((v416 as u64)) as *const u32).read_unaligned();
													if ((v418 == 0u32)) {
														v437 = 0u64;
														break 'b91;
													} else {
														v430 = (fp as u64).wrapping_add(57904);
														v431 = (((v430 as u64)) as *const u64).read_unaligned();
														v432 = (fp as u64).wrapping_add(57912);
														v433 = (((v432 as u64)) as *const u64).read_unaligned();
														v435 = 8u64.wrapping_mul(v431.wrapping_add(v433));
														v437 = v435;
														break 'b91;
													}
												}
												'b105: {
													v438 = v437.wrapping_add(128u64);
													v439 = (v366 != 0u32);
													if v439 {
														v441 = i0a4a66e4fbd00dfe(cx, fp.wrapping_add(57856), v237, a0, v238, v64);
														v442 = bsl_r(v237, splat(if v441 { u32::MAX } else { 0 }), splat(if v439 { u32::MAX } else { 0 }));
														v445 = v442;
														break 'b105;
													} else {
														v445 = splat(if v439 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v302 {
														(v447, v448, v449, v450) = (v237, 0u32, splat64(v438 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v451 = (v448 > 0u32);
																if v451 {
																	v460 = bsl_r(v447, splat(if ((v366 == 0u32)) { u32::MAX } else { 0 }), splat(if v451 { u32::MAX } else { 0 }));
																	v463 = v460;
																	break 'b118;
																} else {
																	v463 = splat(if v451 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v464 = v463;
																v465 = bic_r(v447, v464);
																v466 = (v448 == 1u32);
																if v466 {
																	v469 = bsl_r(v465, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 }), splat(if v466 { u32::MAX } else { 0 }));
																	v472 = v469;
																	break 'b125;
																} else {
																	v472 = splat(if v466 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v475 = orr_r(v463, and_r(v472, v445));
																v476 = and_r(v447, v475);
																v477 = bic_r(v447, v476);
																v478 = bic_r(v477, v240);
																v479 = any(&v478);
																if v479 {
																	'b136: {
																		v482 = ((v448 as u64)).wrapping_mul(4u64);
																		v484 = (((v381.wrapping_add(v482) as u64)) as *const u32).read_unaligned();
																		if v479 {
																			v523 = v388.wrapping_add(v482);
																			v524 = (((v523 as u64)) as *const u32).read_unaligned();
																			if ((v484 < v524)) {
																				(v492, v493) = (v484, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																						v495 = (((v319 as u64)) as *const u32).read_unaligned();
																						v496 = (((v321 as u64)) as *const u32).read_unaligned();
																						v502 = v495.wrapping_add(v238.wrapping_mul(v496).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v492).wrapping_mul(128u32));
																						v503 = (fp as u64).wrapping_add(54272);
																						ib2345fd8e7cc0ca6(cx, fp.wrapping_add(57856), v478, a0, v238, v492, v64, v502, v503.wrapping_sub(v405));
																						v506 = (fp as u64).wrapping_add(46336);
																						i6ff2dc20f95b5930(cx, fp.wrapping_add(57856), v478, v503, 4294967295u32, v506.wrapping_sub(v409));
																						v509 = (fp as u64).wrapping_add(44288);
																						i8bc7d036814ac328(cx, fp.wrapping_add(57856), v478, v506, v509.wrapping_sub(v413));
																						core::ptr::copy((v509 as u64) as *const u8, (v416 as u64) as *mut u8, 64);
																						v513 = (((v416 as u64)) as *const u32).read_unaligned();
																						if ((v513 == 0u32)) {
																							v538 = 0u64;
																							break 'b146;
																						} else {
																							v531 = (fp as u64).wrapping_add(57904);
																							v532 = (((v531 as u64)) as *const u64).read_unaligned();
																							v533 = (fp as u64).wrapping_add(57912);
																							v534 = (((v533 as u64)) as *const u64).read_unaligned();
																							v536 = 8u64.wrapping_mul(v532.wrapping_add(v534));
																							v538 = v536;
																							break 'b146;
																						}
																					}
																					v540 = v493.wrapping_add(v538.wrapping_add(128u64));
																					if v479 {
																						v542 = v492.wrapping_add(1u32);
																						if v479 {
																							v545 = (((v523 as u64)) as *const u32).read_unaligned();
																							if ((v542 < v545)) {
																								(v492, v493) = (v542, v540);
																								continue 'l139;
																							} else {
																								v516 = v540;
																								break 'b136;
																							}
																						} else {
																							v516 = v540;
																							break 'b136;
																						}
																					} else {
																						v516 = v540;
																						break 'b136;
																					}
																				}
																			} else {
																				v516 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v516 = 0u64;
																			break 'b136;
																		}
																	}
																	v518 = lt64(splat64(v516 as u64), v449);
																	v519 = and_r(v478, v518);
																	v520 = bsl_w(v519, splat64(v516 as u64), v449);
																	v521 = bsl_r(v519, splat(v448 as u32), v450);
																	(v487, v488) = (v520, v521);
																	break 'b133;
																} else {
																	(v487, v488) = (v449, v450);
																	break 'b133;
																}
															}
															v489 = bic_r(v447, v240);
															v490 = any(&v489);
															if v490 {
																v551 = v448.wrapping_add(1u32);
																if v490 {
																	if ((v551 < 3u32)) {
																		(v447, v448, v449, v450) = (v489, v551, v487, v488);
																		continue 'l112;
																	} else {
																		v453 = v488;
																		break 'b113;
																	}
																} else {
																	v453 = v488;
																	break 'b113;
																}
															} else {
																v453 = v488;
																break 'b113;
															}
														}
													} else {
														v453 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v454 = bic_r(v237, v240);
												v455 = any(&v454);
												if v455 {
													core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
													v560 = (((v319 as u64)) as *const u32).read_unaligned();
													v561 = (((v321 as u64)) as *const u32).read_unaligned();
													v571 = (((v52.wrapping_add(((v560.wrapping_add(v238.wrapping_mul(v561).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v572 = (v571 != 0u32);
													v573 = clt_r(v453, splat(3u32 as u32));
													v574 = ceq_r(v453, splat(1u32 as u32));
													v580 = and_r(v573, ceq_r(and_r(and_r(v574, splat(if ((v366 != 2u32)) { u32::MAX } else { 0 })), splat(if v572 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v581 = and_r(v454, v580);
													v582 = any(&v581);
													if v582 {
														'b126: {
															v585 = (fp as u64).wrapping_add(43776);
															v588 = add64(splat64(v381 as u64), mul64(cat_w(v453, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v589 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r]) }]);
															core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
															v591 = (((v319 as u64)) as *const u32).read_unaligned();
															v592 = (((v321 as u64)) as *const u32).read_unaligned();
															v599 = (words1(add_r(splat(v591 as u32), mul_r(add_r(splat(v238.wrapping_mul(v592).wrapping_add(0u32).wrapping_mul(6u32) as u32), v589), splat(128u32 as u32))))[first(&v581) & 7] as u32);
															ic1404beefdabbc52(cx, fp.wrapping_add(73216), v581, v52, v599, v331);
															i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v581, v329, 4294967295u32, v335);
															i8bc7d036814ac328(cx, fp.wrapping_add(73216), v581, v333, v339);
															v603 = (fp as u64).wrapping_add(71168);
															core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
															v605 = (fp as u64).wrapping_add(45824);
															core::ptr::copy((v337 as u64) as *const u8, (v605 as u64) as *mut u8, 64);
															core::ptr::copy((v337 as u64) as *const u8, (v585 as u64) as *mut u8, 64);
															v608 = (fp as u64).wrapping_add(47872);
															v609 = v574;
															v610 = bic_r(v581, v609);
															v611 = any(&v610);
															if v611 {
																v614 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r]) }]);
																v615 = add_r(v614, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v317 as u64) as *mut u8, 104);
																v617 = (((v319 as u64)) as *const u32).read_unaligned();
																v618 = (((v321 as u64)) as *const u32).read_unaligned();
																v625 = (words1(add_r(splat(v617 as u32), mul_r(add_r(splat(v238.wrapping_mul(v618).wrapping_add(0u32).wrapping_mul(6u32) as u32), v615), splat(128u32 as u32))))[first(&v610) & 7] as u32);
																ic1404beefdabbc52(cx, fp.wrapping_add(73216), v610, v52, v625, v331);
																i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v610, v329, 4294967295u32, v335);
																i8bc7d036814ac328(cx, fp.wrapping_add(73216), v610, v333, v339);
																core::ptr::copy((v337 as u64) as *const u8, (v603 as u64) as *mut u8, 64);
																v630 = (fp as u64).wrapping_add(49920);
																core::ptr::copy((v337 as u64) as *const u8, (v630 as u64) as *mut u8, 64);
																v632 = bsl_w(v610, splat64(v630 as u64), splat64(v585 as u64));
																v635 = v632;
																break 'b126;
															} else {
																v635 = splat64(v585 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v635); core::ptr::copy(f[first(&v581) & 7] as *const u8, (v608 as u64) as *mut u8, 64); }
														v638 = (words1(cne_r(v453, splat(1u32 as u32)))[first(&v581) & 7] != 0);
														v639 = i690f108a04510f03(cx, fp.wrapping_add(57856), v581, v585, v608, v638);
														v640 = i690f108a04510f03(cx, fp.wrapping_add(57856), v581, v341, v341, false);
														if ((v639 < v640)) {
															core::ptr::copy((v585 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
															core::ptr::copy((v608 as u64) as *const u8, (v345 as u64) as *mut u8, 64);
															v646 = (words1(bsl_r(v610, splat(18u32 as u32), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v647 = bsl_r(v581, splat(v646 as u32), splat(0u32 as u32));
															v649 = ceq_r(v453, splat(0u32 as u32));
															v650 = bic_r(v581, v649);
															v652 = (words1(bsl_r(v650, splat(1u32 as u32), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v653 = bsl_r(v581, splat(v652 as u32), splat(0u32 as u32));
															v654 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v581.0[r]) }]);
															v655 = bsl_r(v581, v654, splat(0u32 as u32));
															v656 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v381 as u64))) as *const u32, v453.0[r], v610.0[r]) }]);
															v659 = (words1(bsl_r(v610, add_r(v656, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v581) & 7] as u32);
															v660 = bsl_r(v581, splat(v659 as u32), splat(0u32 as u32));
															(v422, v423, v424, v425, v426) = (v454, v647, v653, v655, v660);
															break 'b59;
														} else {
															(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v422, v423, v424, v425, v426) = (v454, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v422, v423, v424, v425, v426) = (v237, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v427 = any(&v422);
								if v427 {
									(((a1.wrapping_add(((v244.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v423)[last(&v422)] as u32));
									(((a1.wrapping_add(((v244.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v424)[last(&v422)] as u32));
									v671 = v244.wrapping_add(8u32);
									v672 = (words1(v425)[first(&v422) & 7] as u32);
									v673 = i2ad4302e74654df3(cx, fp.wrapping_add(57856), v422, a1, v51, v671, v343, 0u32, v238, v672, 0u32, a2);
									v675 = ceq_r(v673, R([vdupq_n_u32(0); 1]));
									v676 = and_r(v422, v675);
									v677 = orr_r(v240, v676);
									v678 = bic_r(v422, v677);
									v679 = any(&v678);
									if v679 {
										'b100: {
											v682 = cne_r(v423, splat(0u32 as u32));
											v683 = v682;
											v684 = and_r(v678, v683);
											v685 = any(&v684);
											if v685 {
												v688 = v244.wrapping_add(72u32);
												v689 = (words1(v426)[first(&v684) & 7] as u32);
												v690 = i2ad4302e74654df3(cx, fp.wrapping_add(57856), v684, a1, v51, v688, v345, 0u32, v238, v689, 0u32, a2);
												v692 = bsl_r(v684, ceq_r(v690, R([vdupq_n_u32(0); 1])), v682);
												v695 = v692;
												break 'b100;
											} else {
												v695 = v682;
												break 'b100;
											}
										}
										v696 = v695;
										v697 = and_r(v678, v696);
										v698 = orr_r(v677, v697);
										(v253, v254, v255, v256) = (v698, v239, v364, v365);
										break 'b49;
									} else {
										(v253, v254, v255, v256) = (v677, v239, v364, v365);
										break 'b49;
									}
								} else {
									(v253, v254, v255, v256) = (v240, v239, v364, v365);
									break 'b49;
								}
							} else {
								(v253, v254, v255, v256) = (v240, v239, v241, v242);
								break 'b49;
							}
						}
					}
					v257 = bic_r(v237, v253);
					v258 = any(&v257);
					if v258 {
						v700 = v238.wrapping_add(1u32);
						if v258 {
							if ((v700 < v60)) {
								(v237, v238, v239, v240, v241, v242) = (v257, v700, v254, v253, v255, v256);
								continue 'l18;
							} else {
								v247 = v253;
								break 'b19;
							}
						} else {
							v247 = v253;
							break 'b19;
						}
					} else {
						v247 = v253;
						break 'b19;
					}
				}
			} else {
				v247 = v18;
				break 'b19;
			}
		}
		v248 = bic_r(v9, v247);
		v249 = any(&v248);
		if v249 {
			if v249 {
				if v74 {
					(v710, v711, v712) = (v248, 0u32, v247);
					'l62: loop {
						'b86: {
							v714 = v151.wrapping_add(v711.wrapping_mul(200u32));
							v715 = v714.wrapping_add(8u32);
							v716 = (fp as u64).wrapping_add(57856);
							if any(&v710) { core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104); }
							v718 = (fp as u64).wrapping_add(57904);
							v719 = (((base_on(&v710, (v718 as u64)) as u64)) as *const u32).read_unaligned();
							v720 = 2u32.wrapping_mul(v711);
							v723 = v719.wrapping_add(v720.wrapping_add(0u32).wrapping_mul(128u32));
							v724 = (fp as u64).wrapping_add(68352);
							v725 = (fp as u64).wrapping_add(76800);
							v726 = v724.wrapping_sub(v725);
							ic1404beefdabbc52(cx, fp.wrapping_add(73216), v710, v52, v723, v726);
							v728 = (fp as u64).wrapping_add(60416);
							v729 = (fp as u64).wrapping_add(88576);
							v730 = v728.wrapping_sub(v729);
							i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
							v732 = (fp as u64).wrapping_add(58368);
							v733 = (fp as u64).wrapping_add(86016);
							v734 = v732.wrapping_sub(v733);
							i8bc7d036814ac328(cx, fp.wrapping_add(73216), v710, v728, v734);
							v736 = (fp as u64).wrapping_add(71168);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64); }
							v738 = (fp as u64).wrapping_add(13568);
							if any(&v710) { core::ptr::copy((v732 as u64) as *const u8, (v738 as u64) as *mut u8, 64); }
							v740 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v710, a1, v51, v715, v738, 1u32, v711, 0u32, 0u32, a2);
							if ((!v740)) {
								v747 = orr_r(v712, v710);
								v751 = v747;
								break 'b86;
							} else {
								v749 = any(&v710);
								if v749 {
									v755 = v714.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
									v757 = (((v718 as u64)) as *const u32).read_unaligned();
									ic1404beefdabbc52(cx, fp.wrapping_add(73216), v710, v52, v757.wrapping_add(v720.wrapping_add(1u32).wrapping_mul(128u32)), v726);
									i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
									i8bc7d036814ac328(cx, fp.wrapping_add(73216), v710, v728, v734);
									core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
									v765 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v732 as u64) as *const u8, (v765 as u64) as *mut u8, 64);
									v767 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v710, a1, v51, v755, v765, 1u32, v711, 1u32, 0u32, a2);
									if ((!v767)) {
										v771 = orr_r(v712, v710);
										v751 = v771;
										break 'b86;
									} else {
										if v749 {
											v774 = v714.wrapping_add(136u32);
											v776 = v60.wrapping_add(v66).wrapping_add(v711);
											core::ptr::copy((v51 as u64) as *const u8, (v716 as u64) as *mut u8, 104);
											v778 = (fp as u64).wrapping_add(57896);
											v779 = (((v778 as u64)) as *const u32).read_unaligned();
											v780 = (fp as u64).wrapping_add(57952);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											ic1404beefdabbc52(cx, fp.wrapping_add(73216), v710, v52, v779.wrapping_add(v776.wrapping_mul(v781).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)), v726);
											i6ff2dc20f95b5930(cx, fp.wrapping_add(73216), v710, v724, 4294967295u32, v730);
											i8bc7d036814ac328(cx, fp.wrapping_add(73216), v710, v728, v734);
											core::ptr::copy((v732 as u64) as *const u8, (v736 as u64) as *mut u8, 64);
											v792 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v732 as u64) as *const u8, (v792 as u64) as *mut u8, 64);
											v794 = ib6ae236d43957a12(cx, fp.wrapping_add(57856), v710, a1, v51, v774, v792, 0u32, v776, 0u32, 0u32, a2);
											if ((!v794)) {
												v798 = orr_r(v712, v710);
												v751 = v798;
												break 'b86;
											} else {
												v751 = v712;
												break 'b86;
											}
										} else {
											v751 = v712;
											break 'b86;
										}
									}
								} else {
									v751 = v712;
									break 'b86;
								}
							}
						}
						v752 = bic_r(v710, v751);
						v753 = any(&v752);
						if v753 {
							v801 = v711.wrapping_add(1u32);
							if v753 {
								if ((v801 < v56)) {
									(v710, v711, v712) = (v752, v801, v751);
									continue 'l62;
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

/// `sort_items`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i96348c3230af5f4b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i8cdd93588a3d5a8b(cx, fp.wrapping_add(9728), v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

