//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_rowsout_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5def2a73f9d3ab9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v60: R<2>;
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
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: R<2>;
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
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: u64;
	let mut v189: u64;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v198: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v205: u32;
	let mut v210: u32;
	let mut v207: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v208: u32;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: R<2>;
	let mut v232: u64;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(82432);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(65536), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v6) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(65536), v6, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(65536), v6, v63);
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
					ie9a02e2e586c5668(cx, fp.wrapping_add(65536), v106, v56, v71, v74, false, v109.wrapping_sub(v110));
					v113 = fla((fp as u64).wrapping_add(19968), 216);
					v114 = (l64(v113)[first(&v106) & 7] as u64);
					core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v117 = (((v109.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
					v119 = (((v109.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v120 = v71.wrapping_add(4u64);
					v121 = (((v120 as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v121);
					v123 = (fp as u64).wrapping_add(33792);
					v124 = (fp as u64).wrapping_add(68608);
					i0b975f3dd62d1e8c(cx, fp.wrapping_add(65536), v106, v122, v119, v123.wrapping_sub(v124));
					v127 = fla((fp as u64).wrapping_add(33792), 64);
					v128 = (l64(v127)[first(&v106) & 7] as u64);
					core::ptr::copy((v128 as u64) as *const u8, (v123 as u64) as *mut u8, 64);
					v130 = (((v120 as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v130);
					v133 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v134 = i3da52405010071fc(cx, fp.wrapping_add(65536), v106, v56, v133);
					v135 = (fp as u64).wrapping_add(65536);
					core::ptr::copy((v123 as u64) as *const u8, (v135 as u64) as *mut u8, 64);
					v137 = (((v135 as u64)) as *const u64).read_unaligned();
					v139 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v140 = (fp as u64).wrapping_add(38144);
					v141 = (fp as u64).wrapping_add(79360);
					i29caa0197e285564(cx, fp.wrapping_add(65536), v106, v134, v109, v139, v140.wrapping_sub(v141));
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
						i2a3403e1514558a1(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						i1c04a43dd685c020(cx, fp.wrapping_add(65536), v153, v109, v123, v97);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v161 = (fp as u64).wrapping_add(44800);
					v162 = (fp as u64).wrapping_add(75264);
					i8be99e67e4606fc5(cx, fp.wrapping_add(65536), v106, v109, v161.wrapping_sub(v162));
					v165 = fla((fp as u64).wrapping_add(44800), 20);
					v166 = (l64(v165)[first(&v106) & 7] as u64);
					core::ptr::copy((v166 as u64) as *const u8, (v161 as u64) as *mut u8, 20);
					v168 = (((v161 as u64)) as *const u32).read_unaligned();
					v169 = (fp as u64).wrapping_add(45568);
					i8be99e67e4606fc5(cx, fp.wrapping_add(65536), v106, v109, v169.wrapping_sub(v162));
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
						ic42ae1faad1f46a4(cx, fp.wrapping_add(65536), v185, v109, v131, v188.wrapping_sub(v189));
						v192 = fla((fp as u64).wrapping_add(46336), 288);
						v193 = (l64(v192)[first(&v185) & 7] as u64);
						core::ptr::copy((v193 as u64) as *const u8, (v188 as u64) as *mut u8, 288);
						i07a15acef82071a1(cx, fp.wrapping_add(65536), v185, v131, v140, v188, v97);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b20: {
					v198 = i82a11ea577231726(cx, fp.wrapping_add(65536), v106, v117);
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
					ic42ae1faad1f46a4(cx, fp.wrapping_add(65536), v214, v109, v131, v227.wrapping_sub(v228));
					v231 = fla((fp as u64).wrapping_add(55552), 288);
					v232 = (l64(v231)[first(&v214) & 7] as u64);
					core::ptr::copy((v232 as u64) as *const u8, (v227 as u64) as *mut u8, 288);
					i085a94d922437ba8(cx, fp.wrapping_add(65536), v214, v109, v131, v227, v97);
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

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f6239bb90403cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = i73e4cf5adc7a590f(cx, fp.wrapping_add(0), v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6180c064f934ce8(cx: &Cx, fp: *mut u8, k: R<1>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<1>;
	let mut v54: i64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: i64;
	let mut v41: bool;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v60: u64;
	let mut v58: u64;
	let mut v62: i64;
	let mut v67: i64;
	let mut v64: u64;
	let mut v65: i64;
	let mut v68: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: i64;
	let mut v99: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v54 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v18 = (fp as u64).wrapping_add(7424);
				(((v18 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v21 = (fp as u64).wrapping_add(7432);
				(((v21 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v24 = (fp as u64).wrapping_add(8192);
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v26 = (fp as u64).wrapping_add(1792);
				core::ptr::copy((v18 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				(((v18 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v21 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v33 = (fp as u64).wrapping_add(2304);
				core::ptr::copy((v18 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
				v35 = (fp as u64).wrapping_add(768);
				v36 = (fp as u64).wrapping_add(8704);
				i89e8214821db93dc(cx, fp.wrapping_add(7168), v6, v26, v33, v35.wrapping_sub(v36));
				v40 = (((v35.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v41 = (v40 < (0i64 as i64));
				(((v18 as u64)) as *mut u64).write_unaligned(0u64);
				(((v21 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 16);
				v45 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 16);
				v47 = (fp as u64).wrapping_add(3584);
				i89e8214821db93dc(cx, fp.wrapping_add(7168), v6, v45, v35, v47.wrapping_sub(v36));
				core::ptr::copy((v47 as u64) as *const u8, (v18 as u64) as *mut u8, 16);
				v51 = (fp as u64).wrapping_add(7936);
				core::ptr::copy((v35 as u64) as *const u8, (v51 as u64) as *mut u8, 16);
				if v41 {
					v56 = (((v18 as u64)) as *const u64).read_unaligned();
					v60 = v56;
					break 'b6;
				} else {
					v58 = (((v51 as u64)) as *const u64).read_unaligned();
					v60 = v58;
					break 'b6;
				}
			}
			'b9: {
				if v41 {
					v62 = (((v21 as u64)) as *const i64).read_unaligned();
					v67 = v62;
					break 'b9;
				} else {
					v64 = (fp as u64).wrapping_add(7944);
					v65 = (((v64 as u64)) as *const i64).read_unaligned();
					v67 = v65;
					break 'b9;
				}
			}
			v68 = (fp as u64).wrapping_add(9216);
			(((v68.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v60);
			(((v68.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v67);
			v73 = (fp as u64).wrapping_add(3072);
			core::ptr::copy((v68 as u64) as *const u8, (v73 as u64) as *mut u8, 16);
			core::ptr::copy((v68 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
			v77 = (((v73.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v79 = (a2.wrapping_sub(1u32) as u64);
			v80 = v77.wrapping_shl(16u64 as u32);
			v83 = v77.wrapping_shr(48u64 as u32).checked_rem(v79).unwrap_or(0).wrapping_shl(32u64 as u32);
			v85 = (v83 | v80.wrapping_shr(32u64 as u32));
			v86 = v85.checked_div(v79).unwrap_or(0);
			v88 = v85.checked_rem(v79).unwrap_or(0).wrapping_shl(32u64 as u32);
			v91 = (v88 | ((v80 & ((4294967295u32 as u64)))));
			v92 = v86.wrapping_shl(32u64 as u32);
			v94 = (v92 | v91.checked_div(v79).unwrap_or(0));
			if v41 {
				v97 = (0u64.wrapping_sub(v94) as i64);
				v54 = v97;
				break 'b3;
			} else {
				v99 = (v94 as i64);
				v54 = v99;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6560bfa55b5dec7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v3: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v64: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v77: R<1>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = { let w0 = words1(a3); let w1 = words1(v18); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = ia4e0d2f3ca153a14(cx, fp.wrapping_add(18944), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = R([{ let r = 0usize; vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i318055be210264ee(cx, fp.wrapping_add(18944), v3, v32, v33, v22, ({ let w0 = words1(a3); let w1 = words1(v34); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }));
			v37 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(18944), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<1, 2>(shr64(v36, (32u64 as u32) % 64));
			v45 = i18911868ed64d2d2(cx, fp.wrapping_add(18944), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<1, 2>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1])))); let xs = words1(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<1, 2>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(4u64 as u64))); let xs = words1(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id65bf0da763fdcca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = lda_u32(v11, v0);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u32(v11, v17);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69637bbf1f040a2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v15: i64;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v160: R<2>;
	let mut v224: R<1>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = { let w0 = words1(a1); let w1 = words1(v26); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
		v28 = lda_u32(v25, v3);
		v30 = and_r(({ let w0 = words1(a1); let w1 = words1(v28); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R([{ let r = 0usize; vshlq_u32(({ let w0 = words1(a1); let w1 = words1(v31); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }).0[r], vdupq_n_s32(-1)) }]);
		v34 = add64(a0, splat64(248u64 as u64));
		v35 = fla((fp as u64).wrapping_add(12544), 32);
		v36 = (l64(v34)[first(&v3) & 7] as u64);
		v38 = eq64(v34, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = any(&v39);
		if v40 {
			v42 = (fp as u64).wrapping_add(12544);
			v43 = (fp as u64).wrapping_add(27136);
			i03ee536b39f7a95c(cx, fp.wrapping_add(22016), v3, v34, v33, v30, v42.wrapping_sub(v43));
			break 'b3;
		} else {
			v47 = (fp as u64).wrapping_add(12544);
			v48 = (fp as u64).wrapping_add(27136);
			i0fa2e4e168cefdd3(cx, fp.wrapping_add(22016), v3, v36, v33, v30, v47.wrapping_sub(v48));
			break 'b3;
		}
	}
	v53 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = i9b73e22b2d21b427(cx, fp.wrapping_add(22016), v63, a0, v35, splat(0u32 as u32));
			v68 = i9b73e22b2d21b427(cx, fp.wrapping_add(22016), v63, a0, v35, sub_r(v53, splat(1u32 as u32)));
			v69 = i8b7febb1a4a96583(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i9b73e22b2d21b427(cx, fp.wrapping_add(22016), v73, a0, v35, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = (!0u64);
		v85 = fla((fp as u64).wrapping_add(16384), 16);
		v86 = add64(v85, splat64(0u64 as u64));
		stj_u64(v63, splat64(v84 as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v88 = add64(v85, splat64(8u64 as u64));
		stj_u64(v63, splat64((9223372036854775807i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v90 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v91 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(8u64)) as *const u8, iota(0), 16);
		v92 = fla((fp as u64).wrapping_add(17408), 16);
		v93 = add64(v92, splat64(0u64 as u64));
		stj_u64(v63, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v95 = add64(v92, splat64(8u64 as u64));
		stj_u64(v63, splat64(v70 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v97 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v98 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(8u64)) as *const u8, iota(0), 16);
		(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), v90, v91, v97, v98);
		'l9: loop {
			'b14: {
				v110 = any(&v100);
				if v110 {
					v167 = clt_r(v101, v59);
					v168 = and_r(v100, v167);
					v169 = any(&v168);
					if v169 {
						v172 = i9b73e22b2d21b427(cx, fp.wrapping_add(22016), v168, a0, v35, v101);
						v174 = lt64s(v172, v102);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v102, v172), v102);
						v179 = lt64s(v103, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v103, v172), v103);
						v183 = ceq_r(v101, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v104));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v105, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v105);
						v191 = bsl_w(v168, v172, v104);
						v192 = (fp as u64).wrapping_add(19200);
						v193 = (fp as u64).wrapping_add(26624);
						i15d70e1201d92f2f(cx, fp.wrapping_add(22016), v168, v172, v66, v101, v69, v192.wrapping_sub(v193));
						v196 = fla((fp as u64).wrapping_add(19200), 16);
						v197 = fla((fp as u64).wrapping_add(20224), 16);
						v198 = (fp as u64).wrapping_add(20224);
						v199 = (fp as u64).wrapping_add(23552);
						ic77ba1b40c21dbd3(cx, fp.wrapping_add(22016), v168, v85, v196, v198.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v168, 16);
						v204 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v206 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v207 = bsl_w(v168, v204, v106);
						v208 = bsl_w(v168, v206, v107);
						v209 = fla((fp as u64).wrapping_add(20736), 16);
						v210 = (fp as u64).wrapping_add(20736);
						i541d447ad8f98b9b(cx, fp.wrapping_add(22016), v168, v92, v196, v210.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v168, 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v217 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v218 = bsl_w(v168, v215, v108);
						v219 = bsl_w(v168, v217, v109);
						v220 = bic_r(v168, v62);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v101, splat(1u32 as u32));
							(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v220, v224, v177, v182, v191, v190, v207, v208, v218, v219);
							continue 'l9;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v177, v182, v207, v208, v218, v219, v190);
							break 'b14;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
						break 'b14;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
					break 'b14;
				}
			}
			v119 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v34), &v63, 104);
			v121 = fla((fp as u64).wrapping_add(22060), 104);
			v122 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v125 = fla((fp as u64).wrapping_add(22108), 104);
			v126 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v130 = add_r(v122, mul_r(add_r(mul_r(v124, v126), v27), splat(64u32 as u32)));
			v131 = lda_u64(v34, v63);
			sta_u64_o(add64(v131, cat_w(v130, R([vdupq_n_u32(0); 1]))), v63, v112);
			v135 = lda_u64(v34, v63);
			sta_u64_o(add64(v135, cat_w(add_r(v130, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v113);
			v140 = lda_u64(v34, v63);
			sta_u64_o(add64(v140, cat_w(add_r(v130, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v114);
			v145 = lda_u64(v34, v63);
			sta_u64_o(add64(v145, cat_w(add_r(v130, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v115);
			v150 = lda_u64(v34, v63);
			sta_u64_o(add64(v150, cat_w(add_r(v130, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v116);
			v155 = lda_u64(v34, v63);
			sta_u64_o(add64(v155, cat_w(add_r(v130, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v117);
			v160 = lda_u64(v34, v63);
			sta_u32_o(add64(v160, cat_w(add_r(v130, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v63, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6bbeac3580de244(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v115: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: u64;
	let mut v151: R<2>;
	let mut v193: R<1>;
	'b5: {
		v5 = k;
		v24 = (l64(a0)[first(&v5) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v5, v26);
		v28 = (l64(a1)[first(&v5) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v5) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = 4u32.wrapping_mul(a3);
				v46 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v52 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = mul_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]), splat(4u32 as u32));
				v55 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v52, v54, 4u32);
				v56 = lo::<1, 2>(v55);
				v58 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v52, add_r(v54, splat(4u32 as u32)), 4u32);
				v59 = lo::<1, 2>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(R([{ let r = 0usize; vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v76, a0, v46, bsl_r(v88, v59, v85), 2u32);
					v92 = bsl_r(v76, (lo::<1, 2>(v90)), splat(0u32 as u32));
					v95 = v92;
					break 'b6;
				} else {
					v95 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v97 = add_r(v56, mul_r(splat(2u32 as u32), v73));
			v99 = clt_r(v97, v59);
			v100 = bic_r(v5, v99);
			v102 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v100, v59, v97), 2u32);
			v103 = lo::<1, 2>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(72340172838076673u64 as u64));
			(v110, v111, v112) = (v5, v95, v95);
			'l7: loop {
				'b12: {
					v113 = any(&v110);
					if v113 {
						v154 = clt_r(v111, v103);
						v155 = and_r(v110, v154);
						v156 = any(&v155);
						if v156 {
							v159 = add_r(v105, v111);
							v161 = clt_r(v159, v59);
							v162 = bic_r(v155, v161);
							v164 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v155, a0, v46, bsl_r(v162, v59, v159), 8u32);
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v186 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64))), v176);
							v187 = { let w0 = l64(v186); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v190 = bsl_r(v155, add_r(v112, (lo::<1, 2>(v187))), v112);
							if v156 {
								v193 = add_r(v111, splat(8u32 as u32));
								(v110, v111, v112) = (v155, v193, v190);
								continue 'l7;
							} else {
								v115 = v190;
								break 'b12;
							}
						} else {
							v115 = v112;
							break 'b12;
						}
					} else {
						v115 = v112;
						break 'b12;
					}
				}
				v120 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v122 = (v40.wrapping_add(16u32) & 31u32);
				v124 = and_r(R([{ let r = 0usize; vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))) }]), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v130, v59, v127), 2u32);
				v134 = add_r(v105, (lo::<1, 2>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v139, v59, v136), 8u32);
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = i82cb8ef7db1cdf61(cx, fp.wrapping_add(0), v5, v24, v28, v33, a3, a4);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6c6a46e58fde32a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v24: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v48 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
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
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v48;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `merge_ranks_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6fe98604e85d523(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = i4ff67ad803071ab0(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7007cf1dc171a83(cx: Cx) {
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
	i3682ac69a38028fd(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id706cc209a3b9c5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	v1 = k;
	v7 = (fp as u64).wrapping_add(512);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(((v7 as u64)) as *mut u64).write_unaligned(v9);
	v11 = (fp as u64).wrapping_add(520);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = i4f5f439903b6e385(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	(((v11 as u64)) as *mut u32).write_unaligned(v16);
	v18 = (fp as u64).wrapping_add(524);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i9fee332de707605a(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	(((v18 as u64)) as *mut u32).write_unaligned(v21);
	v23 = (fp as u64).wrapping_add(528);
	(((v23 as u64)) as *mut u8).write_unaligned((false as u8));
	v25 = (fp as u64).wrapping_add(1536);
	v26 = a2.wrapping_add(v25);
	core::ptr::copy((v7 as u64) as *const u8, (v26 as u64) as *mut u8, 24);
	return ;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id745ac0c265e37c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v20: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v68: u32;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: bool;
	let mut v74: u64;
	let mut v75: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v93: u32;
	let mut v94: bool;
	let mut v114: R<1>;
	let mut v96: bool;
	let mut v98: u32;
	let mut v119: u32;
	let mut v117: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v178: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v247: u64;
	let mut v248: i64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: i64;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: u64;
	let mut v258: i64;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: i64;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v284: u64;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v244: R<1>;
	let mut v292: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v294: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v309: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v242: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<1>;
	let mut v335: i64;
	let mut v336: i64;
	let mut v337: R<2>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: R<1>;
	let mut v345: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v36 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v36 > 0u32)) {
			v39 = v36;
			'l3: loop {
				v40 = a0.wrapping_add(272u64);
				v41 = (((v40 as u64)) as *const u64).read_unaligned();
				v42 = a0.wrapping_add(280u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v46 = 436u32.wrapping_add(4u32.wrapping_mul(v43.wrapping_add(1u32)));
				v47 = (((v40 as u64)) as *const u64).read_unaligned();
				v48 = (((v42 as u64)) as *const u32).read_unaligned();
				v53 = (((v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v48)) as u64))) as u64)) as *const u32).read_unaligned();
				v55 = v46.wrapping_add(36u32.wrapping_mul(v53));
				v56 = v39.wrapping_sub(1u32);
				v57 = 2u32.wrapping_mul(v56);
				v63 = (((v41.wrapping_add(((v55.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v65 = (((a0.wrapping_add(288u64) as u64)) as *const u32).read_unaligned();
				if ((v63 != v65)) {
					v68 = 4294967295u32;
					break 'b4;
				} else {
					v74 = (((v40 as u64)) as *const u64).read_unaligned();
					v75 = (((v42 as u64)) as *const u32).read_unaligned();
					v78 = 436u32.wrapping_add(4u32.wrapping_mul(v75.wrapping_add(1u32)));
					v79 = (((v40 as u64)) as *const u64).read_unaligned();
					v80 = (((v42 as u64)) as *const u32).read_unaligned();
					v85 = (((v79.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v80)) as u64))) as u64)) as *const u32).read_unaligned();
					v87 = v78.wrapping_add(36u32.wrapping_mul(v85));
					v93 = (((v74.wrapping_add(((v87.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v94 = i8a4c87052f2138e4(cx, fp.wrapping_add(4096), v3, a0, v93);
					if v94 {
						v96 = any(&v3);
						if v96 {
							if v96 {
								if ((v56 > 0u32)) {
									v39 = v56;
									continue 'l3;
								} else {
									v68 = 4294967295u32;
									break 'b4;
								}
							} else {
								v68 = 4294967295u32;
								break 'b4;
							}
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					} else {
						v98 = i3fb0740618ec27bf(cx, fp.wrapping_add(5120), v3, a0, v93);
						if ((((v98 & 65535u32)) == 21u32)) {
							v68 = v93;
							break 'b4;
						} else {
							v68 = 4294967295u32;
							break 'b4;
						}
					}
				}
			}
		} else {
			v68 = 4294967295u32;
			break 'b4;
		}
	}
	'b13: {
		v69 = any(&v3);
		if v69 {
			'b18: {
				if ((v68 == 4294967295u32)) {
					v119 = 4294967295u32;
					break 'b18;
				} else {
					v117 = i70e8c08122b5cbb2(cx, fp.wrapping_add(4096), v3, a0, v68, 26u32);
					v119 = v117;
					break 'b18;
				}
			}
			'b25: {
				if ((v119 == 4294967295u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v125, v126, v127) = (v10, 14u32, v3);
					break 'b25;
				} else {
					(v125, v126, v127) = (v3, v20, v10);
					break 'b25;
				}
			}
			v128 = any(&v125);
			if v128 {
				v130 = (fp as u64).wrapping_add(1536);
				v131 = i6f30aa13c7320adf(cx, fp.wrapping_add(4096), v125, a0, v119, v130, a3);
				v133 = cne_r(v131, splat(4294967295u32 as u32));
				v134 = and_r(v125, v133);
				v135 = bsl_r(v134, v131, splat(v126 as u32));
				v136 = orr_r(v127, v134);
				v137 = bic_r(v125, v136);
				v138 = any(&v137);
				if v138 {
					v141 = a0.wrapping_add(8u64);
					v142 = (((v141 as u64)) as *const u64).read_unaligned();
					v143 = a0.wrapping_add(40u64);
					v144 = (((v141 as u64)) as *const u64).read_unaligned();
					v145 = ic2fb090a73853aa0(cx, fp.wrapping_add(5120), v137, v142, v143, v144, a2);
					(v148, v149, v150, v151, v152, v153, v154) = (v137, v145, v136, v135, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l30: loop {
						'b35: {
							v155 = any(&v148);
							if v155 {
								v166 = cne_r(v149, splat(4294967295u32 as u32));
								v167 = and_r(v148, v166);
								v168 = any(&v167);
								if v168 {
									'b40: {
										v171 = if7e830f4080e280d(cx, fp.wrapping_add(4096), v167, splat64(a0 as u64), v149);
										v172 = ceq_r(v171, R([vdupq_n_u32(0); 1]));
										v173 = v172;
										v174 = bic_r(v167, v173);
										v175 = any(&v174);
										if v175 {
											v178 = id09516735a995677(cx, fp.wrapping_add(5120), v174, splat64(a0 as u64), v149);
											v183 = bsl_r(v174, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v178, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v172);
											v186 = v183;
											break 'b40;
										} else {
											v186 = v172;
											break 'b40;
										}
									}
									'b48: {
										v187 = v186;
										v188 = and_r(v167, v187);
										v189 = bic_r(v167, v188);
										v190 = bic_r(v189, v150);
										v191 = any(&v190);
										if v191 {
											'b51: {
												v193 = id09516735a995677(cx, fp.wrapping_add(5120), v190, splat64(a0 as u64), v149);
												v196 = cne_r(and_r(v193, splat(65535u32 as u32)), splat(41u32 as u32));
												v197 = and_r(v190, v196);
												v198 = any(&v197);
												if v198 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v210 = bsl_r(v197, splat(15u32 as u32), v151);
													v211 = orr_r(v150, v197);
													(v214, v215) = (v211, v210);
													break 'b51;
												} else {
													(v214, v215) = (v150, v151);
													break 'b51;
												}
											}
											v216 = bic_r(v190, v188);
											v217 = bic_r(v216, v214);
											v218 = any(&v217);
											if v218 {
												'b64: {
													v221 = ceq_r(v152, splat(0u32 as u32));
													v222 = and_r(v217, v221);
													v223 = any(&v222);
													if v223 {
														v226 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v222, splat64(a0 as u64), v149);
														v227 = bsl_w(v222, v226, v153);
														v230 = v227;
														break 'b64;
													} else {
														v230 = v153;
														break 'b64;
													}
												}
												'b70: {
													v232 = ceq_r(v152, splat(1u32 as u32));
													v233 = and_r(v217, v232);
													v234 = any(&v233);
													if v234 {
														v236 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v233, splat64(a0 as u64), v149);
														v237 = bsl_w(v233, v236, v154);
														v240 = v237;
														break 'b70;
													} else {
														v240 = v154;
														break 'b70;
													}
												}
												v242 = bsl_r(v217, add_r(v152, splat(1u32 as u32)), v152);
												(v201, v202, v203, v204, v205) = (v214, v215, v242, v230, v240);
												break 'b48;
											} else {
												(v201, v202, v203, v204, v205) = (v214, v215, v152, v153, v154);
												break 'b48;
											}
										} else {
											(v201, v202, v203, v204, v205) = (v150, v151, v152, v153, v154);
											break 'b48;
										}
									}
									v206 = bic_r(v167, v201);
									v207 = any(&v206);
									if v207 {
										v244 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(4096), v206, splat64(a0 as u64), splat(a2 as u32), v149);
										(v148, v149, v150, v151, v152, v153, v154) = (v206, v244, v201, v202, v203, v204, v205);
										continue 'l30;
									} else {
										(v157, v158, v159, v160, v161) = (v201, v205, v203, v202, v204);
										break 'b35;
									}
								} else {
									(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
									break 'b35;
								}
							} else {
								(v157, v158, v159, v160, v161) = (v150, v154, v152, v151, v153);
								break 'b35;
							}
						}
						v162 = bic_r(v137, v157);
						v163 = any(&v162);
						if v163 {
							'b45: {
								v247 = a0.wrapping_add(232u64);
								v248 = (((v247 as u64)) as *const i64).read_unaligned();
								v249 = eq64(v158, splat64(v248 as u64));
								v250 = v249;
								v251 = and_r(v162, v250);
								v252 = (((base_on(&v251, (v247 as u64)) as u64)) as *const i64).read_unaligned();
								v254 = and_r(v249, splat(if ((v252 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v256 = and_r(v254, ceq_r(v159, splat(3u32 as u32)));
								v257 = a0.wrapping_add(240u64);
								v258 = (((v257 as u64)) as *const i64).read_unaligned();
								v259 = eq64(v158, splat64(v258 as u64));
								v260 = v259;
								v261 = and_r(v162, v260);
								v262 = (((base_on(&v261, (v257 as u64)) as u64)) as *const i64).read_unaligned();
								v264 = and_r(v259, splat(if ((v262 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v265 = clt_r(v159, splat(3u32 as u32));
								v269 = orr_r(v265, ceq_r(orr_r(v256, v264), R([vdupq_n_u32(0); 1])));
								v270 = and_r(v162, v269);
								v271 = any(&v270);
								if v271 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v275 = bsl_r(v270, splat(15u32 as u32), v160);
									v276 = orr_r(v157, v270);
									(v279, v280) = (v276, v275);
									break 'b45;
								} else {
									(v279, v280) = (v157, v160);
									break 'b45;
								}
							}
							v281 = bic_r(v162, v279);
							v282 = any(&v281);
							if v282 {
								v284 = (((v141 as u64)) as *const u64).read_unaligned();
								v285 = (((v141 as u64)) as *const u64).read_unaligned();
								v286 = ic2fb090a73853aa0(cx, fp.wrapping_add(5120), v281, v284, v143, v285, a2);
								(v289, v290, v291) = (v281, v286, splat(0u32 as u32));
								'l54: loop {
									'b63: {
										v292 = any(&v289);
										if v292 {
											v297 = cne_r(v290, splat(4294967295u32 as u32));
											v298 = and_r(v289, v297);
											v299 = any(&v298);
											if v299 {
												'b69: {
													v302 = if7e830f4080e280d(cx, fp.wrapping_add(4096), v298, splat64(a0 as u64), v290);
													v303 = ceq_r(v302, R([vdupq_n_u32(0); 1]));
													v304 = v303;
													v305 = bic_r(v298, v304);
													v306 = any(&v305);
													if v306 {
														v309 = id09516735a995677(cx, fp.wrapping_add(5120), v305, splat64(a0 as u64), v290);
														v314 = bsl_r(v305, cne_r(R([{ let r = 0usize; vshlq_u32(and_r(v309, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(12u32 as u32)), v303);
														v317 = v314;
														break 'b69;
													} else {
														v317 = v303;
														break 'b69;
													}
												}
												'b75: {
													v318 = v317;
													v319 = and_r(v298, v318);
													v320 = bic_r(v298, v319);
													v321 = bic_r(v320, v279);
													v322 = any(&v321);
													if v322 {
														'b76: {
															v325 = cge_r(v291, splat(2u32 as u32));
															v326 = and_r(v321, v325);
															v327 = any(&v326);
															if v327 {
																v335 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																v336 = (((v130 as u64)) as *const i64).read_unaligned();
																v337 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(4096), v326, splat64(a0 as u64), v290);
																i056d08dfd9d42bc1(cx, fp.wrapping_add(4096), v326, splat64(a1 as u64), 8u32, splat64(v335 as u64), splat64(v336 as u64), v161, v158, v337, splat64(((a2 as i64)) as u64));
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v343 = bsl_r(v321, add_r(v291, splat(1u32 as u32)), v291);
														v330 = v343;
														break 'b75;
													} else {
														v330 = v291;
														break 'b75;
													}
												}
												v331 = bic_r(v298, v279);
												v332 = any(&v331);
												if v332 {
													v345 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(4096), v331, splat64(a0 as u64), splat(a2 as u32), v290);
													(v289, v290, v291) = (v331, v345, v330);
													continue 'l54;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v294 = bsl_r(v281, splat(4294967295u32 as u32), v280);
									v114 = v294;
									break 'b13;
								}
							} else {
								v114 = v280;
								break 'b13;
							}
						} else {
							v114 = v160;
							break 'b13;
						}
					}
				} else {
					v114 = v135;
					break 'b13;
				}
			} else {
				v114 = splat(v126 as u32);
				break 'b13;
			}
		} else {
			v114 = splat(v20 as u32);
			break 'b13;
		}
	}
	return v114;
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7614693e0a70c56(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id773ebb9e690cae7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = i4618363940fd36b0(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i74545e635a39fc7e(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i2c82e3d3c14eba47(cx, fp.wrapping_add(9728), v0, v6, a2, splat(a3 as u32));
	return v11;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7877f4a81529438(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R([{ let r = 0usize; vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))) }]), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))) }]));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R([{ let r = 0usize; vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), splat(8u32 as u32));
	v57 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7ac07b92e2cca31(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7b36a1671e847bf(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<1>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u32;
	let mut v133: R<1>;
	let mut v158: bool;
	let mut v164: bool;
	let mut v160: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v176: u32;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: u32;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u64;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v240: u64;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v249: u64;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: i64;
	let mut v256: R<1>;
	let mut v211: bool;
	let mut v197: u32;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v199: u32;
	let mut v263: R<2>;
	let mut v265: u64;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v271: R<1>;
	let mut v283: u32;
	let mut v275: u32;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v296: u32;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v372: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v383: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v308: u32;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v365: u32;
	let mut v375: R<2>;
	let mut v377: u64;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v384: R<1>;
	let mut v385: u64;
	let mut v437: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v323: u64;
	let mut v402: u32;
	let mut v396: u32;
	let mut v397: u64;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: u32;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v330: u32;
	let mut v334: R<1>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: u64;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v408: u64;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: u32;
	let mut v416: u32;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v421: u32;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v347: R<2>;
	let mut v349: u64;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v427: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v357: u32;
	let mut v451: u32;
	let mut v455: R<1>;
	let mut v457: R<2>;
	let mut v460: u64;
	let mut v461: u32;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v474: R<1>;
	let mut v470: u32;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v487: R<1>;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v479: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(55296);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38400), v14, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(38400), v14, a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(38400), v14, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v95 = ceq_r(a30, splat(0u32 as u32));
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words1(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 7] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v137);
			v139 = (fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = i3da52405010071fc(cx, fp.wrapping_add(45056), v14, v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = i3da52405010071fc(cx, fp.wrapping_add(38400), v14, v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v149 = (v148 as u32);
			v154 = (((v138.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v149)) as u64))) as u64)) as *const u32).read_unaligned();
			(v156, v157) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v158 = any(&v14);
					if v158 {
						v164 = ((v156 < v154));
						if v164 {
							'b24: {
								v167 = add_r(splat(v156 as u32), a30);
								v168 = clt_r(v167, splat(v154 as u32));
								v169 = v168;
								v170 = and_r(v14, v169);
								v171 = any(&v170);
								if v171 {
									v176 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
									v180 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v167), splat(0u32 as u32))));
									v183 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v170, v180), 1);
									v185 = bsl_r(v170, ceq_r(v183, splat(4294967295u32 as u32)), v168);
									v188 = v185;
									break 'b24;
								} else {
									v188 = v168;
									break 'b24;
								}
							}
							'b32: {
								v189 = v188;
								v190 = bic_r(v14, v189);
								v192 = i943a3875a0a760bb(cx, fp.wrapping_add(38400), v14, bsl_r(v190, splat(4294967295u32 as u32), v167), a30, a31, a27);
								if ((v192 < v157)) {
									v197 = v192;
									break 'b32;
								} else {
									v197 = v157;
									break 'b32;
								}
							}
							if v158 {
								v199 = v156.wrapping_add(a31);
								(v156, v157) = (v199, v197);
								continue 'l14;
							} else {
								v160 = v197;
								break 'b19;
							}
						} else {
							v160 = v157;
							break 'b19;
						}
					} else {
						v160 = v157;
						break 'b19;
					}
				}
				'b27: {
					if ((v160 != 4294967295u32)) {
						v203 = cne_r(a30, splat(0u32 as u32));
						v204 = and_r(v14, v203);
						v205 = bic_r(v14, v204);
						v206 = any(&v205);
						if v206 {
							v213 = fla((fp as u64).wrapping_add(32256), 4);
							{ let p = ((fp as u64).wrapping_add(32256)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v205.0[r], v.0[r], o)); } }
							v215 = fla((fp as u64).wrapping_add(22528), 296);
							v216 = fla((fp as u64).wrapping_add(32000), 4);
							v217 = (l64(v215)[first(&v205) & 7] as u64);
							v218 = (l64(v216)[first(&v205) & 7] as u64);
							v219 = iaae0a0999029c17b(cx, fp.wrapping_add(38400), v205, v66, v81, v84, v160, v217, v218);
							v220 = fla((fp as u64).wrapping_add(32768), 152);
							zrob((fp as u64).wrapping_add(32768), &v205, 152);
							zro(at((fp as u64).wrapping_add(32768), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32768)).wrapping_add(j as u64 * 152)) as *mut u8);
							v224 = fla((fp as u64).wrapping_add(32804), 152);
							zro(at((fp as u64).wrapping_add(32804), iota(0), 152), &v205, 36);
							stj_u32(v205, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(32804)).wrapping_add(j as u64 * 152)) as *mut u8);
							v227 = fla((fp as u64).wrapping_add(32840), 152);
							zro(at((fp as u64).wrapping_add(32840), iota(0), 152), &v205, 72);
							stj_u64(v205, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(32840)).wrapping_add(j as u64 * 152)) as *mut u8);
							v230 = fla((fp as u64).wrapping_add(32912), 152);
							stj_u8(v205, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(32912)).wrapping_add(j as u64 * 152)) as *mut u8);
							v232 = fla((fp as u64).wrapping_add(32916), 152);
							stj_u32(v205, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(32916)).wrapping_add(j as u64 * 152)) as *mut u8);
							v234 = v138.wrapping_add(328u64);
							v235 = (l64(v220)[first(&v205) & 7] as u64);
							v236 = (l64(v213)[first(&v205) & 7] as u64);
							v237 = ia57401fb5bdf7d1d(cx, fp.wrapping_add(38400), v205, v217, v235, v219, v236);
							v238 = (words1(v237)[first(&v205) & 7] as u32);
							(((v234 as u64)) as *mut u32).write_unaligned(v238);
							v240 = v138.wrapping_add(320u64);
							v241 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)) as *const u32).add(8 * r)) }]);
							v242 = (((fp as u64).wrapping_add(32256).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v240 as u64)) as *mut u64).write_unaligned(((v242 as u64)));
							v245 = v138.wrapping_add(332u64);
							v246 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32000)) as *const u32).add(8 * r)) }]);
							v247 = (((fp as u64).wrapping_add(32000).wrapping_add(first(&v205) as u64 * 4)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u32).write_unaligned(v247);
							v249 = v138.wrapping_add(344u64);
							v250 = fla((fp as u64).wrapping_add(22704), 296);
							v251 = ld_u64(((fp as u64).wrapping_add(22704)) as *const u8, iota(0), 296);
							v252 = (((fp as u64).wrapping_add(22704).wrapping_add(first(&v205) as u64 * 296)) as *const i64).read_unaligned();
							(((v249 as u64)) as *mut i64).write_unaligned(v252);
							(((v92.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v256 = orr_r(v204, v205);
							(v209, v210) = (v48, v256);
							break 'b27;
						} else {
							(v209, v210) = (v205, v204);
							break 'b27;
						}
					} else {
						(v209, v210) = (v14, v48);
						break 'b27;
					}
				}
				v211 = any(&v209);
				if v211 {
					'b38: {
						if v211 {
							(v261, v262) = (v209, 0u32);
							'l37: loop {
								v263 = fla((fp as u64).wrapping_add(22528), 36);
								v265 = ((v262 as u64)).wrapping_mul(4u64);
								stj_u32(v261, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v265 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
								v268 = bic_r(v261, v210);
								v269 = any(&v268);
								if v269 {
									v275 = v262.wrapping_add(1u32);
									if v269 {
										if ((v275 < 9u32)) {
											(v261, v262) = (v268, v275);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v271 = bic_r(v209, v210);
					v283 = 0u32;
					'l41: loop {
						'b50: {
							v284 = any(&v271);
							if v284 {
								v290 = ((v283 < v154));
								if v290 {
									'b56: {
										v293 = add_r(splat(v283 as u32), a30);
										if v284 {
											v296 = 0u32;
											'l55: loop {
												'b67: {
													v298 = clt_r(v293, splat(v154 as u32));
													v299 = and_r(v271, v298);
													v300 = bic_r(v271, v298);
													v301 = any(&v299);
													if v301 {
														v308 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v312 = add_r(splat(v308 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v315 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v299, v312), 1);
														v318 = v315;
														break 'b67;
													} else {
														v318 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v319 = bsl_r(v300, splat(0u32 as u32), v318);
													v320 = fla((fp as u64).wrapping_add(24832), 8);
													v321 = fla((fp as u64).wrapping_add(25088), 8);
													v322 = (fp as u64).wrapping_add(25088);
													v323 = (fp as u64).wrapping_add(41472);
													icabe9f72f5ce9c33(cx, fp.wrapping_add(38400), v271, v319, a30, a31, a27, v322.wrapping_sub(v323));
													cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(25088), &v271, 8);
													if v301 {
														v330 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
														v334 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v293), splat(v296 as u32))));
														v336 = add64(splat64(v138 as u64), cat_w(v334, R([vdupq_n_u32(0); 1])));
														v337 = fla((fp as u64).wrapping_add(22528), 36);
														v339 = ((v296 as u64)).wrapping_mul(4u64);
														v341 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v339 as u64))) as *const u8, iota(0), 36);
														v342 = ld_u32(((fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words1(v334); stj_u32(v299, add_r(v341, v342), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v347 = fla((fp as u64).wrapping_add(22528), 36);
												v349 = ((v296 as u64)).wrapping_mul(4u64);
												v350 = add64(v347, splat64(v349 as u64));
												v351 = fla((fp as u64).wrapping_add(24836), 8);
												v352 = ld_u32(((fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v353 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))) as *const u8, iota(0), 36);
												stj_u32(v271, add_r(v353, v352), |j| (((fp as u64).wrapping_add(22528).wrapping_add((v349 as u64))).wrapping_add(j as u64 * 36)) as *mut u8);
												if v284 {
													v357 = v296.wrapping_add(1u32);
													if v284 {
														if ((v357 < 9u32)) {
															v296 = v357;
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
									if v284 {
										v365 = v283.wrapping_add(a31);
										v283 = v365;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v286 = and_r(v271, v95);
							v287 = any(&v286);
							if v287 {
								'b65: {
									if v287 {
										(v372, v373, v374) = (v286, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v375 = fla((fp as u64).wrapping_add(22528), 36);
												v377 = ((v373 as u64)).wrapping_mul(4u64);
												v378 = add64(v375, splat64(v377 as u64));
												v379 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
												v380 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
												if ((v380 == 0u32)) {
													v402 = 0u32;
													break 'b74;
												} else {
													v396 = (((base_on(&v372, (v81.wrapping_add((((4u32.wrapping_add(v373) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v397 = i3da52405010071fc(cx, fp.wrapping_add(38400), v372, v66, v396);
													v398 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
													v399 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v372) as u64 * 36)) as *const u32).read_unaligned();
													v400 = ic994982f6fc7e67b(cx, fp.wrapping_add(38400), v372, v397, v399);
													v402 = v400;
													break 'b74;
												}
											}
											if any(&v372) { (((a28.wrapping_add(v377) as u64)) as *mut u32).write_unaligned(v402); }
											v408 = v138.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v373)) as u64)));
											v410 = splat(if ((v402 == 4294967295u32)) { u32::MAX } else { 0 });
											v411 = bic_r(v372, v410);
											v412 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v413 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v416 = (words1(bsl_r(v411, splat(v402.wrapping_add(v413) as u32), splat(4294967295u32 as u32)))[first(&v372) & 7] as u32);
											if any(&v372) { (((v408 as u64)) as *mut u32).write_unaligned(v416); }
											v418 = ld_u32(((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64))) as *const u8, iota(0), 36);
											v419 = (((fp as u64).wrapping_add(22528).wrapping_add((v377 as u64)).wrapping_add(first(&v411) as u64 * 36)) as *const u32).read_unaligned();
											v421 = (words1(bsl_r(v411, splat(v419 as u32), splat(0u32 as u32)))[first(&v372) & 7] as u32);
											v423 = bsl_r(v372, add_r(v374, splat(v421 as u32)), v374);
											v424 = bic_r(v372, v210);
											v425 = any(&v424);
											if v425 {
												v427 = v373.wrapping_add(1u32);
												if v425 {
													if ((v427 < 9u32)) {
														(v372, v373, v374) = (v424, v427, v423);
														continue 'l64;
													} else {
														v383 = v423;
														break 'b65;
													}
												} else {
													v383 = v423;
													break 'b65;
												}
											} else {
												v383 = v423;
												break 'b65;
											}
										}
									} else {
										v383 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v384 = bic_r(v286, v210);
								v385 = v138.wrapping_add(336u64);
								if any(&v384) { (((v385 as u64)) as *mut u64).write_unaligned((l64(cat_w(v383, R([vdupq_n_u32(0); 1])))[last(&v384)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v435, v436) = (v271, a30);
						'l66: loop {
							v437 = any(&v435);
							if v437 {
								v440 = clt_r(v436, splat(v154 as u32));
								v441 = and_r(v435, v440);
								v442 = any(&v441);
								if v442 {
									'b87: {
										if v442 {
											(v447, v448) = (v441, 0u32);
											'l86: loop {
												'b98: {
													v451 = 436u32.wrapping_add(4u32.wrapping_mul(v149.wrapping_add(1u32)));
													v455 = add_r(splat(v451 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v436), splat(v448 as u32))));
													v457 = add64(splat64(v138 as u64), cat_w(v455, R([vdupq_n_u32(0); 1])));
													v460 = a28.wrapping_add((((v448 as u64)).wrapping_mul(4u64)));
													v461 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v461 == 4294967295u32)) {
														v474 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v470 = (((base_on(&v447, (v460 as u64)) as u64)) as *const u32).read_unaligned();
														v471 = ld_u32(base_on(&v447, 0u64.wrapping_add((v138 as u64))), ix_on(v447, v455), 1);
														v472 = add_r(splat(v470 as u32), v471);
														v474 = v472;
														break 'b98;
													}
												}
												{ let i = words1(v455); stj_u32(v447, v474, |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v476 = bic_r(v447, v210);
												v477 = any(&v476);
												if v477 {
													v479 = v448.wrapping_add(1u32);
													if v477 {
														if ((v479 < 9u32)) {
															(v447, v448) = (v476, v479);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v464 = bic_r(v441, v210);
									v465 = any(&v464);
									if v465 {
										v487 = add_r(v436, splat(a31 as u32));
										(v435, v436) = (v464, v487);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7e0d4c6ded67cf3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i1a24eaf414c40895(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = i3da52405010071fc(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = v24;
			break 'b3;
		}
	}
	return v36;
}

/// `k0_index_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7eac90632c22817(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u32;
	let mut v21: u32;
	let mut v19: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: u64;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	'b3: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = a0.wrapping_add(360u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = (v11 as u32);
		if ((v12 == 0u32)) {
			v21 = 0u32;
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((v12.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = v19;
			break 'b3;
		}
	}
	v22 = (((v10 as u64)) as *const u64).read_unaligned();
	v24 = ((v22 as u32)).wrapping_add(32u32);
	v25 = (fp as u64).wrapping_add(1024);
	core::ptr::write_bytes((v25 as u64) as *mut u8, 0, 16);
	(((v25 as u64)) as *mut u32).write_unaligned(0u32);
	v28 = (fp as u64).wrapping_add(1028);
	(((v28 as u64)) as *mut u32).write_unaligned(0u32);
	v30 = (fp as u64).wrapping_add(1032);
	(((v30 as u64)) as *mut u32).write_unaligned(0u32);
	v32 = (fp as u64).wrapping_add(1036);
	(((v32 as u64)) as *mut u32).write_unaligned(0u32);
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, a1), 1);
	v37 = i73e4cf5adc7a590f(cx, fp.wrapping_add(2560), v1, v36, 0u32, v25);
	v38 = v21.wrapping_sub(1u32);
	v39 = and_r(v37, splat(v38 as u32));
	(v41, v42, v43) = (v1, v39, v4);
	'l4: loop {
		v45 = a0.wrapping_add(((v24 as u64)));
		v46 = mul_r(splat(4u32 as u32), v42);
		v49 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let _ix = words1(v46); let _ab: u64 = 0u64.wrapping_add((v45 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(a1); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
		v51 = ceq_r(v49, splat(0u32 as u32));
		v52 = and_r(v41, v51);
		v53 = orr_r(v43, v52);
		v54 = bic_r(v41, v53);
		v55 = any(&v54);
		if v55 {
			v58 = and_r(add_r(v42, splat(1u32 as u32)), splat(v38 as u32));
			if v55 {
				(v41, v42, v43) = (v54, v58, v53);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

