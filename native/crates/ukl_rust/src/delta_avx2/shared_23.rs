//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dc6e09c24029f06(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `src_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e5536569a86dca1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v59: R<1>;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v97: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v68: R<1>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(({ let w0 = words1(a5); let w1 = words1(v12); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), v12);
	v16 = mul_r(({ let w0 = words1(a5); let w1 = words1(a4); let mut _o = [0u32; 8]; let mut _m = bits(&v0); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) }), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R([{ let r = 0usize; vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1)) }]);
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 1]))), v72);
											v83 = i5dfe1bfbea42729d(cx, fp.wrapping_add(19456), v72, a0, v82, v21);
											v84 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ec9158d1f00a031(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v142: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v150: R<1>;
	let mut v193: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v96: R<1>;
	let mut v153: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v102: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<1>;
	let mut v104: R<1>;
	let mut v139: R<1>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v226: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v229: R<1>;
	let mut v131: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v378: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v260: R<1>;
	let mut v295: R<1>;
	let mut v380: u32;
	let mut v385: R<1>;
	let mut v387: u64;
	let mut v388: R<1>;
	let mut v326: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v330: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<1>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v346: R<1>;
	let mut v336: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									v63 = (fp as u64).wrapping_add(19456);
									v64 = (fp as u64).wrapping_add(62976);
									iadd3fe46775d8d02(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v68 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v40, v61);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = iebac637189ada868(cx, fp.wrapping_add(44032), v83, a0, a1, v72, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(a7, v73);
																					v109 = i4145d414ea34cd4f(cx, fp.wrapping_add(44032), v106, a0, splat(a1 as u32), v72, splat(v107 as u32));
																					i4b3e2dc016be659d(cx, fp.wrapping_add(44032), v106, a6, v108, v107, v109);
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
																								continue 'l69;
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
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v114 = bic_r(v89, v29);
																	v115 = add_r(a7, v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v118 = mul_r(splat(4u32 as u32), v115);
																	{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iec11010c0c4069f5(cx, fp.wrapping_add(45568), v114, a6, v115, (-1i64 as i32));
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v97, v61);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = ie250cbed1a946b99(cx, fp.wrapping_add(44032), v51, a2, a3, v152);
											i4b3e2dc016be659d(cx, fp.wrapping_add(44032), v51, a6, a7, v152, v153);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v158 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v157 as u64)).wrapping_add((a6 as u64))) as *mut u8, v158, 1, v51, splat((1i64 as i32) as u32));
							iec11010c0c4069f5(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 368);
						v180 = fla((fp as u64).wrapping_add(19200), 368);
						v181 = (fp as u64).wrapping_add(19200);
						v182 = (fp as u64).wrapping_add(62976);
						iadd3fe46775d8d02(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v186 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v51, v179);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = iebac637189ada868(cx, fp.wrapping_add(44032), v202, a0, a1, v190, a2, a3, a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v211, v179);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(31232), 368);
										v222 = (fp as u64).wrapping_add(31232);
										iadd3fe46775d8d02(cx, fp.wrapping_add(44032), v197, a0, a1, a2, a3, a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v197, 368);
										v226 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v197, v179);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = iebac637189ada868(cx, fp.wrapping_add(44032), v239, a0, a1, v233, a2, a3, a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(a7, v234);
																					v265 = id773ebb9e690cae7(cx, fp.wrapping_add(44032), v262, a0, a1, v233, v263);
																					i4b3e2dc016be659d(cx, fp.wrapping_add(44032), v262, a6, v264, v263, v265);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v270 = bic_r(v245, v195);
																	v271 = add_r(a7, v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v274 = mul_r(splat(4u32 as u32), v271);
																	{ let i = words1(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iec11010c0c4069f5(cx, fp.wrapping_add(45568), v270, a6, v271, (-1i64 as i32));
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = i8af6f65f4756175c(cx, fp.wrapping_add(44032), v253, v179);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(49920);
												v300 = (fp as u64).wrapping_add(61952);
												if9fb45c3361d9b6d(cx, fp.wrapping_add(53248), v197, a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(49920), 80);
												v304 = (l64(v303)[first(&v197) & 7] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i17d8d7660668804c(cx, fp.wrapping_add(44032), v197, a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(a7, v312);
																					v337 = i376b86c8daa33700(cx, fp.wrapping_add(44032), v334, a0, a1, v311, v335);
																					i4b3e2dc016be659d(cx, fp.wrapping_add(44032), v334, a6, v336, v335, v337);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v342 = bic_r(v315, v195);
																	v343 = add_r(a7, v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v346 = mul_r(splat(4u32 as u32), v343);
																	{ let i = words1(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	iec11010c0c4069f5(cx, fp.wrapping_add(45568), v342, a6, v343, (-1i64 as i32));
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(a7, v229);
														v382 = ie250cbed1a946b99(cx, fp.wrapping_add(44032), v197, a2, a3, v380);
														i4b3e2dc016be659d(cx, fp.wrapping_add(44032), v197, a6, v381, v380, v382);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v385 = add_r(a7, v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v388 = mul_r(splat(4u32 as u32), v385);
										stg_u32_o((0u64.wrapping_add((v387 as u64)).wrapping_add((a6 as u64))) as *mut u8, v388, 1, v197, splat((1i64 as i32) as u32));
										iec11010c0c4069f5(cx, fp.wrapping_add(45568), v197, a6, v385, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4edcefa1477d1768(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v16 = add64(a0, splat64(8u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a1);
		v24 = lda_u32_o(add64(v17, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v25 = add64(a0, splat64(52u64 as u64));
		v26 = lda_u32(v25, v0);
		v27 = ceq_r(v26, splat(4u32 as u32));
		v28 = v27;
		v29 = and_r(v0, v28);
		v31 = lda_u32(add64(a0, splat64(44u64 as u64)), v29);
		v34 = and_r(v27, ceq_r(v31, splat(1u32 as u32)));
		v35 = and_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ceq_r(v24, splat(1u32 as u32));
			v39 = v38;
			v40 = and_r(v35, v39);
			v41 = lda_u64(v16, v40);
			v47 = lda_u32_o(add64(v41, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
			v49 = lda_u32(add64(a0, splat64(48u64 as u64)), v40);
			v51 = and_r(v38, ceq_r(v47, v49));
			(v54, v55) = (v35, v51);
			break 'b3;
		} else {
			(v54, v55) = (v9, splat(if v13 { u32::MAX } else { 0 }));
			break 'b3;
		}
	}
	'b6: {
		v56 = bic_r(v0, v54);
		v57 = any(&v56);
		if v57 {
			v59 = lda_u32(v25, v56);
			v61 = ceq_r(v59, splat(4u32 as u32));
			v62 = and_r(v56, v61);
			v64 = bsl_r(v62, ceq_r(v24, splat(3u32 as u32)), v55);
			v65 = orr_r(v54, v62);
			v66 = bic_r(v56, v65);
			v68 = bsl_r(v66, ceq_r(v24, splat(0u32 as u32)), v64);
			v71 = v68;
			break 'b6;
		} else {
			v71 = v55;
			break 'b6;
		}
	}
	return v71;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f196136ce4e20c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v76: u64;
	let mut v77: i64;
	let mut v78: R<2>;
	let mut v79: i64;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v74: R<1>;
	let mut v102: u32;
	let mut v94: R<1>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: u32;
	let mut v164: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v179: u32;
	let mut v139: u64;
	let mut v140: u64;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v172: R<2>;
	let mut v176: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = id451d1abaada4451(cx, fp.wrapping_add(12800), v7, a1);
	(v26, v27) = (v7, 0u32);
	'l1: loop {
		v28 = any(&v26);
		if v28 {
			v31 = clt_r(splat(v27 as u32), v24);
			v32 = and_r(v26, v31);
			v33 = any(&v32);
			if v33 {
				'b8: {
					v36 = add_r(splat(v27 as u32), a3);
					v38 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v39 = (v38 as u32);
					v41 = clt_r(v36, v24);
					v42 = and_r(v32, v41);
					v43 = bic_r(v32, v41);
					v44 = any(&v42);
					if v44 {
						v47 = i64c94e20f621c1a5(cx, fp.wrapping_add(12800), v42, a1, v36, splat(a2 as u32));
						v50 = v47;
						break 'b8;
					} else {
						v50 = splat64(v16 as u64);
						break 'b8;
					}
				}
				'b11: {
					v51 = bsl_w(v43, splat64((0i64 as i64) as u64), v50);
					v52 = (v39 == 3u32);
					if v52 {
						v57 = splat(if v52 { u32::MAX } else { 0 });
						break 'b11;
					} else {
						'b18: {
							v55 = (v39 == 1u32);
							if v55 {
								'b20: {
									v67 = cge_r(v36, v24);
									v68 = v67;
									v69 = bic_r(v32, v68);
									v70 = any(&v69);
									if v70 {
										v76 = a0.wrapping_add(24u64);
										v77 = (((v76 as u64)) as *const i64).read_unaligned();
										v78 = sub64(v51, splat64(v77 as u64));
										v79 = (((v76 as u64)) as *const i64).read_unaligned();
										v80 = ge64s(v51, splat64(v79 as u64));
										v82 = and_r(v80, ge64s(v78, splat64((0i64 as i64) as u64)));
										v85 = and_r(v82, lt64s(v78, splat64((4096i64 as i64) as u64)));
										v86 = bic_r(v69, v85);
										v90 = bsl_r(v69, cne_r(bsl_r(v86, splat(4294967295u32 as u32), (lo::<1, 2>(v78))), splat(4294967295u32 as u32)), v67);
										v93 = v90;
										break 'b20;
									} else {
										v93 = v67;
										break 'b20;
									}
								}
								v94 = bsl_r(v32, v93, splat(if v55 { u32::MAX } else { 0 }));
								v73 = v94;
								break 'b18;
							} else {
								v73 = splat(if v55 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						v74 = bsl_r(v32, v73, splat(if v52 { u32::MAX } else { 0 }));
						v57 = v74;
						break 'b11;
					}
				}
				'b19: {
					v58 = v57;
					v59 = bic_r(v32, v58);
					v61 = i943a3875a0a760bb(cx, fp.wrapping_add(12800), v32, bsl_r(v59, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					v63 = ceq_r(a3, splat(0u32 as u32));
					v64 = and_r(v32, v63);
					v65 = any(&v64);
					if v65 {
						(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v61);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b29: {
					v102 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v102 != 0u32)) {
						'b27: {
							if v44 {
								v110 = i37532242538c65a1(cx, fp.wrapping_add(12800), v42, a0, v51);
								v113 = v110;
								break 'b27;
							} else {
								v113 = splat64(v21 as u64);
								break 'b27;
							}
						}
						v114 = bsl_w(v43, splat64(0u64 as u64), v113);
						v117 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(and_r(v114, splat64(65535u64 as u64)))), a3, a4, a5);
						v120 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, (lo::<1, 2>(shr64(v114, (16u64 as u32) % 64))), a3, a4, a5);
						v122 = eq64(v114, splat64(1u64 as u64));
						v123 = bic_r(v32, v122);
						v125 = i8e40625a592b06d0(cx, fp.wrapping_add(12800), v32, bsl_r(v123, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
						if v65 {
							v127 = sub_r(v24, splat(v27 as u32));
							v129 = clt_r(v127, splat(a4 as u32));
							v130 = bic_r(v64, v129);
							v132 = cat_w(bsl_r(v130, splat(a4 as u32), v127), R([vdupq_n_u32(0); 1]));
							v133 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v133 as u64), v132))[last(&v64)] as u64));
							if ((v39 == 1u32)) {
								v139 = a0.wrapping_add(40u64);
								v140 = (v117 as u64);
								v143 = v140.wrapping_add((((v120 as u64)).wrapping_shl(16u64 as u32)));
								v144 = (((v139 as u64)) as *const u64).read_unaligned();
								(((v139 as u64)) as *mut u64).write_unaligned(v144.wrapping_add(v143));
								v147 = a0.wrapping_add(32u64);
								v148 = (v125 as u64);
								v149 = (((v147 as u64)) as *const u64).read_unaligned();
								(((v147 as u64)) as *mut u64).write_unaligned(v149.wrapping_add(v148));
								break 'b29;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					} else {
						if v65 {
							v156 = clt_r(sub_r(v24, splat(v27 as u32)), splat(a4 as u32));
							v157 = bic_r(v64, v156);
							v159 = bsl_r(v157, splat(v27.wrapping_add(a4) as u32), v24);
							(v162, v163) = (v64, v27);
							'l28: loop {
								v164 = any(&v162);
								if v164 {
									v167 = clt_r(splat(v163 as u32), v159);
									v168 = and_r(v162, v167);
									v169 = any(&v168);
									if v169 {
										v172 = i64c94e20f621c1a5(cx, fp.wrapping_add(22528), v168, a1, splat(v163 as u32), splat(a2 as u32));
										i279a3a0d5f0bad9e(cx, fp.wrapping_add(22528), v168, a0, v172, 1u64);
										if v169 {
											v176 = v163.wrapping_add(1u32);
											(v162, v163) = (v168, v176);
											continue 'l28;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
						} else {
							break 'b29;
						}
					}
				}
				if v33 {
					v179 = v27.wrapping_add(a4);
					(v26, v27) = (v32, v179);
					continue 'l1;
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

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f5a72ea4a382dba(cx: Cx) {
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
	ife241ea08550da19(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_tape_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f5f439903b6e385(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i01d4abe374af24b9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ie990c8dff37404ff(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f62941734960f2a(cx: Cx) {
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
	id3db36ac8482ffd1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f66dbd59e611f80(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = iff2a3ff5b6090563(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fb4ed37854481fa(cx: Cx) {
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
	i564238faf714989a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fbfacbd0bfc7532(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = add64(a0, splat64(8u64 as u64));
	v11 = lda_u64(v10, v1);
	v12 = add64(a0, splat64(40u64 as u64));
	v13 = lda_u64(v10, v1);
	v14 = i397c3a4202f9063d(cx, fp.wrapping_add(3072), v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = if7e830f4080e280d(cx, fp.wrapping_add(2048), v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(2048), v34, a0, a1, v17);
						(v16, v17, v18, v19) = (v34, v47, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `merge_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ff67ad803071ab0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i1a24eaf414c40895(cx, fp.wrapping_add(27648), v2, a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(27648), v2, v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = i3da52405010071fc(cx, fp.wrapping_add(27648), v2, a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			i12390aa907de7a8b(cx, fp.wrapping_add(27648), v2, v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50159cf0d9a80310(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<1>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v110: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v95, v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = iae5515aa5e340f2f(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = iddbe5cce7ba2a15e(cx, fp.wrapping_add(20480), v112, v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v112, v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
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
		if v61 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `plan_lines_list_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5054789a7f0c9ca5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `text_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50c446480e91a949(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: i32;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0i32;
		v15 = add64(a0, splat64(36u64 as u64));
		v16 = lda_u32(v15, v0);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u32(v17, v0);
		v20 = ceq_r(v16, v18);
		v21 = and_r(v0, v20);
		v22 = any(&v21);
		if v22 {
			v24 = add64(a0, splat64(24u64 as u64));
			v26 = i409deee3acdcbf1a(cx, fp.wrapping_add(1024), v21, a0, v24, add64(a0, splat64(28u64 as u64)));
			sta_u32(v17, v21, v26);
			sta_u32(v15, v21, splat(0u32 as u32));
			v29 = lda_u32(v17, v21);
			v31 = ceq_r(v29, splat(0u32 as u32));
			v32 = and_r(v21, v31);
			v33 = bic_r(v21, v32);
			v34 = lda_u32(v17, v33);
			v36 = ceq_r(v34, splat(4294967295u32 as u32));
			v37 = and_r(v33, v36);
			v38 = bsl_r(v37, splat((-2i64 as i32) as u32), splat((-1i64 as i32) as u32));
			v39 = orr_r(v32, v37);
			(v42, v43) = (v39, v38);
			break 'b3;
		} else {
			(v42, v43) = (v4, splat(v9 as u32));
			break 'b3;
		}
	}
	'b6: {
		v44 = bic_r(v0, v42);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(a0, splat64(28u64 as u64)), v44);
			v49 = lda_u32(v15, v44);
			sta_u32(v15, v44, add_r(v49, splat(1u32 as u32)));
			v56 = bsl_r(v44, and_r(R([{ let r = 0usize; vshlq_u32(v48.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v49).0[r], vdupq_n_u32(31))))) }]), splat(255u32 as u32)), v43);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v43;
			break 'b6;
		}
	}
	return v59;
}

