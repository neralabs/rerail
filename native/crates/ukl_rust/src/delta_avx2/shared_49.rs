//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0af77836a79f96d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let v: R<1> = v12; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(768)) as *mut u32).add(8 * r), v.0[r], v2.0[r]); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = i4a03044b5632736c(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `named_blocks_named_blocks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0d1cfb40b35fc8d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v107: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v121: R<1>;
	let mut v146: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u32;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v283: u64;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: bool;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v235: u64;
	let mut v285: u64;
	let mut v237: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v246: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v248: u32;
	let mut v275: u32;
	v6 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(8704);
	v56 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(28160), v6);
	v58 = (fp as u64).wrapping_add(45056);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i1589d6829c219f01(cx, fp.wrapping_add(28160), v6, a29);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i31c96e1c255d59d3(cx, fp.wrapping_add(28160), v6, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v81 = a29.wrapping_sub(v65);
			v83 = ceq_r(a30, splat(0u32 as u32));
			v84 = and_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v87 = a27.wrapping_add(0u64);
					v92 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v93 = (v81 >= v92);
					if v93 {
						v107 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v104 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v105 = (v104 != 0u32);
							if v105 {
								v120 = splat(if v105 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v116 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v118 = bsl_r(v84, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
								v120 = v118;
								break 'b13;
							}
						}
						v121 = bsl_r(v84, v120, splat(if v93 { u32::MAX } else { 0 }));
						v107 = v121;
						break 'b8;
					}
				}
				v108 = v107;
				v109 = bic_r(v84, v108);
				v111 = (words1(bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))[first(&v84) & 7] as u32);
				(((v87 as u64)) as *mut u32).write_unaligned(v111);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v98 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v99 = (v98 != 0u32);
		if v99 {
			return ;
		} else {
			'b16: {
				v124 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v72 as u64) as *const u8, (v124 as u64) as *mut u8, 40);
				v127 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v128 = i3da52405010071fc(cx, fp.wrapping_add(28160), v6, v55, v127);
				v130 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v131 = i3da52405010071fc(cx, fp.wrapping_add(28160), v6, v55, v130);
				v132 = (((v124 as u64)) as *const u64).read_unaligned();
				v133 = (v132 as u32);
				v134 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v55 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				if ((v133 == 4294967295u32)) {
					v146 = 0u32;
					break 'b16;
				} else {
					v139 = (fp as u64).wrapping_add(34048);
					i67c6cb7ce43562bb(cx, fp.wrapping_add(37376), v6, v134, v133);
					v141 = (fp as u64).wrapping_add(46080);
					core::ptr::copy((v141 as u64) as *const u8, (v139 as u64) as *mut u8, 80);
					v144 = (((v139.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v146 = v144;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v146)) {
					(v149, v150, v151) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l19: loop {
						'b23: {
							v152 = add_r(splat(v149 as u32), a30);
							v153 = fla((fp as u64).wrapping_add(24320), 4);
							v283 = (fp as u64).wrapping_add(24320);
							zrow((fp as u64).wrapping_add(24320), &v6, 12);
							{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v156 = fla((fp as u64).wrapping_add(24448), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24448)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v158 = fla((fp as u64).wrapping_add(24576), 4);
							{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v6, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
							v160 = clt_r(v152, splat(v146 as u32));
							v161 = v160;
							v162 = and_r(v6, v161);
							v163 = any(&v162);
							if v163 {
								v175 = i3535410f405c7b43(cx, fp.wrapping_add(28160), v162, v55, v133, v152);
								v176 = bsl_r(v162, v175, v160);
								v179 = v176;
								break 'b23;
							} else {
								v179 = v160;
								break 'b23;
							}
						}
						'b26: {
							v180 = v179;
							v181 = and_r(v6, v180);
							v182 = any(&v181);
							if v182 {
								v184 = i76909a637dc8acaf(cx, fp.wrapping_add(28160), v181, splat64(v55 as u64), splat64(v124 as u64), v152, v283);
								v185 = bsl_r(v181, v184, splat(0u32 as u32));
								v188 = v185;
								break 'b26;
							} else {
								v188 = splat(0u32 as u32);
								break 'b26;
							}
						}
						'b30: {
							v189 = and_r(v188, splat(1u32 as u32));
							v192 = add_r(v189, and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v195 = add_r(v192, and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)));
							v198 = and_r(v179, cne_r(and_r(v188, splat(3u32 as u32)), splat(3u32 as u32)));
							v199 = fla((fp as u64).wrapping_add(25856), 8);
							v200 = fla((fp as u64).wrapping_add(26112), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(28160), v6, v195, a30, a31, a27);
							v202 = fla((fp as u64).wrapping_add(31232), 8);
							cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((fp as u64).wrapping_add(25856), (fp as u64).wrapping_add(26112), &v6, 8);
							v205 = fla((fp as u64).wrapping_add(26368), 8);
							v206 = v198;
							v207 = bic_r(v6, v206);
							v208 = bsl_r(v207, splat(0u32 as u32), splat(1u32 as u32));
							v209 = fla((fp as u64).wrapping_add(26624), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(28160), v6, v208, a30, a31, a27);
							cpyb((fp as u64).wrapping_add(26624), (fp as u64).wrapping_add(31232), &v6, 8);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(26624), &v6, 8);
							v213 = any(&v6);
							if v213 {
								(v215, v216) = (0u32, splat(0u32 as u32));
								'l29: loop {
									'b35: {
										v220 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v188.0[r], vdupq_n_s32(-(((v215 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
										v221 = and_r(v6, v220);
										v222 = any(&v221);
										if v222 {
											v229 = ld_u32(((fp as u64).wrapping_add(25856)) as *const u8, iota(0), 8);
											v230 = add_r(v150, v229);
											v232 = bsl_r(v221, add_r(v216, splat(1u32 as u32)), v216);
											v233 = add_r(v230, v216);
											v235 = ((v215 as u64)).wrapping_mul(4u64);
											v285 = v235.wrapping_shl(5u64 as u32);
											v237 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(24320).wrapping_add((v285 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
											v238 = cat_w(v237, R([vdupq_n_u32(0); 1]));
											v240 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v233));
											{ let i = words1(v240); stj_u64(v221, v238, |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v246 = v232;
											break 'b35;
										} else {
											v246 = v216;
											break 'b35;
										}
									}
									if v213 {
										v248 = v215.wrapping_add(1u32);
										if v213 {
											if ((v248 < 3u32)) {
												(v215, v216) = (v248, v246);
												continue 'l29;
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									} else {
										break 'b30;
									}
								}
							} else {
								break 'b30;
							}
						}
						'b36: {
							v224 = and_r(v6, v206);
							v225 = any(&v224);
							if v225 {
								v256 = ld_u32(((fp as u64).wrapping_add(26368)) as *const u8, iota(0), 8);
								v257 = add_r(v151, v256);
								v258 = (fp as u64).wrapping_add(21012);
								v259 = (((v258 as u64)) as *const u32).read_unaligned();
								v260 = iacc2ffa80545a65c(cx, fp.wrapping_add(28160), v224, v55, v133, v152, v259);
								v262 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v257));
								{ let i = words1(v262); stj_u64(v224, v260, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v268 = fla((fp as u64).wrapping_add(25860), 8);
						v269 = ld_u32(((fp as u64).wrapping_add(25860)) as *const u8, iota(0), 8);
						v270 = add_r(v150, v269);
						v271 = fla((fp as u64).wrapping_add(26372), 8);
						v272 = ld_u32(((fp as u64).wrapping_add(26372)) as *const u8, iota(0), 8);
						v273 = add_r(v151, v272);
						if v213 {
							v275 = v149.wrapping_add(a31);
							if v213 {
								if ((v275 < v146)) {
									(v149, v150, v151) = (v275, v270, v273);
									continue 'l19;
								} else {
									(v165, v166) = (v270, v273);
									break 'b20;
								}
							} else {
								(v165, v166) = (v270, v273);
								break 'b20;
							}
						} else {
							(v165, v166) = (v270, v273);
							break 'b20;
						}
					}
				} else {
					(v165, v166) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b20;
				}
			}
			v168 = (words1(v165)[first(&v6) & 7] as u32);
			v169 = i18b8f4704b42840a(cx, fp.wrapping_add(28160), v6, v128, v168, a30, a31, a27);
			v170 = (words1(v166)[first(&v6) & 7] as u32);
			v171 = i18b8f4704b42840a(cx, fp.wrapping_add(28160), v6, v131, v170, a30, a31, a27);
			return ;
		}
	}
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0dc2389d9adb5c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		v162 = fla((fp as u64).wrapping_add(0), 4);
		v163 = (fp as u64).wrapping_add(0);
		v164 = a5.wrapping_sub(v163);
		v165 = add64(v162, splat64(v164 as u64));
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = i44203ce197fff58d(cx, fp.wrapping_add(4096), v20, a0, a1, v23);
			{ let v = v24; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v20, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
			v26 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
				v38 = i8a48bb2dfd1298a6(cx, fp.wrapping_add(4096), v31, a0, v37);
				v40 = sub_r(R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31))))))), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1232u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32)).0[r], vdupq_n_u32(31))))))));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia111bcb25823e3c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v52: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v111: R<1>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = clt_r(a0, splat(128u32 as u32));
				v30 = and_r(v6, v29);
				v31 = any(&v30);
				if v31 {
					sta_u32(a1, v30, a0);
					(v40, v41) = (v30, 1u32);
					break 'b6;
				} else {
					(v40, v41) = (v9, v12);
					break 'b6;
				}
			}
			v42 = bic_r(v6, v40);
			v43 = any(&v42);
			if v43 {
				'b11: {
					v46 = clt_r(a0, splat(2048u32 as u32));
					v47 = and_r(v42, v46);
					v48 = any(&v47);
					if v48 {
						v52 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
						sta_u32(a1, v47, orr_r(v52, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
						v58 = bsl_r(v47, splat(2u32 as u32), splat(v41 as u32));
						v59 = orr_r(v40, v47);
						(v62, v63) = (v59, v58);
						break 'b11;
					} else {
						(v62, v63) = (v40, splat(v41 as u32));
						break 'b11;
					}
				}
				v64 = bic_r(v42, v62);
				v65 = any(&v64);
				if v65 {
					'b16: {
						v68 = clt_r(a0, splat(65536u32 as u32));
						v69 = and_r(v64, v68);
						v70 = any(&v69);
						if v70 {
							v74 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
							v79 = orr_r(v74, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
							sta_u32(a1, v69, orr_r(v79, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
							v85 = bsl_r(v69, splat(3u32 as u32), v63);
							v86 = orr_r(v62, v69);
							(v89, v90) = (v86, v85);
							break 'b16;
						} else {
							(v89, v90) = (v62, v63);
							break 'b16;
						}
					}
					v91 = bic_r(v64, v89);
					v92 = any(&v91);
					if v92 {
						v95 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
						v100 = orr_r(v95, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						v105 = orr_r(v100, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
						sta_u32(a1, v91, orr_r(v105, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))));
						v111 = bsl_r(v91, splat(4u32 as u32), v90);
						v35 = v111;
						break 'b5;
					} else {
						v35 = v90;
						break 'b5;
					}
				} else {
					v35 = v63;
					break 'b5;
				}
			} else {
				v35 = splat(v41 as u32);
				break 'b5;
			}
		} else {
			v33 = i4c82e8f547e8d7f8(cx, fp.wrapping_add(0), v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13a8aa3e2c27b39(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i165d304bd4e945d6(cx, fp.wrapping_add(9216), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i935a3591db2a4e9b(cx, fp.wrapping_add(10752), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia159b13efcc5ed9d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ldg_u32_o((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i95c6d5d6e86f85a3(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1898a2b3de77cfd(cx: Cx) {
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
	i7ca9e0d3caaa617f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia19822c13d985bf6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, 0u32, splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(splat(v19 as u32), v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v19.wrapping_mul(16u32)) as u64)) as u64)), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v44 = v19.wrapping_add(1u32);
							(v18, v19, v20) = (v27, v44, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i82a11ea577231726(cx, fp.wrapping_add(0), v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1b53adeedcc0021(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = id7a00d2fb4033c0b(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = iffaf4da11e838f17(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1eed331d1a776bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v396: bool;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v475: R<2>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v411: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v496: R<2>;
	let mut v497: u64;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: bool;
	let mut v504: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v419: R<1>;
	let mut v526: R<2>;
	let mut v530: R<2>;
	let mut v505: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: bool;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v431: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: u64;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v243: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v563: R<2>;
	let mut v567: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v452: R<1>;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v640: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v578: bool;
	let mut v643: R<2>;
	let mut v644: u64;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v641: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v668: bool;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v605: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v689: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v326: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v698: R<1>;
	let mut v700: R<1>;
	let mut v703: R<1>;
	let mut v751: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v626: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: bool;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v708: R<1>;
	let mut v710: R<1>;
	let mut v713: R<1>;
	let mut v766: R<2>;
	let mut v767: u64;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v775: R<2>;
	let mut v779: R<2>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v802: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v727: R<1>;
	let mut v728: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v925: R<1>;
	let mut v926: u32;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v734: R<1>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v816: u64;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v930: bool;
	let mut v824: R<2>;
	let mut v828: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: bool;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v837: R<1>;
	let mut v838: u32;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: bool;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v842: bool;
	let mut v951: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: bool;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v958: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v964: R<1>;
	let mut v863: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v974: R<1>;
	let mut v874: R<1>;
	let mut v876: R<1>;
	let mut v879: R<1>;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v979: R<1>;
	let mut v981: R<1>;
	let mut v984: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v985: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v1005: u32;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v920: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (l64(a0)[first(&v3) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = (l64(a3)[first(&v3) & 7] as u64);
		v38 = eq64(a3, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = orr_r(v35, v39);
		v41 = any(&v40);
		if v41 {
			v43 = add64(a0, splat64(184u64 as u64));
			v44 = lda_u64(v43, v3);
			v45 = add64(a0, splat64(176u64 as u64));
			v46 = lda_u64(v45, v3);
			v50 = lda_u32_o(add64(v46, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v51 = idebbd5fad8a1e61e(cx, fp.wrapping_add(37888), v3, v44, v50);
			v53 = ceq_r(v51, splat(4294967295u32 as u32));
			v54 = and_r(v3, v53);
			v55 = bic_r(v3, v54);
			v56 = any(&v55);
			if v56 {
				'b10: {
					v62 = lda_u64(v45, v55);
					v64 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v66 = lda_u32_o(add64(v62, v64), v55);
					v70 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v66.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b13: {
							v75 = lda_u64(v45, v71);
							v77 = lda_u32_o(add64(v75, v64), v71);
							v79 = and_r(R(core::array::from_fn(|r| vshlq_u32(v77.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v80 = add64(a0, splat64(192u64 as u64));
							v81 = lda_u64(v80, v71);
							v82 = lda_u64(v80, v71);
							v83 = add64(a0, splat64(200u64 as u64));
							v84 = lda_u32(v83, v71);
							v86 = lda_u32_o(add64(v82, splat64(324u64 as u64)), v71);
							v93 = lda_u32_o(add64(v81, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v86, v84), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v95 = ic5d66a0d2e8cc63d(cx, fp.wrapping_add(37888), v71, a0, v51, v79, v93);
							v96 = lda_u64(v43, v71);
							v97 = add64(a0, splat64(208u64 as u64));
							v98 = if46f4198d99b8321(cx, fp.wrapping_add(37888), v71, v96, v97, v51);
							v100 = ceq_r(v95, splat(4294967295u32 as u32));
							v101 = and_r(v71, v100);
							v102 = any(&v101);
							if v102 {
								'b16: {
									v112 = cne_r(v98, splat(4294967295u32 as u32));
									v113 = and_r(v101, v112);
									v114 = bic_r(v101, v112);
									v115 = any(&v113);
									if v115 {
										v123 = i7abc50b95f9e9e71(cx, fp.wrapping_add(37888), v113, a0, a1, v98, a2, a3, a4, splat(0u32 as u32));
										v126 = v123;
										break 'b16;
									} else {
										v126 = splat(v14 as u32);
										break 'b16;
									}
								}
								v128 = bsl_r(v101, bsl_r(v114, splat(0u32 as u32), v126), splat(0u32 as u32));
								v129 = orr_r(v54, v101);
								(v118, v119) = (v129, v128);
								break 'b13;
							} else {
								(v118, v119) = (v54, splat(0u32 as u32));
								break 'b13;
							}
						}
						v120 = bic_r(v71, v118);
						v121 = any(&v120);
						if v121 {
							v131 = lda_u64(v45, v120);
							v133 = lda_u32_o(add64(v131, v64), v120);
							v136 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v133.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v137 = lda_u64(v43, v120);
							v144 = lda_u32_o(add64(v137, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v51), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v120);
							v145 = ceq_r(v144, splat(4294967295u32 as u32));
							v147 = and_r(v136, v145);
							v148 = and_r(v120, v147);
							v149 = bsl_r(v148, splat(0u32 as u32), v119);
							v150 = orr_r(v118, v148);
							v151 = bic_r(v120, v150);
							v152 = any(&v151);
							if v152 {
								'b33: {
									v155 = v136;
									v156 = and_r(v151, v155);
									v157 = bic_r(v151, v155);
									v158 = any(&v156);
									if v158 {
										v161 = v145;
										v162 = bic_r(v156, v161);
										v163 = any(&v162);
										if v163 {
											'b47: {
												v180 = fla((fp as u64).wrapping_add(43776), 80);
												v181 = (l64(a0)[first(&v162) & 7] as u64);
												v183 = eq64(a0, splat64(v181 as u64));
												v184 = bic_r(v162, v183);
												v185 = any(&v184);
												if v185 {
													ibf8242a6f9f59cd7(cx, fp.wrapping_add(47104), v162, a0, v144);
													v189 = fla((fp as u64).wrapping_add(55808), 80);
													cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v162, 80);
													break 'b47;
												} else {
													iab01d58d32b19110(cx, fp.wrapping_add(47104), v162, v181, v144);
													v193 = fla((fp as u64).wrapping_add(55808), 80);
													cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v162, 80);
													break 'b47;
												}
											}
											v197 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v198 = bsl_r(v162, v197, splat(0u32 as u32));
											v166 = v198;
											break 'b33;
										} else {
											v166 = splat(0u32 as u32);
											break 'b33;
										}
									} else {
										v166 = splat(v14 as u32);
										break 'b33;
									}
								}
								'b48: {
									v167 = bsl_r(v157, splat(0u32 as u32), v166);
									v168 = lda_u64(v43, v151);
									v169 = if46f4198d99b8321(cx, fp.wrapping_add(37888), v151, v168, v97, v51);
									v170 = lda_u64(v45, v151);
									v172 = lda_u32_o(add64(v170, v64), v151);
									v175 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v176 = v175;
									v177 = and_r(v151, v176);
									v178 = any(&v177);
									if v178 {
										v200 = lda_u64(v80, v177);
										v201 = lda_u64(v80, v177);
										v202 = lda_u32(v83, v177);
										v204 = lda_u32_o(add64(v201, splat64(324u64 as u64)), v177);
										v211 = lda_u32_o(add64(v200, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v204, v202), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v177);
										v214 = bsl_r(v177, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v211.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v175);
										v217 = v214;
										break 'b48;
									} else {
										v217 = v175;
										break 'b48;
									}
								}
								'b60: {
									v218 = fla((fp as u64).wrapping_add(12544), 376);
									v219 = fla((fp as u64).wrapping_add(24576), 376);
									v220 = (l64(a0)[first(&v151) & 7] as u64);
									v222 = eq64(a0, splat64(v220 as u64));
									v223 = bic_r(v151, v222);
									v224 = any(&v223);
									if v224 {
										iecad2976c8a1162a(cx, fp.wrapping_add(37888), v151, a0, a1, v51, v95);
										v227 = fla((fp as u64).wrapping_add(73216), 376);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(73216), &v151, 376);
										break 'b60;
									} else {
										i0f968c0764d4e5dd(cx, fp.wrapping_add(37888), v151, v220, a1, v51, v95);
										v231 = fla((fp as u64).wrapping_add(73216), 376);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(73216), &v151, 376);
										break 'b60;
									}
								}
								cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24576), &v151, 376);
								ia4fd35f6ec01cfc8(cx, fp.wrapping_add(37888), v151, a0, v218, a1, v51, v169);
								v236 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v151, v218);
								(v238, v239, v240, v241, v242) = (v151, v236, v150, splat(0u32 as u32), v149);
								'l66: loop {
									'b83: {
										v243 = any(&v238);
										if v243 {
											v252 = cne_r(v239, splat(4294967295u32 as u32));
											v253 = and_r(v238, v252);
											v254 = any(&v253);
											if v254 {
												'b99: {
													v257 = and_r(v253, v155);
													v258 = any(&v257);
													if v258 {
														'b108: {
															v261 = cge_r(v239, v167);
															v262 = v261;
															v263 = bic_r(v257, v262);
															v264 = any(&v263);
															if v264 {
																v274 = i23771b1dc3931830(cx, fp.wrapping_add(37888), v263, a0, v144, v239);
																v276 = bsl_r(v263, ceq_r(v274, R([vdupq_n_u32(0); 1])), v261);
																v279 = v276;
																break 'b108;
															} else {
																v279 = v261;
																break 'b108;
															}
														}
														v280 = bsl_r(v257, v279, v136);
														v267 = v280;
														break 'b99;
													} else {
														v267 = v136;
														break 'b99;
													}
												}
												'b119: {
													v268 = v267;
													v269 = and_r(v253, v268);
													v270 = bic_r(v253, v269);
													v271 = bic_r(v270, v240);
													v272 = any(&v271);
													if v272 {
														v282 = ia543d557cacd7426(cx, fp.wrapping_add(37888), v271, a0, a1, v51, v95, v239);
														v284 = ceq_r(v282, R([vdupq_n_u32(0); 1]));
														v285 = and_r(v271, v284);
														v286 = orr_r(v269, v285);
														v287 = bic_r(v271, v286);
														v288 = bic_r(v287, v240);
														v289 = any(&v288);
														if v289 {
															'b134: {
																v298 = cne_r(v169, splat(4294967295u32 as u32));
																v299 = v298;
																v300 = and_r(v288, v299);
																v301 = any(&v300);
																if v301 {
																	v304 = lda_u64(v43, v300);
																	v305 = i77e38f9a0530ed2f(cx, fp.wrapping_add(37888), v300, a0, v304, v97, v51, v169, v95, v239, v217);
																	v307 = bsl_r(v300, ceq_r(v305, R([vdupq_n_u32(0); 1])), v298);
																	v310 = v307;
																	break 'b134;
																} else {
																	v310 = v298;
																	break 'b134;
																}
															}
															v311 = v310;
															v312 = and_r(v288, v311);
															v313 = orr_r(v286, v312);
															v314 = bic_r(v288, v313);
															v315 = bic_r(v314, v240);
															v316 = any(&v315);
															if v316 {
																v318 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v315, a0, a1, v239, splat((1i64 as i32) as u32), a3, a4, v241);
																v319 = bsl_r(v315, v318, v241);
																if a2 {
																	v322 = bsl_r(v315, v318, v242);
																	v323 = orr_r(v240, v315);
																	(v292, v293, v294) = (v323, v319, v322);
																	break 'b119;
																} else {
																	(v292, v293, v294) = (v240, v319, v242);
																	break 'b119;
																}
															} else {
																(v292, v293, v294) = (v240, v241, v242);
																break 'b119;
															}
														} else {
															(v292, v293, v294) = (v240, v241, v242);
															break 'b119;
														}
													} else {
														(v292, v293, v294) = (v240, v241, v242);
														break 'b119;
													}
												}
												v295 = bic_r(v253, v292);
												v296 = any(&v295);
												if v296 {
													v326 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v295, v218);
													(v238, v239, v240, v241, v242) = (v295, v326, v292, v293, v294);
													continue 'l66;
												} else {
													(v245, v246, v247) = (v292, v293, v294);
													break 'b83;
												}
											} else {
												(v245, v246, v247) = (v240, v241, v242);
												break 'b83;
											}
										} else {
											(v245, v246, v247) = (v240, v241, v242);
											break 'b83;
										}
									}
									v248 = bic_r(v151, v245);
									v249 = any(&v248);
									if v249 {
										'b111: {
											v330 = cne_r(v169, splat(4294967295u32 as u32));
											v331 = and_r(v248, v330);
											v332 = bic_r(v248, v330);
											v333 = any(&v331);
											if v333 {
												v336 = i7abc50b95f9e9e71(cx, fp.wrapping_add(37888), v331, a0, a1, v169, a2, a3, a4, v246);
												v339 = v336;
												break 'b111;
											} else {
												v339 = splat(v14 as u32);
												break 'b111;
											}
										}
										v341 = bsl_r(v248, bsl_r(v332, v246, v339), v247);
										v342 = orr_r(v245, v248);
										(v105, v106, v107) = (v342, v341, v246);
										break 'b10;
									} else {
										(v105, v106, v107) = (v245, v247, v246);
										break 'b10;
									}
								}
							} else {
								(v105, v106, v107) = (v150, v149, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v105, v106, v107) = (v118, v119, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v105, v106, v107) = (v54, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v108 = bic_r(v55, v105);
				v109 = any(&v108);
				if v109 {
					'b25: {
						v344 = lda_u64(v43, v108);
						v345 = add64(a0, splat64(208u64 as u64));
						v346 = i5d583e901cbdaf14(cx, fp.wrapping_add(37888), v108, v344, v345, v51);
						v348 = cne_r(v346, splat(4294967295u32 as u32));
						v349 = and_r(v108, v348);
						v350 = any(&v349);
						if v350 {
							v353 = fla((fp as u64).wrapping_add(37888), 56);
							cpy(at((fp as u64).wrapping_add(37888), iota(0), 56), l64(v345), &v349, 56);
							v355 = fla((fp as u64).wrapping_add(37896), 56);
							v356 = ld_u64(((fp as u64).wrapping_add(37896)) as *const u8, iota(0), 56);
							v361 = lda_u32_o(add64(v356, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v346)), R([vdupq_n_u32(0); 1]))), v349);
							v362 = i2173fd8670a20b58(cx, fp.wrapping_add(37888), v349, v345, v346);
							v364 = cge_r(v361, v362);
							v365 = and_r(v349, v364);
							v366 = bsl_r(v365, splat(0u32 as u32), v106);
							v367 = orr_r(v105, v365);
							v368 = bic_r(v349, v367);
							v369 = any(&v368);
							if v369 {
								v378 = fla((fp as u64).wrapping_add(43520), 56);
								cpy(at((fp as u64).wrapping_add(43520), iota(0), 56), l64(v345), &v368, 56);
								v380 = ld_u64(((fp as u64).wrapping_add(43520)) as *const u8, iota(0), 56);
								v381 = fla((fp as u64).wrapping_add(43552), 56);
								v382 = ld_u32(((fp as u64).wrapping_add(43552)) as *const u8, iota(0), 56);
								v387 = lda_u32_o(add64(v380, mul64(cat_w(add_r(v382, v346), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v368);
								v388 = idc409084c52b5dc6(cx, fp.wrapping_add(46080), v368, a0, v387);
								(v391, v392, v393, v394, v395) = (v368, v361, v367, v107, v366);
								'l28: loop {
									'b44: {
										v396 = any(&v391);
										if v396 {
											v406 = clt_r(v392, v362);
											v407 = and_r(v391, v406);
											v408 = any(&v407);
											if v408 {
												'b56: {
													v411 = i7078b09201ec8cd3(cx, fp.wrapping_add(37888), v407, a0);
													v413 = ne64(v411, splat64(0u64 as u64));
													v414 = and_r(v407, v413);
													v415 = any(&v414);
													if v415 {
														{ let a = l64(add64(v411, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v414); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b56;
													} else {
														break 'b56;
													}
												}
												'b69: {
													v422 = i5e80ac54a7ac311b(cx, fp.wrapping_add(37888), v407, a0, a1, v388, v392);
													v424 = ceq_r(v422, R([vdupq_n_u32(0); 1]));
													v425 = and_r(v407, v424);
													v426 = bic_r(v407, v425);
													v427 = bic_r(v426, v393);
													v428 = any(&v427);
													if v428 {
														v431 = lda_u64(add64(v388, splat64(600u64 as u64)), v427);
														v437 = lda_u32(add64(v388, add64(v431, cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 1])))), v427);
														v438 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v427, a0, a1, v392, v437, a3, a4, v394);
														v439 = bsl_r(v427, v438, v394);
														if a2 {
															v448 = bsl_r(v427, v438, v395);
															v449 = orr_r(v393, v427);
															(v442, v443, v444) = (v449, v439, v448);
															break 'b69;
														} else {
															(v442, v443, v444) = (v393, v439, v395);
															break 'b69;
														}
													} else {
														(v442, v443, v444) = (v393, v394, v395);
														break 'b69;
													}
												}
												v445 = bic_r(v407, v442);
												v446 = any(&v445);
												if v446 {
													v452 = add_r(v392, splat(1u32 as u32));
													(v391, v392, v393, v394, v395) = (v445, v452, v442, v443, v444);
													continue 'l28;
												} else {
													(v398, v399, v400) = (v442, v443, v444);
													break 'b44;
												}
											} else {
												(v398, v399, v400) = (v393, v394, v395);
												break 'b44;
											}
										} else {
											(v398, v399, v400) = (v393, v394, v395);
											break 'b44;
										}
									}
									v401 = bic_r(v368, v398);
									v402 = bsl_r(v401, v399, v400);
									v403 = orr_r(v398, v401);
									(v372, v373, v374) = (v403, v402, v399);
									break 'b25;
								}
							} else {
								(v372, v373, v374) = (v367, v366, v107);
								break 'b25;
							}
						} else {
							(v372, v373, v374) = (v105, v106, v107);
							break 'b25;
						}
					}
					v375 = bic_r(v108, v372);
					v376 = any(&v375);
					if v376 {
						v455 = fla((fp as u64).wrapping_add(37888), 56);
						cpy(at((fp as u64).wrapping_add(37888), iota(0), 56), l64(v345), &v375, 56);
						v457 = fla((fp as u64).wrapping_add(37928), 56);
						v458 = ld_u32(((fp as u64).wrapping_add(37928)) as *const u8, iota(0), 56);
						v459 = cle_r(v458, splat(1u32 as u32));
						v460 = v459;
						v461 = bic_r(v375, v460);
						v462 = fla((fp as u64).wrapping_add(37932), 56);
						v463 = ld_u32(((fp as u64).wrapping_add(37932)) as *const u8, iota(0), 56);
						v467 = ceq_r(orr_r(v459, ceq_r(v463, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v468 = and_r(v375, v467);
						v469 = bsl_r(v468, splat(0u32 as u32), v373);
						v470 = orr_r(v372, v468);
						v471 = bic_r(v375, v470);
						v472 = any(&v471);
						if v472 {
							'b53: {
								v475 = lda_u64(v43, v471);
								v476 = mul_r(splat(8u32 as u32), v51);
								v482 = lda_u32_o(add64(v475, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v483 = lda_u64(v43, v471);
								v489 = lda_u32_o(add64(v483, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v476, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v471);
								v490 = ceq_r(v482, splat(4294967295u32 as u32));
								v491 = v490;
								v492 = bic_r(v471, v491);
								v493 = any(&v492);
								if v493 {
									'b57: {
										v496 = fla((fp as u64).wrapping_add(43776), 80);
										v497 = (l64(a0)[first(&v492) & 7] as u64);
										v499 = eq64(a0, splat64(v497 as u64));
										v500 = bic_r(v492, v499);
										v501 = any(&v500);
										if v501 {
											ibf8242a6f9f59cd7(cx, fp.wrapping_add(47104), v492, a0, v482);
											v526 = fla((fp as u64).wrapping_add(55808), 80);
											cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v492, 80);
											break 'b57;
										} else {
											iab01d58d32b19110(cx, fp.wrapping_add(47104), v492, v497, v482);
											v530 = fla((fp as u64).wrapping_add(55808), 80);
											cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v492, 80);
											break 'b57;
										}
									}
									v534 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v535 = bsl_r(v492, v534, splat(0u32 as u32));
									v504 = v535;
									break 'b53;
								} else {
									v504 = splat(0u32 as u32);
									break 'b53;
								}
							}
							'b65: {
								v505 = lda_u64(v45, v471);
								v507 = lda_u32_o(add64(v505, v64), v471);
								v511 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v507.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v512 = bic_r(v471, v511);
								v514 = bsl_r(v512, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v515 = i505af85516e7e10f(cx, fp.wrapping_add(37888), v471, a0);
								v516 = v514;
								v517 = i08cf8dc8aeaf21e9(cx, fp.wrapping_add(37888), v471, v345, v516, v515);
								v518 = sub_r(R([vdupq_n_u32(0); 1]), v516);
								v519 = i08cf8dc8aeaf21e9(cx, fp.wrapping_add(37888), v471, v345, v518, v515);
								v521 = ceq_r(v489, splat(4294967295u32 as u32));
								v522 = and_r(v471, v521);
								v523 = any(&v522);
								if v523 {
									v539 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
									v540 = and_r(v522, v539);
									v541 = bsl_r(v540, splat(0u32 as u32), v469);
									v542 = orr_r(v470, v540);
									v543 = bic_r(v522, v542);
									v544 = any(&v543);
									if v544 {
										'b78: {
											v553 = fla((fp as u64).wrapping_add(12800), 376);
											v554 = fla((fp as u64).wrapping_add(24832), 376);
											v555 = (l64(a0)[first(&v543) & 7] as u64);
											v557 = eq64(a0, splat64(v555 as u64));
											v558 = bic_r(v543, v557);
											v559 = any(&v558);
											if v559 {
												ie6bed36d1c06fbc8(cx, fp.wrapping_add(37888), v543, a0, v482);
												v563 = fla((fp as u64).wrapping_add(55808), 376);
												cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(55808), &v543, 376);
												break 'b78;
											} else {
												i94f50d20b0a459f9(cx, fp.wrapping_add(37888), v543, v555, v482);
												v567 = fla((fp as u64).wrapping_add(55808), 376);
												cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(55808), &v543, 376);
												break 'b78;
											}
										}
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24832), &v543, 376);
										v571 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v543, v553);
										(v573, v574, v575, v576, v577) = (v543, v571, v542, v374, v541);
										'l84: loop {
											'b104: {
												v578 = any(&v573);
												if v578 {
													v588 = cne_r(v574, splat(4294967295u32 as u32));
													v589 = and_r(v573, v588);
													v590 = any(&v589);
													if v590 {
														'b120: {
															v593 = ia543d557cacd7426(cx, fp.wrapping_add(37888), v589, a0, a1, v51, v482, v574);
															v594 = ceq_r(v593, R([vdupq_n_u32(0); 1]));
															v595 = v594;
															v596 = bic_r(v589, v595);
															v597 = any(&v596);
															if v597 {
																v600 = i408ab60c8b013a65(cx, fp.wrapping_add(37888), v596, a0, a1, v51, v574, (-1i64 as i32));
																v602 = bsl_r(v596, ceq_r(v600, R([vdupq_n_u32(0); 1])), v594);
																v605 = v602;
																break 'b120;
															} else {
																v605 = v594;
																break 'b120;
															}
														}
														'b137: {
															v606 = v605;
															v607 = and_r(v589, v606);
															v608 = bic_r(v589, v607);
															v609 = bic_r(v608, v575);
															v610 = any(&v609);
															if v610 {
																v612 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v609, a0, a1, v574, v518, a3, a4, v576);
																v613 = bsl_r(v609, v612, v576);
																if a2 {
																	v622 = bsl_r(v609, v612, v577);
																	v623 = orr_r(v575, v609);
																	(v616, v617, v618) = (v623, v613, v622);
																	break 'b137;
																} else {
																	(v616, v617, v618) = (v575, v613, v577);
																	break 'b137;
																}
															} else {
																(v616, v617, v618) = (v575, v576, v577);
																break 'b137;
															}
														}
														v619 = bic_r(v589, v616);
														v620 = any(&v619);
														if v620 {
															v626 = iff322a4aee70ec69(cx, fp.wrapping_add(37888), v619, v553);
															(v573, v574, v575, v576, v577) = (v619, v626, v616, v617, v618);
															continue 'l84;
														} else {
															(v580, v581, v582) = (v616, v617, v618);
															break 'b104;
														}
													} else {
														(v580, v581, v582) = (v575, v576, v577);
														break 'b104;
													}
												} else {
													(v580, v581, v582) = (v575, v576, v577);
													break 'b104;
												}
											}
											v583 = bic_r(v543, v580);
											v584 = bsl_r(v583, v581, v582);
											v585 = orr_r(v580, v583);
											(v547, v548, v549) = (v585, v581, v584);
											break 'b65;
										}
									} else {
										(v547, v548, v549) = (v542, v374, v541);
										break 'b65;
									}
								} else {
									(v547, v548, v549) = (v470, v374, v469);
									break 'b65;
								}
							}
							v550 = bic_r(v471, v547);
							v551 = any(&v550);
							if v551 {
								'b87: {
									v629 = i7078b09201ec8cd3(cx, fp.wrapping_add(37888), v550, a0);
									v630 = v517;
									v631 = and_r(v550, v630);
									v632 = bic_r(v550, v630);
									v633 = any(&v631);
									if v633 {
										v636 = bic_r(v631, v521);
										v637 = any(&v636);
										if v637 {
											'b105: {
												v643 = fla((fp as u64).wrapping_add(43776), 80);
												v644 = (l64(a0)[first(&v636) & 7] as u64);
												v646 = eq64(a0, splat64(v644 as u64));
												v647 = bic_r(v636, v646);
												v648 = any(&v647);
												if v648 {
													ibf8242a6f9f59cd7(cx, fp.wrapping_add(47104), v636, a0, v489);
													v652 = fla((fp as u64).wrapping_add(55808), 80);
													cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v636, 80);
													break 'b105;
												} else {
													iab01d58d32b19110(cx, fp.wrapping_add(47104), v636, v644, v489);
													v656 = fla((fp as u64).wrapping_add(55808), 80);
													cpyb((fp as u64).wrapping_add(43776), (fp as u64).wrapping_add(55808), &v636, 80);
													break 'b105;
												}
											}
											v660 = ld_u32(((fp as u64).wrapping_add(43776).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v661 = bsl_r(v636, v660, splat(0u32 as u32));
											v640 = v661;
											break 'b87;
										} else {
											v640 = splat(0u32 as u32);
											break 'b87;
										}
									} else {
										v640 = splat(v14 as u32);
										break 'b87;
									}
								}
								v641 = bsl_r(v632, v504, v640);
								(v663, v664, v665, v666, v667) = (v550, v504, v547, v548, v549);
								'l96: loop {
									'b116: {
										v668 = any(&v663);
										if v668 {
											v677 = clt_r(v664, v641);
											v678 = and_r(v663, v677);
											v679 = any(&v678);
											if v679 {
												'b131: {
													v683 = ne64(v629, splat64(0u64 as u64));
													v684 = and_r(v678, v683);
													v685 = any(&v684);
													if v685 {
														{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v684); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b131;
													} else {
														break 'b131;
													}
												}
												'b145: {
													v692 = i23771b1dc3931830(cx, fp.wrapping_add(37888), v678, a0, v489, v664);
													v693 = ceq_r(v692, R([vdupq_n_u32(0); 1]));
													v694 = v693;
													v695 = bic_r(v678, v694);
													v696 = any(&v695);
													if v696 {
														v698 = ia543d557cacd7426(cx, fp.wrapping_add(37888), v695, a0, a1, v51, v489, v664);
														v700 = bsl_r(v695, ceq_r(v698, R([vdupq_n_u32(0); 1])), v693);
														v703 = v700;
														break 'b145;
													} else {
														v703 = v693;
														break 'b145;
													}
												}
												'b155: {
													v704 = v703;
													v705 = bic_r(v678, v704);
													v706 = any(&v705);
													if v706 {
														v708 = i408ab60c8b013a65(cx, fp.wrapping_add(37888), v705, a0, a1, v51, v664, (1i64 as i32));
														v710 = bsl_r(v705, ceq_r(v708, R([vdupq_n_u32(0); 1])), v703);
														v713 = v710;
														break 'b155;
													} else {
														v713 = v703;
														break 'b155;
													}
												}
												'b167: {
													v714 = v713;
													v715 = and_r(v678, v714);
													v716 = bic_r(v678, v715);
													v717 = bic_r(v716, v665);
													v718 = any(&v717);
													if v718 {
														v720 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v717, a0, a1, v664, v516, a3, a4, v666);
														v721 = bsl_r(v717, v720, v666);
														if a2 {
															v730 = bsl_r(v717, v720, v667);
															v731 = orr_r(v665, v717);
															(v724, v725, v726) = (v731, v721, v730);
															break 'b167;
														} else {
															(v724, v725, v726) = (v665, v721, v667);
															break 'b167;
														}
													} else {
														(v724, v725, v726) = (v665, v666, v667);
														break 'b167;
													}
												}
												v727 = bic_r(v678, v724);
												v728 = any(&v727);
												if v728 {
													v734 = add_r(v664, splat(1u32 as u32));
													(v663, v664, v665, v666, v667) = (v727, v734, v724, v725, v726);
													continue 'l96;
												} else {
													(v670, v671, v672) = (v724, v725, v726);
													break 'b116;
												}
											} else {
												(v670, v671, v672) = (v665, v666, v667);
												break 'b116;
											}
										} else {
											(v670, v671, v672) = (v665, v666, v667);
											break 'b116;
										}
									}
									v673 = bic_r(v550, v670);
									v674 = any(&v673);
									if v674 {
										v739 = orr_r(v490, ceq_r(v519, R([vdupq_n_u32(0); 1])));
										v740 = and_r(v673, v739);
										v741 = bsl_r(v740, v671, v672);
										v742 = orr_r(v670, v740);
										v743 = bic_r(v673, v742);
										v744 = any(&v743);
										if v744 {
											(v749, v750) = (v743, v489);
											'l140: loop {
												'b154: {
													v751 = any(&v749);
													if v751 {
														v758 = cne_r(v750, splat(4294967295u32 as u32));
														v761 = and_r(v758, cne_r(v750, v482));
														v762 = and_r(v749, v761);
														v763 = any(&v762);
														if v763 {
															'b162: {
																v766 = fla((fp as u64).wrapping_add(13312), 80);
																v767 = (l64(a0)[first(&v762) & 7] as u64);
																v769 = eq64(a0, splat64(v767 as u64));
																v770 = bic_r(v762, v769);
																v771 = any(&v770);
																if v771 {
																	ibf8242a6f9f59cd7(cx, fp.wrapping_add(37888), v762, a0, v750);
																	v775 = fla((fp as u64).wrapping_add(46592), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46592), &v762, 80);
																	break 'b162;
																} else {
																	iab01d58d32b19110(cx, fp.wrapping_add(37888), v762, v767, v750);
																	v779 = fla((fp as u64).wrapping_add(46592), 80);
																	cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46592), &v762, 80);
																	break 'b162;
																}
															}
															v783 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v784 = bsl_r(v762, v783, v750);
															v785 = bic_r(v762, v742);
															(v749, v750) = (v785, v784);
															continue 'l140;
														} else {
															break 'b154;
														}
													} else {
														break 'b154;
													}
												}
												'b164: {
													v754 = ceq_r(v750, v482);
													v755 = and_r(v743, v754);
													v756 = any(&v755);
													if v756 {
														v787 = bsl_r(v755, v489, v750);
														(v796, v797, v798, v799, v800, v801) = (v755, v787, splat(v14 as u32), v742, v671, v741);
														'l163: loop {
															'b176: {
																v802 = any(&v796);
																if v802 {
																	v809 = cne_r(v797, v482);
																	v810 = and_r(v796, v809);
																	v811 = any(&v810);
																	if v811 {
																		'b182: {
																			v814 = fla((fp as u64).wrapping_add(13312), 80);
																			v815 = fla((fp as u64).wrapping_add(15872), 80);
																			v816 = (l64(a0)[first(&v810) & 7] as u64);
																			v818 = eq64(a0, splat64(v816 as u64));
																			v819 = bic_r(v810, v818);
																			v820 = any(&v819);
																			if v820 {
																				ibf8242a6f9f59cd7(cx, fp.wrapping_add(37888), v810, a0, v797);
																				v824 = fla((fp as u64).wrapping_add(46592), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46592), &v810, 80);
																				break 'b182;
																			} else {
																				iab01d58d32b19110(cx, fp.wrapping_add(37888), v810, v816, v797);
																				v828 = fla((fp as u64).wrapping_add(46592), 80);
																				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46592), &v810, 80);
																				break 'b182;
																			}
																		}
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v810, 80);
																		v833 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v834 = bsl_r(v810, v833, v798);
																		v835 = i139457cbe751d7ee(cx, fp.wrapping_add(37888), v810, v814);
																		(v837, v838, v839, v840, v841) = (v810, 0u32, v799, v800, v801);
																		'l186: loop {
																			'b194: {
																				v842 = any(&v837);
																				if v842 {
																					v851 = clt_r(splat(v838 as u32), v835);
																					v852 = and_r(v837, v851);
																					v853 = any(&v852);
																					if v853 {
																						'b200: {
																							v857 = ne64(v629, splat64(0u64 as u64));
																							v858 = and_r(v852, v857);
																							v859 = any(&v858);
																							if v859 {
																								{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v858); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																								break 'b200;
																							} else {
																								break 'b200;
																							}
																						}
																						'b206: {
																							v866 = ia3bce41a6a846d98(cx, fp.wrapping_add(37888), v852, a0, v814, splat(v838 as u32));
																							v867 = ceq_r(v866, splat(4294967295u32 as u32));
																							v869 = orr_r(v867, cge_r(v866, v504));
																							v870 = v869;
																							v871 = bic_r(v852, v870);
																							v872 = any(&v871);
																							if v872 {
																								v874 = i23771b1dc3931830(cx, fp.wrapping_add(37888), v871, a0, v834, v866);
																								v876 = bsl_r(v871, ceq_r(v874, R([vdupq_n_u32(0); 1])), v869);
																								v879 = v876;
																								break 'b206;
																							} else {
																								v879 = v869;
																								break 'b206;
																							}
																						}
																						'b212: {
																							v880 = v879;
																							v881 = bic_r(v852, v880);
																							v882 = any(&v881);
																							if v882 {
																								v884 = ia543d557cacd7426(cx, fp.wrapping_add(37888), v881, a0, a1, v51, v482, v866);
																								v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 1])), v879);
																								v889 = v886;
																								break 'b212;
																							} else {
																								v889 = v879;
																								break 'b212;
																							}
																						}
																						'b220: {
																							v890 = v889;
																							v891 = bic_r(v852, v890);
																							v892 = any(&v891);
																							if v892 {
																								v894 = i408ab60c8b013a65(cx, fp.wrapping_add(37888), v891, a0, a1, v51, v866, (-1i64 as i32));
																								v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 1])), v889);
																								v899 = v896;
																								break 'b220;
																							} else {
																								v899 = v889;
																								break 'b220;
																							}
																						}
																						'b227: {
																							v900 = v899;
																							v901 = and_r(v852, v900);
																							v902 = bic_r(v852, v901);
																							v903 = bic_r(v902, v839);
																							v904 = any(&v903);
																							if v904 {
																								v906 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v903, a0, a1, v866, v518, a3, a4, v840);
																								v907 = bsl_r(v903, v906, v840);
																								if a2 {
																									v916 = bsl_r(v903, v906, v841);
																									v917 = orr_r(v839, v903);
																									(v910, v911, v912) = (v917, v907, v916);
																									break 'b227;
																								} else {
																									(v910, v911, v912) = (v839, v907, v841);
																									break 'b227;
																								}
																							} else {
																								(v910, v911, v912) = (v839, v840, v841);
																								break 'b227;
																							}
																						}
																						v913 = bic_r(v852, v910);
																						v914 = any(&v913);
																						if v914 {
																							v920 = v838.wrapping_add(1u32);
																							(v837, v838, v839, v840, v841) = (v913, v920, v910, v911, v912);
																							continue 'l186;
																						} else {
																							(v844, v845, v846) = (v910, v911, v912);
																							break 'b194;
																						}
																					} else {
																						(v844, v845, v846) = (v839, v840, v841);
																						break 'b194;
																					}
																				} else {
																					(v844, v845, v846) = (v839, v840, v841);
																					break 'b194;
																				}
																			}
																			v847 = bic_r(v810, v844);
																			v848 = bsl_r(v847, v834, v797);
																			(v796, v797, v798, v799, v800, v801) = (v847, v848, v834, v844, v845, v846);
																			continue 'l163;
																		}
																	} else {
																		break 'b176;
																	}
																} else {
																	break 'b176;
																}
															}
															v804 = bic_r(v755, v799);
															v805 = bsl_r(v804, v800, v801);
															v806 = orr_r(v799, v804);
															(v790, v791, v792) = (v806, v800, v805);
															break 'b164;
														}
													} else {
														(v790, v791, v792) = (v742, v671, v741);
														break 'b164;
													}
												}
												v793 = bic_r(v743, v790);
												v794 = any(&v793);
												if v794 {
													(v925, v926, v927, v928, v929) = (v793, 0u32, v790, v791, v792);
													'l177: loop {
														'b185: {
															v930 = any(&v925);
															if v930 {
																v939 = clt_r(splat(v926 as u32), v504);
																v940 = and_r(v925, v939);
																v941 = any(&v940);
																if v941 {
																	'b191: {
																		v945 = ne64(v629, splat64(0u64 as u64));
																		v946 = and_r(v940, v945);
																		v947 = any(&v946);
																		if v947 {
																			{ let a = l64(add64(v629, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v946); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b191;
																		} else {
																			break 'b191;
																		}
																	}
																	'b199: {
																		v954 = i23771b1dc3931830(cx, fp.wrapping_add(37888), v940, a0, v482, splat(v926 as u32));
																		v955 = ceq_r(v954, R([vdupq_n_u32(0); 1]));
																		v956 = v955;
																		v957 = bic_r(v940, v956);
																		v958 = any(&v957);
																		if v958 {
																			v960 = i23771b1dc3931830(cx, fp.wrapping_add(37888), v957, a0, v489, splat(v926 as u32));
																			v961 = bsl_r(v957, v960, v955);
																			v964 = v961;
																			break 'b199;
																		} else {
																			v964 = v955;
																			break 'b199;
																		}
																	}
																	'b205: {
																		v965 = v964;
																		v966 = bic_r(v940, v965);
																		v967 = any(&v966);
																		if v967 {
																			v969 = ia543d557cacd7426(cx, fp.wrapping_add(37888), v966, a0, a1, v51, v482, splat(v926 as u32));
																			v971 = bsl_r(v966, ceq_r(v969, R([vdupq_n_u32(0); 1])), v964);
																			v974 = v971;
																			break 'b205;
																		} else {
																			v974 = v964;
																			break 'b205;
																		}
																	}
																	'b211: {
																		v975 = v974;
																		v976 = bic_r(v940, v975);
																		v977 = any(&v976);
																		if v977 {
																			v979 = i408ab60c8b013a65(cx, fp.wrapping_add(37888), v976, a0, a1, v51, splat(v926 as u32), (-1i64 as i32));
																			v981 = bsl_r(v976, ceq_r(v979, R([vdupq_n_u32(0); 1])), v974);
																			v984 = v981;
																			break 'b211;
																		} else {
																			v984 = v974;
																			break 'b211;
																		}
																	}
																	'b219: {
																		v985 = v984;
																		v986 = and_r(v940, v985);
																		v987 = bic_r(v940, v986);
																		v988 = bic_r(v987, v927);
																		v989 = any(&v988);
																		if v989 {
																			v991 = i44f4fc019d0296fd(cx, fp.wrapping_add(37888), v988, a0, a1, splat(v926 as u32), v518, a3, a4, v928);
																			v992 = bsl_r(v988, v991, v928);
																			if a2 {
																				v1001 = bsl_r(v988, v991, v929);
																				v1002 = orr_r(v927, v988);
																				(v995, v996, v997) = (v1002, v992, v1001);
																				break 'b219;
																			} else {
																				(v995, v996, v997) = (v927, v992, v929);
																				break 'b219;
																			}
																		} else {
																			(v995, v996, v997) = (v927, v928, v929);
																			break 'b219;
																		}
																	}
																	v998 = bic_r(v940, v995);
																	v999 = any(&v998);
																	if v999 {
																		v1005 = v926.wrapping_add(1u32);
																		(v925, v926, v927, v928, v929) = (v998, v1005, v995, v996, v997);
																		continue 'l177;
																	} else {
																		(v932, v933, v934) = (v995, v996, v997);
																		break 'b185;
																	}
																} else {
																	(v932, v933, v934) = (v927, v928, v929);
																	break 'b185;
																}
															} else {
																(v932, v933, v934) = (v927, v928, v929);
																break 'b185;
															}
														}
														v935 = bic_r(v793, v932);
														v936 = bsl_r(v935, v933, v934);
														v60 = v936;
														break 'b5;
													}
												} else {
													v60 = v792;
													break 'b5;
												}
											}
										} else {
											v60 = v741;
											break 'b5;
										}
									} else {
										v60 = v672;
										break 'b5;
									}
								}
							} else {
								v60 = v549;
								break 'b5;
							}
						} else {
							v60 = v469;
							break 'b5;
						}
					} else {
						v60 = v373;
						break 'b5;
					}
				} else {
					v60 = v106;
					break 'b5;
				}
			} else {
				v60 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v58 = idfc3489fa82b23ed(cx, fp.wrapping_add(0), v3, v32, a1, a2, v36, a4);
			v60 = v58;
			break 'b5;
		}
	}
	return v60;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1ff5dfee310e278(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia200884315662978(cx: Cx) {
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
	i64de1209d484aee6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia2172b9cd33cfbeb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v113: R<1>;
	let mut v110: u32;
	let mut v111: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u32;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v130: u64;
	let mut v132: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v127: R<1>;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v170: R<1>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v171: u32;
	let mut v189: R<1>;
	let mut v192: u64;
	let mut v193: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(30208), v9);
	v64 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v9, a29);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v9, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v87 = a29.wrapping_sub(v71);
			v89 = ceq_r(a30, splat(0u32 as u32));
			v90 = and_r(v9, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v93 = a27.wrapping_add(0u64);
					v98 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v99 = (v87 >= v98);
					if v99 {
						v113 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v110 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v111 = (v110 != 0u32);
							if v111 {
								v126 = splat(if v111 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v122 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v124 = bsl_r(v90, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
								v126 = v124;
								break 'b13;
							}
						}
						v127 = bsl_r(v90, v126, splat(if v99 { u32::MAX } else { 0 }));
						v113 = v127;
						break 'b8;
					}
				}
				v114 = v113;
				v115 = bic_r(v90, v114);
				v117 = (words1(bsl_r(v115, splat(0u32 as u32), splat(1u32 as u32)))[first(&v90) & 7] as u32);
				(((v93 as u64)) as *mut u32).write_unaligned(v117);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v104 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v105 = (v104 != 0u32);
		if v105 {
			return ;
		} else {
			'b16: {
				v130 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v78 as u64) as *const u8, (v130 as u64) as *mut u8, 144);
				v132 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
				v135 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i3da52405010071fc(cx, fp.wrapping_add(36864), v9, v132, v135);
				v137 = (((v78 as u64)) as *const u64).read_unaligned();
				v139 = v136.wrapping_add(((v137 as u64)));
				v141 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v61, v141);
				v144 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v145 = i3da52405010071fc(cx, fp.wrapping_add(30208), v9, v61, v144);
				v147 = (((v139.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v147 < v149)) {
					v154 = v147;
					break 'b16;
				} else {
					v154 = v149;
					break 'b16;
				}
			}
			'b19: {
				v156 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v158 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v156 < v158)) {
					v163 = v156;
					break 'b19;
				} else {
					v163 = v158;
					break 'b19;
				}
			}
			(v165, v166, v167) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v168 = any(&v165);
					if v168 {
						v174 = clt_r(v166, splat(v154 as u32));
						v175 = and_r(v165, v174);
						v176 = any(&v175);
						if v176 {
							v179 = (fp as u64).wrapping_add(21000);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							v181 = icbad36f36fd0f54f(cx, fp.wrapping_add(30208), v175, v61, v142, v145, splat(v163 as u32), v180, v166);
							v182 = v181;
							v183 = bic_r(v175, v182);
							v186 = bsl_r(v175, add_r(v167, bsl_r(v183, splat(0u32 as u32), splat(1u32 as u32))), v167);
							if v176 {
								v189 = add_r(v166, splat(a31 as u32));
								(v165, v166, v167) = (v175, v189, v186);
								continue 'l20;
							} else {
								v170 = v186;
								break 'b25;
							}
						} else {
							v170 = v167;
							break 'b25;
						}
					} else {
						v170 = v167;
						break 'b25;
					}
				}
				'b30: {
					v171 = i2e80277ede116d37(cx, fp.wrapping_add(30208), v9, v170, a30, a31, a27);
					if v91 {
						v192 = a28.wrapping_add(0u64);
						v193 = i30699617d0fb6e4e(cx, fp.wrapping_add(30208), v90, v145, v171);
						(((v192 as u64)) as *mut u32).write_unaligned(v193);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v199 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v154)) {
					(v202, v203) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v204 = add_r(splat(v202 as u32), a30);
							v205 = clt_r(v204, splat(v154 as u32));
							v206 = v205;
							v207 = and_r(v9, v206);
							v208 = any(&v207);
							if v208 {
								v212 = (fp as u64).wrapping_add(21000);
								v213 = (((v212 as u64)) as *const u32).read_unaligned();
								v214 = iac71f9b9c20f7a5d(cx, fp.wrapping_add(30208), v207, v61, v142, v145, v163, v213, v204);
								v215 = bsl_r(v207, v214, v205);
								v218 = v215;
								break 'b36;
							} else {
								v218 = v205;
								break 'b36;
							}
						}
						'b41: {
							v219 = v218;
							v220 = bic_r(v9, v219);
							v221 = bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32));
							v222 = fla((fp as u64).wrapping_add(28416), 8);
							v223 = fla((fp as u64).wrapping_add(28672), 8);
							i2f2b59342c426929(cx, fp.wrapping_add(30208), v9, v221, a30, a31, a27);
							v225 = fla((fp as u64).wrapping_add(33280), 8);
							cpyb((fp as u64).wrapping_add(28672), (fp as u64).wrapping_add(33280), &v9, 8);
							cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(28672), &v9, 8);
							v228 = cne_r(v221, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v199 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v199 as u32), v203);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v235, v236);
									if v233 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v232, v245), 1);
											i5226601468a40f67(cx, fp.wrapping_add(30208), v232, v145, v237, splat(v241 as u32), v248);
											if v233 {
												v255 = v241.wrapping_add(1u32);
												if v233 {
													if ((v255 < 4u32)) {
														v241 = v255;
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
								'b54: {
									if v233 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = ie250cbed1a946b99(cx, fp.wrapping_add(30208), v232, v139, v204, v263);
											i5226601468a40f67(cx, fp.wrapping_add(30208), v232, v145, v237, splat(v264 as u32), v265);
											if v233 {
												v280 = v263.wrapping_add(1u32);
												if v233 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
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
								}
								v269 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v232, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i236411079aeac155(cx, fp.wrapping_add(31744), v232, v145, v237, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v208 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v204)), splat(32u32 as u32));
								v292 = add64(splat64(v142 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v207, v231);
								{ let i = words1(v290); stj_u32(v207, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v142 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v203, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v202.wrapping_add(a31);
							if v301 {
								if ((v303 < v154)) {
									(v202, v203) = (v303, v300);
									continue 'l33;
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

