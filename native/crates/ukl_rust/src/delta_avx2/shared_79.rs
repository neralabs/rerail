//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9c5412a81db7d09(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v123: R<1>;
	let mut v145: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v147: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v148: u32;
	let mut v167: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v195: R<1>;
	let mut v198: R<2>;
	let mut v199: u32;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(208384);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(191488), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(191488), v7, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(191488), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v74 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v130 = i3da52405010071fc(cx, fp.wrapping_add(191488), v7, v56, v129);
			v132 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v133 = i3da52405010071fc(cx, fp.wrapping_add(191488), v7, v56, v132);
			v134 = (((v126 as u64)) as *const u64).read_unaligned();
			v135 = (v134 as u32);
			v136 = fla((fp as u64).wrapping_add(22016), 5200);
			v137 = i27b736c2ce422903(cx, fp.wrapping_add(191488), v7, splat64(v56 as u64), v135, v136);
			v139 = (((v130.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v140 = (v139 as u32);
			(v142, v143, v144) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v145 = any(&v142);
					if v145 {
						v151 = clt_r(v143, splat(v140 as u32));
						v152 = and_r(v142, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v143));
							v160 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v152, v157), 1);
							v161 = (words1(v137)[first(&v152) & 7] as u32);
							v162 = i98f538a69be51a29(cx, fp.wrapping_add(191488), v152, v136, v161, v160, 0u64, splat(0u32 as u32), (0i64 as i32));
							v164 = bsl_r(v152, add_r(v144, v162), v144);
							if v153 {
								v167 = add_r(v143, splat(a31 as u32));
								(v142, v143, v144) = (v152, v167, v164);
								continue 'l14;
							} else {
								v147 = v164;
								break 'b19;
							}
						} else {
							v147 = v144;
							break 'b19;
						}
					} else {
						v147 = v144;
						break 'b19;
					}
				}
				'b24: {
					v148 = i8e40625a592b06d0(cx, fp.wrapping_add(191488), v7, v147, a30, a31, a27);
					if v87 {
						v170 = a28.wrapping_add(0u64);
						v171 = i09417a667a5ff2c7(cx, fp.wrapping_add(191488), v86, v133, v148);
						(((v170 as u64)) as *mut u32).write_unaligned(v171);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v177 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v177 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v140)) {
						(v183, v184) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v185 = add_r(splat(v183 as u32), a30);
								v187 = clt_r(v185, splat(v140 as u32));
								v188 = and_r(v7, v187);
								v189 = bic_r(v7, v187);
								v190 = any(&v188);
								if v190 {
									v195 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v198 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v188, v195), 1);
									v199 = (words1(v137)[first(&v188) & 7] as u32);
									v200 = i98f538a69be51a29(cx, fp.wrapping_add(191488), v188, v136, v199, v198, 0u64, splat(0u32 as u32), (0i64 as i32));
									v203 = v200;
									break 'b32;
								} else {
									v203 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v204 = bsl_r(v189, splat(0u32 as u32), v203);
								v205 = (fp as u64).wrapping_add(190464);
								v206 = (fp as u64).wrapping_add(194560);
								icabe9f72f5ce9c33(cx, fp.wrapping_add(191488), v7, v204, a30, a31, a27, v205.wrapping_sub(v206));
								v210 = cne_r(v204, splat(0u32 as u32));
								v211 = and_r(v7, v210);
								v212 = any(&v211);
								if v212 {
									v215 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v185));
									v218 = ld_u64((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v211, v215), 1);
									v219 = add_r(splat(v177 as u32), v184);
									v220 = fla((fp as u64).wrapping_add(190464), 8);
									v221 = ld_u32(((fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v219, v221);
									v223 = (fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words1(v137)[first(&v211) & 7] as u32);
									v227 = i98f538a69be51a29(cx, fp.wrapping_add(191488), v211, v136, v226, v218, v133, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v184, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v183.wrapping_add(a31);
								if v233 {
									if ((v235 < v140)) {
										(v183, v184) = (v235, v232);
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
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9ca6ba3cf6d6e78(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
						v71 = orr_r(v66, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }])))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))) }]));
					v92 = orr_r(v87, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
					v97 = orr_r(v92, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(R([{ let r = 0usize; vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))) }]), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))) }]));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R([{ let r = 0usize; vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32))) }])))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `wn_gfind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie9ea12af6cd7fd3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v37: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v4 = k;
		v14 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v16 = (!((v14 != 0u64)));
		if v16 {
			v23 = splat(if v16 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
			v21 = cgt_r(a4, splat(v20 as u32));
			v23 = v21;
			break 'b3;
		}
	}
	'b6: {
		v24 = v23;
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			v29 = fla((fp as u64).wrapping_add(1280), 4);
			v37 = (fp as u64).wrapping_add(1280);
			v30 = i600f07904fde7ddd(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), splat64(a1 as u64), a2, a4, false, splat64((0i64 as i64) as u64), v37);
			v31 = i09e03b97c92a7908(cx, fp.wrapping_add(6656), v26, splat64(a0 as u64), 0u32, a3, v37, v30);
			v32 = bsl_r(v26, v31, splat(4294967295u32 as u32));
			v35 = v32;
			break 'b6;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v35;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea2c393bacd332ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i1ddd7e17f316535b(cx, fp.wrapping_add(2048), v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `po_kf`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea6849204a04fbef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v0: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = (fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(15360), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), [(v41.wrapping_add(0u64) as u64); 8], &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `wave_head_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea8ed88d7a3bac3c(cx: Cx) {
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
	i6e5449404bb13260(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_passes_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieab176a347f9755a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = icea87bda31668911(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieac98bca97f27fe0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `plan_order_patterns`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb0c916931257fba(cx: Cx) {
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
	ifc6672cfc7f5b7da(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb127bdd745d449c(cx: Cx) {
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
	ib29808f0a03b6dd3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb4b067fc498f89b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = ia19822c13d985bf6(cx, fp.wrapping_add(18432), v0, v18);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(24u64 as u64)), v28);
				v36 = R([{ let r = 0usize; vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = i9454ca8058c30ca2(cx, fp.wrapping_add(18432), v28, a3, 1u32, 64u32, 64u32);
						v45 = i2b73013bfe3368e7(cx, fp.wrapping_add(18432), v28, a3, 1u32, mul_r(splat(8u32 as u32), v40), 64u32);
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i12d48645c2592f78(cx, fp.wrapping_add(18432), v52, a1, v43, v45, v40, 8u32);
							v66 = lda_u64(v17, v52);
							v67 = ia4e0d2f3ca153a14(cx, fp.wrapping_add(18432), v52, v66, splat(v22 as u32));
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
						continue 'l1;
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

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb5c2b8ec19a7603(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v158: R<1>;
	let mut v169: bool;
	let mut v161: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	v5 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(77312);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(60416), v5, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v5) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(60416), v5, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(60416), v5, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v5, v101);
			v103 = bic_r(v5, v102);
			v104 = any(&v103);
			if v104 {
				v110 = ie356d700214043d6(cx, fp.wrapping_add(60416), v103, v79, 11u32, cat_w(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), add_r(v94, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v112 = ceq_r(v110, R([vdupq_n_u32(0); 1]));
				v113 = and_r(v103, v112);
				v114 = orr_r(v102, v113);
				v115 = bic_r(v103, v114);
				v116 = any(&v115);
				if v116 {
					'b15: {
						v119 = (fp as u64).wrapping_add(19968);
						v120 = (fp as u64).wrapping_add(75264);
						i0c73697db03e7cb2(cx, fp.wrapping_add(60416), v115, v53, v71, v119.wrapping_sub(v120));
						v123 = fla((fp as u64).wrapping_add(19968), 216);
						v124 = (l64(v123)[first(&v115) & 7] as u64);
						core::ptr::copy((v124 as u64) as *const u8, (v119 as u64) as *mut u8, 216);
						v127 = (((v119.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v129 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v130 = i3da52405010071fc(cx, fp.wrapping_add(60416), v115, v53, v129);
						v131 = id70cd83986d25e6a(cx, fp.wrapping_add(60416), v115, v119, v94);
						v133 = cne_r(v131, splat(4294967295u32 as u32));
						v134 = and_r(v115, v133);
						v135 = any(&v134);
						if v135 {
							v138 = ia3704515e25cf298(cx, fp.wrapping_add(60416), v134, v119, v127, v94, 0u32);
							v139 = ia3704515e25cf298(cx, fp.wrapping_add(60416), v134, v119, v127, v94, 1u32);
							v140 = fla((fp as u64).wrapping_add(34816), 384);
							v141 = (fp as u64).wrapping_add(60416);
							core::ptr::copy((v119 as u64) as *const u8, (v141 as u64) as *mut u8, 216);
							v143 = (fp as u64).wrapping_add(60596);
							v144 = (((v143 as u64)) as *const u32).read_unaligned();
							v145 = fla((fp as u64).wrapping_add(67840), 384);
							v146 = (fp as u64).wrapping_add(67840);
							v147 = (fp as u64).wrapping_add(124416);
							i5141742507aeb56d(cx, fp.wrapping_add(92672), v134, v141, v144, 0u32, v138, 1u32, v139, v146.wrapping_sub(v147));
							v150 = fla((fp as u64).wrapping_add(80384), 4);
							v152 = fla((fp as u64).wrapping_add(47104), 4);
							cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(67840), &v134, 384);
							v155 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(60416), v134, v140);
							(v166, v167, v168) = (v134, v155, splat(0u32 as u32));
							'l14: loop {
								v169 = any(&v166);
								if v169 {
									v172 = cne_r(v167, splat(4294967295u32 as u32));
									v173 = and_r(v166, v172);
									v174 = any(&v173);
									if v174 {
										v177 = i4662ff07e60e3e6a(cx, fp.wrapping_add(60416), v173, v119, v130, v167);
										v178 = v177;
										v179 = bic_r(v173, v178);
										v182 = bsl_r(v173, add_r(v168, bsl_r(v179, splat(0u32 as u32), splat(1u32 as u32))), v168);
										v183 = bic_r(v173, v114);
										v184 = any(&v183);
										if v184 {
											v187 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(60416), v183, v140);
											(v166, v167, v168) = (v183, v187, v182);
											continue 'l14;
										} else {
											v158 = v182;
											break 'b15;
										}
									} else {
										v158 = v168;
										break 'b15;
									}
								} else {
									v158 = v168;
									break 'b15;
								}
							}
						} else {
							v158 = splat(0u32 as u32);
							break 'b15;
						}
					}
					v161 = add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v94)), splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v161, 1, v115, v158);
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

/// `consolidate_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb734f43f1611696(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v56: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(55296);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(35328), v2, a0, a1, a2, true, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i3da52405010071fc(cx, fp.wrapping_add(35328), v2, a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(38400);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(35328), v2, v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(35328), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v26 = (((v24 as u64)) as *const u64).read_unaligned();
		v28 = (((v26.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(25600);
			v33 = (fp as u64).wrapping_add(60416);
			i198dfdc27c6e68f2(cx, fp.wrapping_add(35328), v2, v9, v23, v32.wrapping_sub(v33));
			v36 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v32 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v38 = (fp as u64).wrapping_add(35340);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			v40 = (fp as u64).wrapping_add(35352);
			v41 = (((v40 as u64)) as *const u32).read_unaligned();
			v42 = v39.wrapping_mul(v41);
			v43 = (fp as u64).wrapping_add(35344);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (fp as u64).wrapping_add(35356);
			v46 = (((v45 as u64)) as *const u32).read_unaligned();
			v48 = v42.wrapping_add(v44.wrapping_mul(v46));
			v49 = (fp as u64).wrapping_add(35348);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(35360);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v50.wrapping_mul(v52));
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `st_grouped`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba789170b9cdd3d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			v20 = R([{ let r = 0usize; vshlq_u32(and_r(v18, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))) }]);
			v23 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v0);
			v24 = ceq_r(v23, splat(6u32 as u32));
			v25 = ceq_r(v20, splat(1u32 as u32));
			v28 = and_r(v24, orr_r(v25, ceq_r(v20, splat(2u32 as u32))));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i73febd2a303ef46e(cx, fp.wrapping_add(0), v0, v9, a1);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `consolidate_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba900b2eaf22d9b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(47616);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(27648), v3, a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(27648), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(30720);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(27648), v3, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(27648), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v38 = (((v29 as u64)) as *const u64).read_unaligned();
				v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (((v26.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v42 < v40)) {
					v49 = v40;
					break 'b6;
				} else {
					v49 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v50 = (fp as u64).wrapping_add(25600);
				v51 = (fp as u64).wrapping_add(37376);
				i12390aa907de7a8b(cx, fp.wrapping_add(27648), v3, v12, v50.wrapping_sub(v51));
				v54 = (((v50 as u64)) as *const u32).read_unaligned();
				v55 = (fp as u64).wrapping_add(26368);
				i12390aa907de7a8b(cx, fp.wrapping_add(27648), v3, v12, v55.wrapping_sub(v51));
				v59 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v60 = v54.wrapping_add(v59);
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v62 = (((v29 as u64)) as *const u64).read_unaligned();
				v64 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v65 = v60.wrapping_mul(v64);
				v67 = (((v26.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v67 < v65)) {
					v72 = v65;
					break 'b9;
				} else {
					v72 = 0u32;
					break 'b9;
				}
			}
			v73 = v49.wrapping_add(v72);
			v45 = v73;
			break 'b3;
		}
	}
	return v45;
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebb68edda60b0b3b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v22: R<1>;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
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
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u32;
	let mut v143: R<1>;
	let mut v148: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v166: u32;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v192: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v175: bool;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v224: u32;
	let mut v226: u32;
	let mut v227: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v211: bool;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v261: u32;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v189: R<1>;
	let mut v213: R<1>;
	let mut v215: u32;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v247: bool;
	let mut v271: u32;
	let mut v272: R<1>;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v290: u32;
	let mut v291: R<1>;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v300: u32;
	let mut v249: R<1>;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v304: u32;
	let mut v305: u64;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v313: R<1>;
	let mut v324: u32;
	let mut v331: R<1>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v358: R<1>;
	let mut v350: u32;
	v22 = k;
	v64 = 0u32;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(40448);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(23552), v22, v73.wrapping_sub(v74));
	v77 = fla((fp as u64).wrapping_add(7936), 176);
	v78 = (l64(v77)[first(&v22) & 7] as u64);
	core::ptr::copy((v78 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v80 = i1589d6829c219f01(cx, fp.wrapping_add(23552), v22, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v84 = i31c96e1c255d59d3(cx, fp.wrapping_add(23552), v22, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v71) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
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
			v114 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v119 = (((v98.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v114, splat(v119 as u32));
			v122 = and_r(v22, v121);
			v123 = bic_r(v22, v122);
			v124 = any(&v123);
			if v124 {
				'b32: {
					v127 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v128 = i3da52405010071fc(cx, fp.wrapping_add(23552), v123, v73, v127);
					v130 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(23552), v123, v73, v130);
					v133 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i3da52405010071fc(cx, fp.wrapping_add(23552), v123, v73, v133);
					v136 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v137 = v134.wrapping_add(324u64);
					v138 = (((v137 as u64)) as *const u32).read_unaligned();
					v139 = (((v137 as u64)) as *const u32).read_unaligned();
					v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), v114), splat(0u32 as u32))));
					if ((v136 == 0u32)) {
						'b16: {
							v148 = (((v128.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
							v150 = (((v128.wrapping_add(592u64) as u64)) as *const u32).read_unaligned();
							v151 = v148.wrapping_add(v150);
							v152 = { let w0 = words1(v114); let w1 = words1(splat(v151 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
							v154 = clt_r(v152, splat(v148 as u32));
							v155 = and_r(v123, v154);
							v156 = bic_r(v123, v154);
							v157 = any(&v155);
							if v157 {
								v166 = (((v128.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v168 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v152));
								v171 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v155, v168), 1);
								v174 = v171;
								break 'b16;
							} else {
								v174 = splat(v64 as u32);
								break 'b16;
							}
						}
						'b28: {
							v175 = any(&v156);
							if v175 {
								v177 = sub_r(v152, splat(v148 as u32));
								v179 = (((v128.wrapping_add(596u64) as u64)) as *const u32).read_unaligned();
								v181 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v177));
								v184 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v156, v181), 1);
								v185 = bsl_r(v156, v184, v174);
								v188 = v185;
								break 'b28;
							} else {
								v188 = v174;
								break 'b28;
							}
						}
						v189 = { let w0 = words1(v114); let w1 = words1(splat(v151 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
						(v161, v162, v163) = (v188, v189, splat(0u32 as u32));
						break 'b32;
					} else {
						if ((v136 == 1u32)) {
							'b23: {
								v192 = (((v128.wrapping_add(544u64) as u64)) as *const u32).read_unaligned();
								v194 = clt_r(v114, splat(v192 as u32));
								v195 = and_r(v123, v194);
								v196 = bic_r(v123, v194);
								v197 = any(&v195);
								if v197 {
									v202 = (((v128.wrapping_add(548u64) as u64)) as *const u32).read_unaligned();
									v204 = add_r(splat(v202 as u32), mul_r(splat(4u32 as u32), v114));
									v207 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v195, v204), 1);
									v210 = v207;
									break 'b23;
								} else {
									v210 = splat(v64 as u32);
									break 'b23;
								}
							}
							v211 = any(&v196);
							if v211 {
								v213 = sub_r(v114, splat(v192 as u32));
								v215 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
								v217 = add_r(splat(v215 as u32), mul_r(splat(4u32 as u32), v213));
								v220 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v196, v217), 1);
								v221 = bsl_r(v196, v220, v210);
								(v161, v162, v163) = (v221, splat(0u32 as u32), splat(0u32 as u32));
								break 'b32;
							} else {
								(v161, v162, v163) = (v210, splat(0u32 as u32), splat(0u32 as u32));
								break 'b32;
							}
						} else {
							if ((v136 == 2u32)) {
								'b31: {
									v224 = i9cb0e0f2447fc4be(cx, fp.wrapping_add(23552), v123, v128, v131);
									v226 = (((v128.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
									v227 = v226.wrapping_sub(v224);
									v229 = clt_r(v114, splat(v227 as u32));
									v230 = and_r(v123, v229);
									v231 = bic_r(v123, v229);
									v232 = any(&v230);
									if v232 {
										v236 = add_r(splat(v224 as u32), v114);
										v238 = (((v128.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
										v240 = add_r(splat(v238 as u32), mul_r(splat(4u32 as u32), v236));
										v243 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v230, v240), 1);
										v246 = v243;
										break 'b31;
									} else {
										v246 = splat(v64 as u32);
										break 'b31;
									}
								}
								v247 = any(&v231);
								if v247 {
									v249 = sub_r(v114, splat(v227 as u32));
									v251 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
									v253 = add_r(splat(v251 as u32), mul_r(splat(4u32 as u32), v249));
									v256 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v231, v253), 1);
									v257 = bsl_r(v231, v256, v246);
									(v161, v162, v163) = (v257, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								} else {
									(v161, v162, v163) = (v246, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								}
							} else {
								if ((v136 == 6u32)) {
									v261 = (((v128.wrapping_add(580u64) as u64)) as *const u32).read_unaligned();
									v263 = add_r(splat(v261 as u32), mul_r(splat(4u32 as u32), v114));
									v266 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v263), 1);
									(v161, v162, v163) = (v266, splat(0u32 as u32), splat(0u32 as u32));
									break 'b32;
								} else {
									if ((v136 == 5u32)) {
										v271 = (((v128.wrapping_add(600u64) as u64)) as *const u32).read_unaligned();
										v272 = { let w0 = words1(v114); let w1 = words1(splat(v271 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
										v274 = (((v128.wrapping_add(604u64) as u64)) as *const u32).read_unaligned();
										v276 = add_r(splat(v274 as u32), mul_r(splat(4u32 as u32), v272));
										v279 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v276), 1);
										v280 = { let w0 = words1(v114); let w1 = words1(splat(v271 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
										v284 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v280), splat(1u32 as u32))));
										v287 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v123, v284), 1);
										(v161, v162, v163) = (v279, v280, v287);
										break 'b32;
									} else {
										'b44: {
											v290 = (((v128.wrapping_add(560u64) as u64)) as *const u32).read_unaligned();
											v291 = { let w0 = words1(v114); let w1 = words1(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
											v293 = (((v128.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
											v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v291));
											v298 = ldg_u32_o((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v123, v295), 1);
											v300 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
											if ((v300 != 0u32)) {
												v304 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
												v305 = i3da52405010071fc(cx, fp.wrapping_add(23552), v123, v73, v304);
												v308 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), ({ let w0 = words1(v114); let w1 = words1(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) })));
												v311 = ldg_u32_o((0u64.wrapping_add((v305 as u64))) as *const u8, ix_on(v123, v308), 1);
												v315 = v311;
												break 'b44;
											} else {
												v313 = { let w0 = words1(v114); let w1 = words1(splat(v290 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v123); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
												v315 = v313;
												break 'b44;
											}
										}
										v319 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v315), splat(1u32 as u32))));
										v322 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v123, v319), 1);
										(v161, v162, v163) = (v298, v315, v322);
										break 'b32;
									}
								}
							}
						}
					}
				}
				'b43: {
					if v124 {
						if ((0u32 < v138)) {
							v324 = 0u32;
							'l45: loop {
								v325 = 4u32.wrapping_mul(v324);
								v326 = add_r(v143, splat(v325 as u32));
								{ let i = words1(v326); stj_u32(v123, splat(0u32 as u32), |j| ((0u64.wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v124 {
									v350 = v324.wrapping_add(1u32);
									if v124 {
										if ((v350 < v138)) {
											v324 = v350;
											continue 'l45;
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
					} else {
						break 'b43;
					}
				}
				v331 = add_r(v143, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v331, 1, v123, v161);
				v335 = add_r(v143, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v335, 1, v123, v162);
				v339 = add_r(v143, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v339, 1, v123, splat(1u32 as u32));
				if ((v138 > 4u32)) {
					v358 = add_r(v143, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v134 as u64))) as *mut u8, v358, 1, v123, v163);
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

/// `wn_relayout`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebc5457f1d34216f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) {
	let mut v8: R<1>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: bool;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v71: u64;
	let mut v72: R<1>;
	let mut v76: u64;
	let mut v80: u64;
	let mut v84: u64;
	let mut v85: R<1>;
	let mut v89: u64;
	let mut v93: u64;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v145: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v146: bool;
	let mut v141: u32;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v164: u32;
	let mut v168: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v183: u32;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v191: u32;
	let mut v194: bool;
	let mut v486: R<1>;
	let mut v201: bool;
	let mut v198: bool;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v360: u64;
	let mut v361: u32;
	let mut v337: u32;
	let mut v207: bool;
	let mut v348: u32;
	let mut v340: u32;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v460: R<1>;
	let mut v461: u32;
	let mut v241: R<2>;
	let mut v243: u64;
	let mut v493: u64;
	let mut v244: R<2>;
	let mut v209: u32;
	let mut v210: R<1>;
	let mut v214: u32;
	let mut v215: R<2>;
	let mut v491: u64;
	let mut v216: R<1>;
	let mut v217: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v224: u32;
	let mut v228: u32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v462: bool;
	let mut v248: u32;
	let mut v253: i64;
	let mut v256: i64;
	let mut v262: u32;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v269: u32;
	let mut v275: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v282: u32;
	let mut v286: u32;
	let mut v287: u32;
	let mut v288: u32;
	let mut v449: u32;
	let mut v374: bool;
	let mut v472: u32;
	let mut v475: u64;
	let mut v479: u64;
	let mut v259: u32;
	let mut v292: u32;
	let mut v452: u32;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v483: u32;
	let mut v300: u32;
	let mut v313: R<1>;
	let mut v317: u32;
	let mut v320: u32;
	let mut v417: R<2>;
	let mut v419: u64;
	let mut v496: u64;
	let mut v420: R<2>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v494: u64;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v389: R<1>;
	let mut v390: u32;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v402: R<2>;
	let mut v407: u32;
	let mut v302: R<1>;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v306: R<2>;
	let mut v310: i64;
	let mut v424: u32;
	let mut v429: i64;
	let mut v443: R<2>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v440: i64;
	let mut v441: R<2>;
	let mut v329: u32;
	let mut v446: u32;
	'b3: {
		v8 = k;
		v32 = a0.wrapping_add(352u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v34 = (v33 != 0u64);
		v35 = (((v32 as u64)) as *const u64).read_unaligned();
		if ((v35 != 0u64)) {
			v38 = (((v32 as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(7u32);
			v42 = (v40 & ((!7u32)));
			v45 = v42;
			break 'b3;
		} else {
			v45 = 0u32;
			break 'b3;
		}
	}
	v46 = 384u32.wrapping_add(v45);
	v47 = lda_u32(a1, v8);
	v50 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), v47)), splat(48u32 as u32));
	v51 = lda_u32(a1, v8);
	v55 = add_r(add_r(splat(8u32 as u32), mul_r(splat(8u32 as u32), add_r(v51, splat(1u32 as u32)))), splat(8u32 as u32));
	v56 = add64(a1, splat64(4u64 as u64));
	v57 = lda_u32(v56, v8);
	v59 = add_r(splat(64u32 as u32), mul_r(v57, v50));
	v60 = add64(a1, splat64(8u64 as u64));
	v61 = lda_u32(v60, v8);
	v63 = add_r(v59, mul_r(v61, v55));
	v66 = a0.wrapping_add(((v46.wrapping_add(0u32) as u64)));
	v67 = lda_u32(a1, v8);
	(((v66 as u64)) as *mut u32).write_unaligned((words1(v67)[last(&v8)] as u32));
	v71 = a0.wrapping_add(((v46.wrapping_add(4u32) as u64)));
	v72 = lda_u32(v56, v8);
	(((v71 as u64)) as *mut u32).write_unaligned((words1(v72)[last(&v8)] as u32));
	v76 = a0.wrapping_add(((v46.wrapping_add(8u32) as u64)));
	(((v76 as u64)) as *mut u32).write_unaligned(0u32);
	v80 = a0.wrapping_add(((v46.wrapping_add(12u32) as u64)));
	(((v80 as u64)) as *mut u32).write_unaligned(0u32);
	v84 = a0.wrapping_add(((v46.wrapping_add(16u32) as u64)));
	v85 = lda_u32(v60, v8);
	(((v84 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v8)] as u32));
	v89 = a0.wrapping_add(((v46.wrapping_add(20u32) as u64)));
	(((v89 as u64)) as *mut u32).write_unaligned(0u32);
	v93 = a0.wrapping_add(((v46.wrapping_add(24u32) as u64)));
	(((v93 as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(((v46.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(64u32);
	(((a0.wrapping_add(((v46.wrapping_add(32u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v8)] as u32));
	(((a0.wrapping_add(((v46.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v8)] as u32));
	v109 = a0.wrapping_add(((v46.wrapping_add(40u32) as u64)));
	v111 = lda_u32(add64(a1, splat64(12u64 as u64)), v8);
	(((v109 as u64)) as *mut u32).write_unaligned((words1(v111)[last(&v8)] as u32));
	v115 = a0.wrapping_add(((v46.wrapping_add(44u32) as u64)));
	(((v115 as u64)) as *mut u32).write_unaligned(0u32);
	v119 = a0.wrapping_add(((v46.wrapping_add(48u32) as u64)));
	(((v119 as u64)) as *mut u32).write_unaligned(0u32);
	(v122, v123) = (v8, 0u32);
	'l4: loop {
		'b9: {
			v124 = any(&v122);
			if v124 {
				v126 = lda_u32(v56, v122);
				v128 = clt_r(splat(v123 as u32), v126);
				v129 = and_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					v133 = v46.wrapping_add(64u32);
					v135 = add_r(splat(v133 as u32), mul_r(splat(v123 as u32), v50));
					{ let i = words1(v135); stj_u32(v129, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v130 {
						v141 = v123.wrapping_add(1u32);
						(v122, v123) = (v129, v141);
						continue 'l4;
					} else {
						(v144, v145) = (v8, 0u32);
						break 'b9;
					}
				} else {
					(v144, v145) = (v8, 0u32);
					break 'b9;
				}
			} else {
				(v144, v145) = (v8, 0u32);
				break 'b9;
			}
		}
		'l9: loop {
			'b16: {
				v146 = any(&v144);
				if v146 {
					v149 = lda_u32(v60, v144);
					v151 = clt_r(splat(v145 as u32), v149);
					v152 = and_r(v144, v151);
					v153 = any(&v152);
					if v153 {
						v156 = add_r(splat(v46 as u32), v59);
						v158 = add_r(v156, mul_r(splat(v145 as u32), v55));
						{ let i = words1(v158); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v153 {
							v164 = v145.wrapping_add(1u32);
							(v144, v145) = (v152, v164);
							continue 'l9;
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
			'b23: {
				if v34 {
					'b25: {
						v168 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
						v169 = 8u32.wrapping_mul(v168);
						v171 = 8u32.wrapping_add(v169).wrapping_add(48u32);
						v173 = 8u32.wrapping_mul(v168.wrapping_add(1u32));
						v175 = 8u32.wrapping_add(v173).wrapping_add(8u32);
						v176 = a0.wrapping_add(388u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						if ((0u32 < v177)) {
							v183 = 0u32;
							'l24: loop {
								'b32: {
									v185 = (((a0.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
									v186 = 384u32.wrapping_add(v185);
									v188 = v186.wrapping_add(v183.wrapping_mul(v171));
									v191 = (((a0.wrapping_add(((v188 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v191 != 1u32)) {
										break 'b32;
									} else {
										v201 = any(&v8);
										if v201 {
											(v205, v206) = (v8, 0u32);
											'l39: loop {
												'b54: {
													v207 = any(&v205);
													if v207 {
														v234 = lda_u32(a1, v205);
														v236 = clt_r(splat(v206 as u32), v234);
														v237 = and_r(v205, v236);
														v238 = any(&v237);
														if v238 {
															'b67: {
																v241 = fla((fp as u64).wrapping_add(3328), 4);
																v243 = ((v206 as u64)).wrapping_mul(8u64);
																v493 = v243.wrapping_shl(5u64 as u32);
																v244 = add64(v241, splat64(v493 as u64));
																if ((v206 < v168)) {
																	v248 = v188.wrapping_add(8u32);
																	v253 = (((a0.wrapping_add(((v248.wrapping_add(8u32.wrapping_mul(v206)) as u64))) as u64)) as *const i64).read_unaligned();
																	v256 = v253;
																	break 'b67;
																} else {
																	v256 = (0i64 as i64);
																	break 'b67;
																}
															}
															{ let v: R<2> = splat64(v256 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v237, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v237, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v493 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
															if v238 {
																v259 = v206.wrapping_add(1u32);
																(v205, v206) = (v237, v259);
																continue 'l39;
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
												'b69: {
													v209 = v46.wrapping_add(64u32);
													v210 = lda_u32(v56, v8);
													v214 = (((a0.wrapping_add(((v188.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v215 = fla((fp as u64).wrapping_add(3328), 4);
													v491 = (fp as u64).wrapping_add(3328);
													v216 = lda_u32(a1, v8);
													v217 = (words1(v210)[first(&v8) & 7] as u32);
													v218 = (words1(v50)[first(&v8) & 7] as u32);
													v219 = (words1(v216)[first(&v8) & 7] as u32);
													v220 = i2529785e6e7a4497(cx, fp.wrapping_add(10752), v8, a0, v209, v217, v218, v214, v491, v219);
													v221 = (((v76 as u64)) as *const u32).read_unaligned();
													(((v76 as u64)) as *mut u32).write_unaligned(v221.wrapping_add(1u32));
													v224 = (((v80 as u64)) as *const u32).read_unaligned();
													(((v80 as u64)) as *mut u32).write_unaligned(v224.wrapping_add(1u32));
													v228 = v188.wrapping_add(8u32).wrapping_add(v169);
													v229 = add_r(v220, splat(8u32 as u32));
													v230 = lda_u32(a1, v8);
													v232 = add_r(v229, mul_r(splat(8u32 as u32), v230));
													if v201 {
														v262 = 0u32;
														'l68: loop {
															v263 = add_r(v232, splat(v262 as u32));
															v265 = add64(splat64(a0 as u64), cat_w(v263, R([vdupq_n_u32(0); 1])));
															v269 = (((a0.wrapping_add(((v228.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
															{ let i = words1(v263); stj_u32(v8, splat(v269 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															if v201 {
																v292 = v262.wrapping_add(4u32);
																if v201 {
																	if ((v292 < 48u32)) {
																		v262 = v292;
																		continue 'l68;
																	} else {
																		break 'b69;
																	}
																} else {
																	break 'b69;
																}
															} else {
																break 'b69;
															}
														}
													} else {
														break 'b69;
													}
												}
												'b91: {
													v275 = (((a0.wrapping_add(((v228.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
													v279 = (((a0.wrapping_add(((v228.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
													v281 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
													v282 = 384u32.wrapping_add(v281);
													v286 = (((a0.wrapping_add(((v228.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v287 = v282.wrapping_add(v286);
													v288 = (((v115 as u64)) as *const u32).read_unaligned();
													if v201 {
														if ((0u32 < v279)) {
															v300 = 0u32;
															'l99: loop {
																v302 = add_r(add_r(splat(v46 as u32), v63), splat(v288 as u32));
																v303 = 8u32.wrapping_mul(v300);
																v304 = add_r(v302, splat(v303 as u32));
																v306 = add64(splat64(a0 as u64), cat_w(v304, R([vdupq_n_u32(0); 1])));
																v310 = (((a0.wrapping_add(((v287.wrapping_add(v303) as u64))) as u64)) as *const i64).read_unaligned();
																{ let i = words1(v304); stj_u64(v8, splat64(v310 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v201 {
																	v329 = v300.wrapping_add(1u32);
																	if v201 {
																		if ((v329 < v279)) {
																			v300 = v329;
																			continue 'l99;
																		} else {
																			break 'b91;
																		}
																	} else {
																		break 'b91;
																	}
																} else {
																	break 'b91;
																}
															}
														} else {
															break 'b91;
														}
													} else {
														break 'b91;
													}
												}
												v313 = add_r(v232, splat(12u32 as u32));
												{ let i = words1(v313); stj_u32(v8, splat(v288 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v317 = 8u32.wrapping_mul(v275);
												(((v115 as u64)) as *mut u32).write_unaligned(v288.wrapping_add(v317));
												v320 = (((v119 as u64)) as *const u32).read_unaligned();
												(((v119 as u64)) as *mut u32).write_unaligned(v320.wrapping_add(v317));
												break 'b32;
											}
										} else {
											break 'b32;
										}
									}
								}
								v198 = any(&v8);
								if v198 {
									v337 = v183.wrapping_add(1u32);
									if v198 {
										v340 = (((v176 as u64)) as *const u32).read_unaligned();
										if ((v337 < v340)) {
											v183 = v337;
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
					v194 = any(&v8);
					if v194 {
						'b42: {
							if v194 {
								v360 = a0.wrapping_add(400u64);
								v361 = (((v360 as u64)) as *const u32).read_unaligned();
								if ((0u32 < v361)) {
									v348 = 0u32;
									'l47: loop {
										'b62: {
											v350 = (((a0.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
											v351 = 384u32.wrapping_add(v350);
											v353 = v351.wrapping_add(v348.wrapping_mul(v175));
											v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
											if ((v356 != 1u32)) {
												break 'b62;
											} else {
												if v194 {
													(v372, v373) = (v8, 0u32);
													'l72: loop {
														'b96: {
															v374 = any(&v372);
															if v374 {
																v410 = lda_u32(a1, v372);
																v412 = cle_r(splat(v373 as u32), v410);
																v413 = and_r(v372, v412);
																v414 = any(&v413);
																if v414 {
																	'b104: {
																		v417 = fla((fp as u64).wrapping_add(3328), 4);
																		v419 = ((v373 as u64)).wrapping_mul(8u64);
																		v496 = v419.wrapping_shl(5u64 as u32);
																		v420 = add64(v417, splat64(v496 as u64));
																		if ((v373 < v168)) {
																			v424 = v353.wrapping_add(8u32);
																			v429 = (((a0.wrapping_add(((v424.wrapping_add(8u32.wrapping_mul(v373)) as u64))) as u64)) as *const i64).read_unaligned();
																			v443 = splat64(v429 as u64);
																			break 'b104;
																		} else {
																			v431 = lda_u32(a1, v413);
																			v433 = ceq_r(splat(v373 as u32), v431);
																			v434 = and_r(v413, v433);
																			v435 = bic_r(v413, v433);
																			v440 = (((base_on(&v434, (a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v169) as u64))) as u64)) as u64)) as *const i64).read_unaligned();
																			v441 = bsl_w(v435, splat64((0i64 as i64) as u64), splat64(v440 as u64));
																			v443 = v441;
																			break 'b104;
																		}
																	}
																	{ let v: R<2> = v443; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v413, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v413, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3328).wrapping_add((v496 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
																	if v414 {
																		v446 = v373.wrapping_add(1u32);
																		(v372, v373) = (v413, v446);
																		continue 'l72;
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
														v376 = add_r(splat(v46 as u32), v59);
														v377 = lda_u32(v60, v8);
														v381 = (((a0.wrapping_add(((v353.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v382 = fla((fp as u64).wrapping_add(3328), 4);
														v494 = (fp as u64).wrapping_add(3328);
														v383 = lda_u32(a1, v8);
														v384 = add_r(v383, splat(1u32 as u32));
														v385 = (words1(v376)[first(&v8) & 7] as u32);
														v386 = (words1(v377)[first(&v8) & 7] as u32);
														v387 = (words1(v55)[first(&v8) & 7] as u32);
														v388 = (words1(v384)[first(&v8) & 7] as u32);
														v389 = i2529785e6e7a4497(cx, fp.wrapping_add(10752), v8, a0, v385, v386, v387, v381, v494, v388);
														v390 = (((v89 as u64)) as *const u32).read_unaligned();
														(((v89 as u64)) as *mut u32).write_unaligned(v390.wrapping_add(1u32));
														v393 = (((v93 as u64)) as *const u32).read_unaligned();
														(((v93 as u64)) as *mut u32).write_unaligned(v393.wrapping_add(1u32));
														v396 = add_r(v389, splat(8u32 as u32));
														v397 = lda_u32(a1, v8);
														v400 = add_r(v396, mul_r(splat(8u32 as u32), add_r(v397, splat(1u32 as u32))));
														v402 = add64(splat64(a0 as u64), cat_w(v400, R([vdupq_n_u32(0); 1])));
														v407 = (((a0.wrapping_add(((v353.wrapping_add(8u32).wrapping_add(v173) as u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(v400); stj_u32(v8, splat(v407 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b62;
													}
												} else {
													break 'b62;
												}
											}
										}
										if v194 {
											v449 = v348.wrapping_add(1u32);
											if v194 {
												v452 = (((v360 as u64)) as *const u32).read_unaligned();
												if ((v449 < v452)) {
													v348 = v449;
													continue 'l47;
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
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						}
						if v194 {
							(v460, v461) = (v8, 0u32);
							'l57: loop {
								v462 = any(&v460);
								if v462 {
									v464 = id1e0bc7c70ae346e(cx, fp.wrapping_add(10752), v460, a1);
									v467 = clt_r(splat(v461 as u32), R([{ let r = 0usize; vshlq_u32(v464.0[r], vdupq_n_s32(-3)) }]));
									v468 = and_r(v460, v467);
									v469 = any(&v468);
									if v469 {
										v472 = 8u32.wrapping_mul(v461);
										v475 = a0.wrapping_add(((384u32.wrapping_add(v472) as u64)));
										v479 = (((a0.wrapping_add(((v46.wrapping_add(v472) as u64))) as u64)) as *const u64).read_unaligned();
										(((v475 as u64)) as *mut u64).write_unaligned(v479);
										if v469 {
											v483 = v461.wrapping_add(1u32);
											(v460, v461) = (v468, v483);
											continue 'l57;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				} else {
					break 'b23;
				}
			}
			v181 = any(&v8);
			if v181 {
				v486 = id1e0bc7c70ae346e(cx, fp.wrapping_add(10752), v8, a1);
				(((v32 as u64)) as *mut u64).write_unaligned((l64(cat_w(v486, R([vdupq_n_u32(0); 1])))[last(&v8)] as u64));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebc9b0a9a7fac44f(cx: Cx) {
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
	ib5d2958a54ec81b1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf596d1d7911fab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	'b5: {
		v3 = k;
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = (l64(a1)[first(&v3) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v3) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a2, splat64(28u64 as u64));
				v40 = lda_u32(v39, v3);
				v41 = ceq_r(v40, splat(2u32 as u32));
				v42 = v41;
				v43 = and_r(v3, v42);
				v44 = any(&v43);
				if v44 {
					v51 = lda_u32(add64(a2, splat64(32u64 as u64)), v43);
					v55 = lda_u32_o(add64(a1, cat_w(add_r(v51, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
					v57 = bsl_r(v43, cne_r(v55, splat(0u32 as u32)), v41);
					v60 = v57;
					break 'b6;
				} else {
					v60 = v41;
					break 'b6;
				}
			}
			v61 = v60;
			v62 = and_r(v3, v61);
			v63 = add64(a2, splat64(52u64 as u64));
			v64 = lda_u32(v63, v62);
			v67 = and_r(v60, cne_r(v64, splat(1u32 as u32)));
			v68 = and_r(v3, v67);
			v70 = ceq_r(a3, splat(0u32 as u32));
			v71 = and_r(v68, v70);
			v72 = bic_r(v68, v71);
			v74 = bsl_r(v72, sub_r(a3, splat(1u32 as u32)), a3);
			v75 = bic_r(v3, v71);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u32(v63, v75);
				v80 = ceq_r(v78, splat(2u32 as u32));
				v81 = and_r(v75, v80);
				v82 = bsl_r(v81, splat(4294967295u32 as u32), splat(4294967294u32 as u32));
				v83 = orr_r(v71, v81);
				v84 = bic_r(v75, v83);
				v85 = any(&v84);
				if v85 {
					v88 = add64(a2, splat64(32u64 as u64));
					v89 = lda_u32(v88, v84);
					v93 = lda_u32_o(add64(a1, cat_w(add_r(v89, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v84);
					v96 = cat_w(R([{ let r = 0usize; vshlq_u32(and_r(v93, splat(1008u32 as u32)).0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))) }]), R([vdupq_n_u32(0); 1]));
					v97 = lda_u64(a2, v84);
					v98 = add64(a2, splat64(8u64 as u64));
					v99 = lda_u64(v98, v84);
					v100 = i83fa7fd8daccd3cb(cx, fp.wrapping_add(10752), v84, a0, v97, v99, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					(v103, v104, v105, v106, v107) = (v84, v100, v83, v74, v82);
					'l11: loop {
						'b16: {
							v108 = any(&v103);
							if v108 {
								v116 = cne_r(v104, splat(4294967295u32 as u32));
								v117 = and_r(v103, v116);
								v118 = any(&v117);
								if v118 {
									'b21: {
										v121 = lda_u32(v39, v117);
										v122 = lda_u32(v88, v117);
										v123 = i52cad9aa296a655d(cx, fp.wrapping_add(10752), v117, a0, a1, v121, v122, v104);
										v124 = ceq_r(v123, R([vdupq_n_u32(0); 1]));
										v125 = v124;
										v126 = bic_r(v117, v125);
										v127 = any(&v126);
										if v127 {
											'b22: {
												v130 = lda_u32(v63, v126);
												v131 = ceq_r(v130, splat(1u32 as u32));
												v132 = v131;
												v133 = and_r(v126, v132);
												v134 = any(&v133);
												if v134 {
													v155 = lda_u32(add64(a0, splat64(180u64 as u64)), v133);
													v156 = i2a8758219f01828e(cx, fp.wrapping_add(18432), v133, a0, v155, v104, splat(3u32 as u32));
													v158 = bsl_r(v133, eq64(v156, v96), v131);
													v161 = v158;
													break 'b22;
												} else {
													v161 = v131;
													break 'b22;
												}
											}
											v162 = bsl_r(v126, v161, v124);
											v137 = v162;
											break 'b21;
										} else {
											v137 = v124;
											break 'b21;
										}
									}
									v138 = v137;
									v139 = and_r(v117, v138);
									v140 = bic_r(v117, v139);
									v141 = bic_r(v140, v105);
									v143 = ceq_r(v106, splat(0u32 as u32));
									v144 = and_r(v141, v143);
									v145 = bsl_r(v144, v104, v107);
									v146 = orr_r(v105, v144);
									v147 = bic_r(v141, v139);
									v148 = bic_r(v147, v146);
									v150 = bsl_r(v148, sub_r(v106, splat(1u32 as u32)), v106);
									v151 = bic_r(v117, v146);
									v152 = any(&v151);
									if v152 {
										v164 = lda_u64(a2, v151);
										v165 = lda_u64(v98, v151);
										v166 = add64(a0, splat64(180u64 as u64));
										v167 = lda_u32(v166, v151);
										v168 = i2a8758219f01828e(cx, fp.wrapping_add(18432), v151, a0, v167, v104, splat(2u32 as u32));
										v169 = lda_u32(v166, v151);
										v170 = i2a8758219f01828e(cx, fp.wrapping_add(18432), v151, a0, v169, v104, splat(3u32 as u32));
										v171 = i83fa7fd8daccd3cb(cx, fp.wrapping_add(10752), v151, a0, v164, v165, splat(if false { u32::MAX } else { 0 }), v168, v170);
										(v103, v104, v105, v106, v107) = (v151, v171, v146, v150, v145);
										continue 'l11;
									} else {
										(v110, v111) = (v146, v145);
										break 'b16;
									}
								} else {
									(v110, v111) = (v105, v107);
									break 'b16;
								}
							} else {
								(v110, v111) = (v105, v107);
								break 'b16;
							}
						}
						v112 = bic_r(v84, v110);
						v113 = bsl_r(v112, splat(4294967295u32 as u32), v111);
						v48 = v113;
						break 'b5;
					}
				} else {
					v48 = v82;
					break 'b5;
				}
			} else {
				v48 = splat(4294967294u32 as u32);
				break 'b5;
			}
		} else {
			v46 = iee42332f16929f07(cx, fp.wrapping_add(0), v3, v23, v27, v32, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

