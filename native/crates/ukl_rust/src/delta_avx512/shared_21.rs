//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e01149e243d69d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v122: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v147: u32;
	let mut v167: R<1>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v177: u32;
	let mut v182: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v202: R<1>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u64;
	let mut v232: i64;
	let mut v233: i32;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(8704);
	v57 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 15] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((cx.fp as u64).wrapping_add(22016), 5200);
			v136 = if5c2fbed270046e2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words1(v136)[first(&v151) & 15] as u32);
							v161 = ie64565074f0b3fe7(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v167 = bsl_r(v151, add_r(v142, splat(a31 as u32)), v142);
								(v141, v142, v143) = (v151, v167, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v7, v146, a30, a31, a27);
					if v86 {
						v170 = a28.wrapping_add(0u64);
						v171 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v85, v132, v147);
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
					(v182, v183, v184) = (v7, 0u32, splat(0u32 as u32));
					'l27: loop {
						v185 = any(&v182);
						if v185 {
							v188 = splat(if ((v183 < v139)) { u32::MAX } else { 0 });
							v189 = and_r(v182, v188);
							v190 = any(&v189);
							if v190 {
								'b34: {
									v193 = add_r(splat(v183 as u32), a30);
									v195 = clt_r(v193, splat(v139 as u32));
									v196 = and_r(v189, v195);
									v197 = bic_r(v189, v195);
									v198 = any(&v196);
									if v198 {
										v202 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v205 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v196, v202), 1);
										v206 = (words1(v136)[first(&v196) & 15] as u32);
										v207 = ie64565074f0b3fe7(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v196, v135, v206, v205, 0u64, splat(0u32 as u32), (0i64 as i32));
										v210 = v207;
										break 'b34;
									} else {
										v210 = splat(v48 as u32);
										break 'b34;
									}
								}
								'b37: {
									v211 = bsl_r(v197, splat(0u32 as u32), v210);
									v212 = fla((cx.fp as u64).wrapping_add(190464), 8);
									v213 = fla((cx.fp as u64).wrapping_add(190720), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v189, v211, a30, a31, a27);
									v215 = fla((cx.fp as u64).wrapping_add(194560), 8);
									cpyb((cx.fp as u64).wrapping_add(190720), (cx.fp as u64).wrapping_add(194560), &v189, 8);
									cpyb((cx.fp as u64).wrapping_add(190464), (cx.fp as u64).wrapping_add(190720), &v189, 8);
									v219 = cne_r(v211, splat(0u32 as u32));
									v220 = and_r(v189, v219);
									v221 = any(&v220);
									if v221 {
										v224 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v193));
										v227 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v220, v224), 1);
										v228 = add_r(splat(v177 as u32), v184);
										v229 = ld_u32(((cx.fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
										v230 = add_r(v228, v229);
										v231 = (cx.fp as u64).wrapping_add(21000);
										v232 = (((v231 as u64)) as *const i64).read_unaligned();
										v233 = (v232 as i32);
										v234 = (words1(v136)[first(&v220) & 15] as u32);
										v235 = ie64565074f0b3fe7(Cx { fp: cx.fp.wrapping_add(191488), ..cx }, v220, v135, v234, v227, v132, v230, v233);
										break 'b37;
									} else {
										break 'b37;
									}
								}
								v238 = fla((cx.fp as u64).wrapping_add(190468), 8);
								v239 = ld_u32(((cx.fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
								v241 = bsl_r(v189, add_r(v184, v239), v184);
								if v190 {
									v244 = if any(&v189) { v183.wrapping_add(a31) } else { v183 };
									(v182, v183, v184) = (v189, v244, v241);
									continue 'l27;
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
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e154fe1ca871755(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v92: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, splat(a4 as u32)), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e256f281bba20cf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i8d566679f380de6d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20) & 15] as u32);
					v27 = i62a2b9bd0fadc2d4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e51e7e94d2bfc1a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = fla((cx.fp as u64).wrapping_add(19968), 368);
			iaf571f9640d162a4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v0, 368);
			v28 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, a3);
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, a4), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v79 = bsl_r(v71, eq64(v77, splat64(a5 as u64)), v69);
									v82 = v79;
									break 'b15;
								} else {
									v82 = v69;
									break 'b15;
								}
							}
							'b18: {
								v83 = v82;
								v84 = and_r(v45, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<1, 2>(v90)), v34);
									v93 = orr_r(v35, v84);
									(v96, v97) = (v93, v92);
									break 'b18;
								} else {
									(v96, v97) = (v35, v34);
									break 'b18;
								}
							}
							v98 = bic_r(v45, v96);
							v99 = any(&v98);
							if v99 {
								v101 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
								v102 = bsl_r(v98, v101, v33);
								(v32, v33, v34, v35) = (v98, v102, v97, v96);
								continue 'l4;
							} else {
								(v38, v39) = (v96, v97);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `order_rank`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eadcb7be2ab6cbe(cx: Cx) {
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
	iaca33a1be4839212(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ebf1d9614dfaa5b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<2>, a8: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v157: R<2>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v177: R<2>;
	let mut v184: R<2>;
	let mut v191: R<2>;
	let mut v197: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v395: R<1>;
	let mut v399: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v260: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v387: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v390: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v36 = i6fa49bf6378345d6(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v37 = ib7bb0e65db1c5a84(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a6);
		v39 = lda_u32(add64(a0, splat64(180u64 as u64)), v3);
		v40 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v39, a6);
		v41 = fla((cx.fp as u64).wrapping_add(22272), 80);
		v42 = (l64(a0)[first(&v3) & 15] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v40);
			v49 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		} else {
			ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(34304), 80);
			cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(34304), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v56 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v41, a6, splat(5u32 as u32));
		v57 = i5fe18efa228f0d76(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a4, a5, v36, v37);
		v58 = fla((cx.fp as u64).wrapping_add(10496), 4);
		{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(9984), 4);
		v61 = fla((cx.fp as u64).wrapping_add(10240), 4);
		v62 = ic43121d787204382(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2, a3, a4, a5, a6, v57, v60, v61);
		v63 = v62;
		v64 = and_r(v3, v63);
		v65 = bic_r(v3, v63);
		v66 = any(&v64);
		if v66 {
			v68 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9984)) as *const u32).add(16 * r))));
			v69 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(16 * r))));
			v70 = ie6645973bdc662a9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v64, a1, v56, v57, v68, v69, v58);
			v73 = v70;
			break 'b6;
		} else {
			v73 = splat(v17 as u32);
			break 'b6;
		}
	}
	'b9: {
		v74 = bsl_r(v65, splat(4294967295u32 as u32), v73);
		v76 = ceq_r(v74, splat(4294967295u32 as u32));
		v77 = and_r(v3, v76);
		v78 = any(&v77);
		if v78 {
			v81 = ceq_r(v57, splat(0u32 as u32));
			v82 = bic_r(v77, v81);
			v85 = ia91f00a3394b1362(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v77, a1, v56, bsl_r(v82, sub_r(v57, splat(1u32 as u32)), splat(0u32 as u32)));
			v87 = ceq_r(v85, splat(4294967295u32 as u32));
			v88 = bic_r(v77, v87);
			v89 = bsl_r(v88, splat(11u32 as u32), splat(10u32 as u32));
			(v92, v93) = (v77, v89);
			break 'b9;
		} else {
			(v92, v93) = (v15, splat(v17 as u32));
			break 'b9;
		}
	}
	'b14: {
		v94 = bic_r(v3, v92);
		v95 = any(&v94);
		if v95 {
			'b15: {
				v97 = sub_r(v57, splat(1u32 as u32));
				v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
				v99 = i60209e486a40856e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v94, a1, v98);
				v100 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
				v106 = lda_u32(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v100)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v94);
				v107 = and_r(v106, splat(255u32 as u32));
				v109 = cne_r(v74, splat(0u32 as u32));
				v110 = and_r(v94, v109);
				v111 = any(&v110);
				if v111 {
					v116 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
					v117 = add_r(splat(1u32 as u32), v74);
					v119 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v116));
					v124 = lda_u32(add64(a1, cat_w(add_r(v119, mul_r(splat(4u32 as u32), v117)), R([vdupq_n_u32(0); 1]))), v110);
					v127 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v107);
					v130 = bsl_r(v110, and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v97);
					v132 = bsl_r(v110, R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v134 = and_r(R(core::array::from_fn(|r| vshlq_u32(v124.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v137 = and_r(v99, clt_r(v134, splat(2u32 as u32)));
					v138 = bic_r(v110, v137);
					v141 = bsl_r(v110, bsl_r(v138, v134, sub_r(splat(1u32 as u32), v134)), v97);
					(v144, v145, v146, v147) = (v130, v127, v132, v141);
					break 'b15;
				} else {
					(v144, v145, v146, v147) = (v97, v107, splat(528u32 as u32), v97);
					break 'b15;
				}
			}
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v94, splat(9u32 as u32));
			v157 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v157, v94, (lo::<1, 2>(v56)));
			v164 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v165 = add_r(v144, splat(1u32 as u32));
			sta_u32(v164, v94, v165);
			sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v94, v145);
			v177 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v177, v94, (lo::<1, 2>(v36)));
			v184 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v184, v94, (lo::<1, 2>(v37)));
			v191 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v191, v94, splat(4294967295u32 as u32));
			v197 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1])));
			sta_u32(v197, v94, splat(0u32 as u32));
			(v200, v201, v202, v203, v204, v205) = (v94, splat(0u32 as u32), splat(4294967295u32 as u32), v93, v92, splat(0u32 as u32));
			'l16: loop {
				'b21: {
					v206 = any(&v200);
					if v206 {
						v216 = cle_r(v201, v144);
						v217 = and_r(v200, v216);
						v218 = any(&v217);
						if v218 {
							'b28: {
								v221 = add_r(a3, splat(8u32 as u32));
								v222 = mul_r(splat(4u32 as u32), v201);
								v223 = add_r(v221, v222);
								v227 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v223)), R([vdupq_n_u32(0); 1])));
								sta_u32(v227, v217, splat(0u32 as u32));
								v230 = ceq_r(v201, v144);
								v231 = bic_r(v217, v230);
								v234 = bsl_r(v231, and_r(R(core::array::from_fn(|r| vshlq_u32(v146.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v222.0[r], vdupq_n_u32(31))))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v235 = fla((cx.fp as u64).wrapping_add(14336), 8);
								{ let i = words1(iota(0)); stj_u64(v217, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
								v238 = cne_r(v234, splat(15u32 as u32));
								v239 = and_r(v217, v238);
								v240 = any(&v239);
								if v240 {
									'b31: {
										v243 = bic_r(v239, v230);
										v244 = any(&v243);
										if v244 {
											'b34: {
												v255 = ceq_r(v234, splat(14u32 as u32));
												v256 = bic_r(v243, v255);
												v257 = any(&v256);
												if v257 {
													v269 = and_r(v99, clt_r(v234, splat(2u32 as u32)));
													v270 = bic_r(v256, v269);
													v273 = bsl_r(v256, bsl_r(v270, v234, sub_r(splat(1u32 as u32), v234)), v97);
													v276 = v273;
													break 'b34;
												} else {
													v276 = v97;
													break 'b34;
												}
											}
											v277 = bsl_r(v243, v276, v147);
											v260 = v277;
											break 'b31;
										} else {
											v260 = v147;
											break 'b31;
										}
									}
									'b40: {
										v261 = i643280572eb266bc(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v239, a0, a1, a4, a5, a6, v260);
										v263 = ceq_r(v261, splat(4294967295u32 as u32));
										v264 = bic_r(v239, v263);
										v265 = any(&v264);
										if v265 {
											v280 = iab75a739d9d8d17d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v264, a0, a4, cat_w(v261, R([vdupq_n_u32(0); 1])), v235);
											v281 = bsl_r(v264, v280, splat(0u32 as u32));
											v284 = v281;
											break 'b40;
										} else {
											v284 = splat(0u32 as u32);
											break 'b40;
										}
									}
									v285 = bsl_r(v239, v284, splat(7u32 as u32));
									v286 = and_r(v239, v263);
									{ let i = words1(iota(0)); stj_u64(v286, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v247 = v285;
									break 'b28;
								} else {
									v247 = splat(7u32 as u32);
									break 'b28;
								}
							}
							'b39: {
								v249 = ceq_r(v247, splat(1u32 as u32));
								v250 = and_r(v217, v249);
								v251 = bic_r(v217, v249);
								v252 = any(&v250);
								if v252 {
									v289 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v290 = i76c1dae9dcb32aa5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v250, a1, a2, v223, v289);
									v292 = cne_r(v290, splat(4294967295u32 as u32));
									v293 = and_r(v250, v292);
									v294 = bic_r(v250, v292);
									v295 = bsl_r(v293, splat(2u32 as u32), v247);
									v301 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v293);
									v302 = bsl_r(v293, v301, splat(0u32 as u32));
									v303 = any(&v294);
									if v303 {
										'b45: {
											v328 = and_r(v294, v230);
											v329 = bic_r(v294, v230);
											v330 = any(&v328);
											if v330 {
												v333 = lda_u32(a7, v328);
												v334 = bsl_r(v328, v333, v202);
												v335 = lda_u32(a7, v328);
												sta_u32(a7, v328, add_r(v335, splat(1u32 as u32)));
												v340 = bsl_r(v328, orr_r(orr_r(v334, splat(64768u32 as u32)), splat(0u32 as u32)), v302);
												(v343, v344) = (v340, v334);
												break 'b45;
											} else {
												(v343, v344) = (v302, v202);
												break 'b45;
											}
										}
										v345 = bsl_r(v329, splat(11u32 as u32), v203);
										v346 = orr_r(v204, v329);
										(v306, v307, v308, v309, v310) = (v295, v345, v346, v343, v344);
										break 'b39;
									} else {
										(v306, v307, v308, v309, v310) = (v295, v203, v204, v302, v202);
										break 'b39;
									}
								} else {
									(v306, v307, v308, v309, v310) = (v247, v203, v204, splat(0u32 as u32), v202);
									break 'b39;
								}
							}
							'b46: {
								v312 = ceq_r(v306, splat(6u32 as u32));
								v313 = and_r(v251, v312);
								v314 = bic_r(v251, v312);
								v316 = cne_r(v201, v144);
								v317 = and_r(v313, v316);
								v318 = bsl_r(v317, splat(11u32 as u32), v307);
								v319 = orr_r(v308, v317);
								v321 = ceq_r(v306, splat(0u32 as u32));
								v322 = and_r(v314, v321);
								v323 = bsl_r(v322, splat(8u32 as u32), v318);
								v324 = orr_r(v319, v322);
								v325 = bic_r(v217, v324);
								v326 = any(&v325);
								if v326 {
									v348 = ceq_r(v306, splat(2u32 as u32));
									v350 = orr_r(v348, ceq_r(v306, splat(4u32 as u32)));
									v352 = orr_r(v350, ceq_r(v306, splat(5u32 as u32)));
									v355 = orr_r(v352, ceq_r(v306, splat(7u32 as u32)));
									v356 = and_r(v325, v355);
									v359 = bsl_r(v356, orr_r(v205, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v201.0[r], vdupq_n_u32(31))))))), v205);
									sta_u32(v227, v325, v306);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v325, v309);
									v371 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v372 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v371, v325, (lo::<1, 2>(v372)));
									v379 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v223, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
									v380 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									sta_u32(v379, v325, (lo::<1, 2>(shr64(v380, (32u64 as u32) % 64))));
									v387 = v359;
									break 'b46;
								} else {
									v387 = v205;
									break 'b46;
								}
							}
							if v326 {
								v390 = bsl_r(v325, add_r(v201, splat(1u32 as u32)), v201);
								(v200, v201, v202, v203, v204, v205) = (v325, v390, v310, v323, v324, v387);
								continue 'l16;
							} else {
								(v208, v209, v210, v211) = (v324, v310, v387, v323);
								break 'b21;
							}
						} else {
							(v208, v209, v210, v211) = (v204, v202, v205, v203);
							break 'b21;
						}
					} else {
						(v208, v209, v210, v211) = (v204, v202, v205, v203);
						break 'b21;
					}
				}
				v212 = bic_r(v94, v208);
				v213 = any(&v212);
				if v213 {
					sta_u32(v191, v212, v209);
					sta_u32(v197, v212, v210);
					v395 = add_r(a3, splat(8u32 as u32));
					sta_u32(a8, v212, add_r(v395, mul_r(splat(4u32 as u32), v165)));
					v399 = bsl_r(v212, splat(0u32 as u32), v211);
					v114 = v399;
					break 'b14;
				} else {
					v114 = v211;
					break 'b14;
				}
			}
		} else {
			v114 = v93;
			break 'b14;
		}
	}
	return v114;
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eeaae760cd7f92b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v57: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: u64;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: u64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v178: i64;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v276: i64;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: bool;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v314: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v374: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v347: i64;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: R<2>;
	let mut v409: i64;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v600: i64;
	let mut v601: R<2>;
	let mut v602: i64;
	let mut v604: i64;
	let mut v605: R<2>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v613: bool;
	let mut v451: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v460: bool;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: u32;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v473: i64;
	let mut v474: R<2>;
	let mut v475: i64;
	let mut v477: i64;
	let mut v478: R<2>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v583: i64;
	let mut v584: R<2>;
	let mut v585: i64;
	let mut v588: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v643: i64;
	let mut v644: R<2>;
	let mut v647: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v519: i64;
	let mut v520: R<2>;
	let mut v521: i64;
	let mut v523: i64;
	let mut v524: R<2>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v532: bool;
	let mut v661: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v562: i64;
	let mut v563: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v580: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v53 = ieeb8555bc68bdc3d(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if v53 {
			v55 = i9b0db20b71185742(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i269942f7fcee0bd1(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v11);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i5c0ae6587dee0c4f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v112, a0, a2, v79);
									v117 = bsl_r(v112, v116, v79);
									(v78, v79, v80, v81) = (v112, v117, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v121 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v122 = orr_r(v67, v89);
							(v125, v126) = (v122, v121);
							break 'b19;
						} else {
							(v125, v126) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v127 = bic_r(v86, v125);
					v128 = any(&v127);
					if v128 {
						'b24: {
							v130 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v127, a0, v85, 29u32);
							v132 = cne_r(v130, splat(4294967295u32 as u32));
							v133 = and_r(v127, v132);
							v134 = any(&v133);
							if v134 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v133)] as u32));
								v138 = bsl_r(v133, splat(6u32 as u32), v126);
								v139 = orr_r(v125, v133);
								(v142, v143) = (v139, v138);
								break 'b24;
							} else {
								(v142, v143) = (v125, v126);
								break 'b24;
							}
						}
						v144 = bic_r(v127, v142);
						v145 = any(&v144);
						if v145 {
							'b29: {
								v147 = i16bccf5d687a364b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v144, a0, a2, 28u32);
								v149 = cne_r(v147, splat(4294967295u32 as u32));
								v150 = and_r(v144, v149);
								v151 = any(&v150);
								if v151 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v155 = bsl_r(v150, splat(7u32 as u32), v143);
									v156 = orr_r(v142, v150);
									(v159, v160) = (v156, v155);
									break 'b29;
								} else {
									(v159, v160) = (v142, v143);
									break 'b29;
								}
							}
							v161 = bic_r(v144, v159);
							v162 = any(&v161);
							if v162 {
								v164 = (cx.fp as u64).wrapping_add(1792);
								v165 = ie5bcb94567375ef2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v161, a0, v85, v164, a3);
								v167 = cne_r(v165, splat(4294967295u32 as u32));
								v168 = and_r(v161, v167);
								v169 = bsl_r(v168, v165, v160);
								v170 = orr_r(v159, v168);
								v171 = bic_r(v161, v170);
								v172 = any(&v171);
								if v172 {
									'b36: {
										v175 = a0.wrapping_add(176u64);
										v176 = (((v175 as u64)) as *const i64).read_unaligned();
										v177 = (a2 as i64);
										v178 = (((v164 as u64)) as *const i64).read_unaligned();
										i1bd4e8fce911cd63(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a1, 0u32, splat64(v176 as u64), splat64(v177 as u64), splat64(v178 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v180 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v171, a0, v85, 30u32);
										v182 = cne_r(v180, splat(4294967295u32 as u32));
										v183 = and_r(v171, v182);
										v184 = any(&v183);
										if v184 {
											v187 = id998118867908052(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v183, a0, a1, a2, (-1i64 as i32), v180, a3);
											v189 = cne_r(v187, splat(4294967295u32 as u32));
											v190 = and_r(v183, v189);
											v191 = bsl_r(v190, v187, v169);
											v192 = orr_r(v170, v190);
											(v195, v196) = (v192, v191);
											break 'b36;
										} else {
											(v195, v196) = (v170, v169);
											break 'b36;
										}
									}
									v197 = bic_r(v171, v195);
									v198 = any(&v197);
									if v198 {
										v200 = i16bccf5d687a364b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v197, a0, a2, 27u32);
										v202 = ceq_r(v200, splat(4294967295u32 as u32));
										v203 = and_r(v197, v202);
										v204 = bsl_r(v203, splat(4294967295u32 as u32), v196);
										v205 = orr_r(v195, v203);
										v206 = bic_r(v197, v205);
										v207 = any(&v206);
										if v207 {
											'b43: {
												v210 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v206, a0, v200);
												v213 = cne_r(and_r(v210, splat(65535u32 as u32)), splat(23u32 as u32));
												v214 = and_r(v206, v213);
												v215 = any(&v214);
												if v215 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v200)[last(&v214)] as u32));
													v219 = bsl_r(v214, splat(8u32 as u32), v204);
													v220 = orr_r(v205, v214);
													(v223, v224) = (v220, v219);
													break 'b43;
												} else {
													(v223, v224) = (v205, v204);
													break 'b43;
												}
											}
											v225 = bic_r(v206, v223);
											v226 = any(&v225);
											if v226 {
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = (((v71 as u64)) as *const u64).read_unaligned();
												v230 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v225, v228, v73, v229, v200);
												(v233, v234, v235, v236, v237) = (v225, v230, v223, splat((0i64 as i32) as u32), v224);
												'l46: loop {
													'b51: {
														v238 = any(&v233);
														if v238 {
															v246 = cne_r(v234, splat(4294967295u32 as u32));
															v247 = and_r(v233, v246);
															v248 = any(&v247);
															if v248 {
																'b56: {
																	v251 = i034954b7063952bb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v247, a0, v234);
																	v253 = ceq_r(v251, R([vdupq_n_u32(0); 1]));
																	v254 = and_r(v247, v253);
																	v255 = bic_r(v247, v254);
																	v256 = bic_r(v255, v235);
																	v257 = any(&v256);
																	if v257 {
																		'b57: {
																			v260 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v256, a0, v234);
																			v261 = and_r(v260, splat(65535u32 as u32));
																			v263 = ceq_r(v261, splat(25u32 as u32));
																			v264 = and_r(v256, v263);
																			v265 = bic_r(v256, v263);
																			v266 = any(&v264);
																			if v266 {
																				v276 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v277 = iaeddb2fe6da631e2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v264, a0, a1, a2, v236, v276, v234, a3);
																				v279 = cne_r(v277, splat(4294967295u32 as u32));
																				v280 = and_r(v264, v279);
																				v281 = bsl_r(v280, v277, v237);
																				v282 = orr_r(v235, v280);
																				(v285, v286) = (v281, v282);
																				break 'b57;
																			} else {
																				(v285, v286) = (v237, v235);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v287 = any(&v265);
																			if v287 {
																				'b67: {
																					v290 = ceq_r(v261, splat(26u32 as u32));
																					v291 = and_r(v265, v290);
																					v292 = bic_r(v265, v290);
																					v293 = any(&v291);
																					if v293 {
																						'b68: {
																							v305 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v291, a0, v234, 33u32);
																							v307 = ceq_r(v305, splat(4294967295u32 as u32));
																							v308 = and_r(v291, v307);
																							v309 = any(&v308);
																							if v309 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v308)] as u32));
																								v317 = bsl_r(v308, splat(9u32 as u32), v285);
																								v318 = orr_r(v286, v308);
																								(v321, v322) = (v318, v317);
																								break 'b68;
																							} else {
																								(v321, v322) = (v286, v285);
																								break 'b68;
																							}
																						}
																						v323 = bic_r(v291, v254);
																						v324 = bic_r(v323, v321);
																						v325 = any(&v324);
																						if v325 {
																							'b80: {
																								v327 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v324, a0, v305);
																								v330 = cne_r(and_r(v327, splat(65535u32 as u32)), splat(25u32 as u32));
																								v331 = and_r(v324, v330);
																								v332 = any(&v331);
																								if v332 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v305)[last(&v331)] as u32));
																									v336 = bsl_r(v331, splat(10u32 as u32), v322);
																									v337 = orr_r(v321, v331);
																									(v340, v341) = (v337, v336);
																									break 'b80;
																								} else {
																									(v340, v341) = (v321, v322);
																									break 'b80;
																								}
																							}
																							v342 = bic_r(v324, v254);
																							v343 = bic_r(v342, v340);
																							v344 = any(&v343);
																							if v344 {
																								v347 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v348 = iaeddb2fe6da631e2(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v343, a0, a1, a2, v236, v347, v305, a3);
																								v350 = cne_r(v348, splat(4294967295u32 as u32));
																								v351 = and_r(v343, v350);
																								v352 = bsl_r(v351, v348, v341);
																								v353 = orr_r(v340, v351);
																								(v312, v313) = (v352, v353);
																								break 'b67;
																							} else {
																								(v312, v313) = (v341, v340);
																								break 'b67;
																							}
																						} else {
																							(v312, v313) = (v322, v321);
																							break 'b67;
																						}
																					} else {
																						(v312, v313) = (v285, v286);
																						break 'b67;
																					}
																				}
																				v314 = any(&v292);
																				if v314 {
																					'b79: {
																						v357 = ceq_r(v261, splat(27u32 as u32));
																						v358 = and_r(v292, v357);
																						v359 = bic_r(v292, v357);
																						v360 = any(&v358);
																						if v360 {
																							'b81: {
																								v363 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v358, a0, v234, 35u32);
																								v365 = ceq_r(v363, splat(4294967295u32 as u32));
																								v366 = and_r(v358, v365);
																								v367 = any(&v366);
																								if v367 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v366)] as u32));
																									v377 = bsl_r(v366, splat(11u32 as u32), v312);
																									v378 = orr_r(v313, v366);
																									(v381, v382) = (v378, v377);
																									break 'b81;
																								} else {
																									(v381, v382) = (v313, v312);
																									break 'b81;
																								}
																							}
																							v383 = bic_r(v358, v254);
																							v384 = bic_r(v383, v381);
																							v385 = any(&v384);
																							if v385 {
																								'b90: {
																									v387 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, a0, v234, 36u32);
																									v389 = ceq_r(v387, splat(4294967295u32 as u32));
																									v390 = bic_r(v384, v389);
																									v391 = any(&v390);
																									if v391 {
																										v394 = id507868249414be7(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v390, a0, v387);
																										v396 = bsl_r(v390, and_r(v394, splat(65535u32 as u32)), splat(0u32 as u32));
																										v399 = v396;
																										break 'b90;
																									} else {
																										v399 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v400 = ceq_r(v399, splat(31u32 as u32));
																									v402 = orr_r(v400, ceq_r(v399, splat(32u32 as u32)));
																									v403 = v402;
																									v404 = and_r(v384, v403);
																									v405 = any(&v404);
																									if v405 {
																										v407 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v404, a0, v363);
																										v409 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v411 = bsl_r(v404, eq64(v407, splat64(v409 as u64)), v402);
																										v414 = v411;
																										break 'b93;
																									} else {
																										v414 = v402;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v415 = v414;
																									v416 = and_r(v384, v415);
																									v417 = any(&v416);
																									if v417 {
																										'b99: {
																											v419 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v416, a0, v234, 34u32);
																											v421 = ceq_r(v419, splat(4294967295u32 as u32));
																											v422 = and_r(v416, v421);
																											v423 = any(&v422);
																											if v423 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v422)] as u32));
																												v435 = bsl_r(v422, splat(12u32 as u32), v382);
																												v436 = orr_r(v381, v422);
																												(v439, v440) = (v436, v435);
																												break 'b99;
																											} else {
																												(v439, v440) = (v381, v382);
																												break 'b99;
																											}
																										}
																										v441 = bic_r(v416, v254);
																										v442 = bic_r(v441, v439);
																										v443 = any(&v442);
																										if v443 {
																											'b111: {
																												v445 = v400;
																												v446 = and_r(v442, v445);
																												v447 = bic_r(v442, v445);
																												v448 = any(&v446);
																												if v448 {
																													'b114: {
																														v451 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v446, a0, v387, 39u32);
																														v453 = ceq_r(v451, splat(4294967295u32 as u32));
																														v454 = and_r(v446, v453);
																														v455 = any(&v454);
																														if v455 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v454)] as u32));
																															v463 = bsl_r(v454, splat(16u32 as u32), v440);
																															v464 = orr_r(v439, v454);
																															(v467, v468) = (v464, v463);
																															break 'b114;
																														} else {
																															(v467, v468) = (v439, v440);
																															break 'b114;
																														}
																													}
																													v469 = bic_r(v446, v254);
																													v470 = bic_r(v469, v467);
																													v471 = any(&v470);
																													if v471 {
																														v473 = (((v175 as u64)) as *const i64).read_unaligned();
																														v474 = sx64(v236);
																														v475 = ((-1i64 as i32) as i64);
																														v477 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v478 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v451);
																														i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a1, 1u32, v473, v177, v474, v475, v477, v478);
																														v480 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v470, a0, v387, 30u32);
																														v482 = cne_r(v480, splat(4294967295u32 as u32));
																														v483 = and_r(v470, v482);
																														v484 = any(&v483);
																														if v484 {
																															v487 = iac9773591133e8a6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v483, a0, a1, a2, v236, v480, a3);
																															v489 = cne_r(v487, splat(4294967295u32 as u32));
																															v490 = and_r(v483, v489);
																															v491 = bsl_r(v490, v487, v468);
																															v492 = orr_r(v467, v490);
																															(v458, v459) = (v491, v492);
																															break 'b111;
																														} else {
																															(v458, v459) = (v468, v467);
																															break 'b111;
																														}
																													} else {
																														(v458, v459) = (v468, v467);
																														break 'b111;
																													}
																												} else {
																													(v458, v459) = (v440, v439);
																													break 'b111;
																												}
																											}
																											'b123: {
																												v460 = any(&v447);
																												if v460 {
																													'b127: {
																														v495 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v447, a0, v387, 35u32);
																														v497 = ceq_r(v495, splat(4294967295u32 as u32));
																														v498 = and_r(v447, v497);
																														v499 = any(&v498);
																														if v499 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v498)] as u32));
																															v509 = bsl_r(v498, splat(17u32 as u32), v458);
																															v510 = orr_r(v459, v498);
																															(v513, v514) = (v510, v509);
																															break 'b127;
																														} else {
																															(v513, v514) = (v459, v458);
																															break 'b127;
																														}
																													}
																													v515 = bic_r(v447, v254);
																													v516 = bic_r(v515, v513);
																													v517 = any(&v516);
																													if v517 {
																														v519 = (((v175 as u64)) as *const i64).read_unaligned();
																														v520 = sx64(v236);
																														v521 = ((-1i64 as i32) as i64);
																														v523 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v524 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a0, v495);
																														i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v516, a1, 1u32, v519, v177, v520, v521, v523, v524);
																														(v528, v529, v530, v531) = (v516, splat(0u32 as u32), v514, v513);
																														'l135: loop {
																															v532 = any(&v528);
																															if v532 {
																																v535 = clt_r(v529, splat(2u32 as u32));
																																v536 = and_r(v528, v535);
																																v537 = any(&v536);
																																if v537 {
																																	'b144: {
																																		v541 = ceq_r(v529, splat(0u32 as u32));
																																		v542 = bic_r(v536, v541);
																																		v544 = (words1(bsl_r(v542, splat(36u32 as u32), splat(34u32 as u32)))[first(&v536) & 15] as u32);
																																		v545 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v536, a0, v387, v544);
																																		v547 = ceq_r(v545, splat(4294967295u32 as u32));
																																		v548 = and_r(v536, v547);
																																		v549 = any(&v548);
																																		if v549 {
																																			(((a3 as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v548)] as u32));
																																			v553 = bsl_r(v548, splat(18u32 as u32), v530);
																																			v554 = orr_r(v531, v548);
																																			(v557, v558) = (v554, v553);
																																			break 'b144;
																																		} else {
																																			(v557, v558) = (v531, v530);
																																			break 'b144;
																																		}
																																	}
																																	'b147: {
																																		v559 = bic_r(v536, v557);
																																		v560 = any(&v559);
																																		if v560 {
																																			v562 = (((v175 as u64)) as *const i64).read_unaligned();
																																			v563 = cat_w(v529, R([vdupq_n_u32(0); 1]));
																																			id39fc2926bf6a01f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a1, 2u32, v562, v177, v520, v521, v563, cat_w(v545, R([vdupq_n_u32(0); 1])));
																																			v566 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v559, a0, a1, v545, a3);
																																			v568 = cne_r(v566, splat(4294967295u32 as u32));
																																			v569 = and_r(v559, v568);
																																			v570 = bsl_r(v569, v566, v558);
																																			v571 = orr_r(v557, v569);
																																			(v574, v575) = (v571, v570);
																																			break 'b147;
																																		} else {
																																			(v574, v575) = (v557, v558);
																																			break 'b147;
																																		}
																																	}
																																	v576 = bic_r(v536, v574);
																																	v577 = any(&v576);
																																	if v577 {
																																		v580 = bsl_r(v576, add_r(v529, splat(1u32 as u32)), v529);
																																		(v528, v529, v530, v531) = (v576, v580, v575, v574);
																																		continue 'l135;
																																	} else {
																																		(v502, v503) = (v574, v575);
																																		break 'b123;
																																	}
																																} else {
																																	(v502, v503) = (v531, v530);
																																	break 'b123;
																																}
																															} else {
																																(v502, v503) = (v531, v530);
																																break 'b123;
																															}
																														}
																													} else {
																														(v502, v503) = (v513, v514);
																														break 'b123;
																													}
																												} else {
																													(v502, v503) = (v459, v458);
																													break 'b123;
																												}
																											}
																											v504 = bic_r(v442, v254);
																											v505 = bic_r(v504, v502);
																											v506 = any(&v505);
																											if v506 {
																												v583 = (((v175 as u64)) as *const i64).read_unaligned();
																												v584 = sx64(v236);
																												v585 = ((-1i64 as i32) as i64);
																												i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a1, 2u32, v583, v177, v584, v585, v585, cat_w(v419, R([vdupq_n_u32(0); 1])));
																												v588 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v505, a0, a1, v419, a3);
																												v590 = cne_r(v588, splat(4294967295u32 as u32));
																												v591 = and_r(v505, v590);
																												v592 = bsl_r(v591, v588, v503);
																												v593 = orr_r(v502, v591);
																												v594 = bic_r(v505, v593);
																												v596 = bsl_r(v594, add_r(v236, splat((1i64 as i32) as u32)), v236);
																												v597 = orr_r(v254, v594);
																												(v426, v427, v428, v429) = (v597, v593, v596, v592);
																												break 'b98;
																											} else {
																												(v426, v427, v428, v429) = (v254, v502, v236, v503);
																												break 'b98;
																											}
																										} else {
																											(v426, v427, v428, v429) = (v254, v439, v236, v440);
																											break 'b98;
																										}
																									} else {
																										(v426, v427, v428, v429) = (v254, v381, v236, v382);
																										break 'b98;
																									}
																								}
																								v430 = bic_r(v384, v426);
																								v431 = bic_r(v430, v427);
																								v432 = any(&v431);
																								if v432 {
																									v600 = (((v175 as u64)) as *const i64).read_unaligned();
																									v601 = sx64(v428);
																									v602 = ((-1i64 as i32) as i64);
																									v604 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v605 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a0, v363);
																									i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v431, a1, 1u32, v600, v177, v601, v602, v604, v605);
																									(v609, v610, v611, v612) = (v431, splat(0u32 as u32), v429, v427);
																									'l104: loop {
																										v613 = any(&v609);
																										if v613 {
																											v616 = clt_r(v610, splat(2u32 as u32));
																											v617 = and_r(v609, v616);
																											v618 = any(&v617);
																											if v618 {
																												'b124: {
																													v622 = ceq_r(v610, splat(0u32 as u32));
																													v623 = bic_r(v617, v622);
																													v625 = (words1(bsl_r(v623, splat(36u32 as u32), splat(34u32 as u32)))[first(&v617) & 15] as u32);
																													v626 = id24d782fb89121ba(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v617, a0, v234, v625);
																													v628 = ceq_r(v626, splat(4294967295u32 as u32));
																													v629 = and_r(v617, v628);
																													v630 = any(&v629);
																													if v630 {
																														(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v629)] as u32));
																														v634 = bsl_r(v629, splat(12u32 as u32), v611);
																														v635 = orr_r(v612, v629);
																														(v638, v639) = (v635, v634);
																														break 'b124;
																													} else {
																														(v638, v639) = (v612, v611);
																														break 'b124;
																													}
																												}
																												'b134: {
																													v640 = bic_r(v617, v638);
																													v641 = any(&v640);
																													if v641 {
																														v643 = (((v175 as u64)) as *const i64).read_unaligned();
																														v644 = cat_w(v610, R([vdupq_n_u32(0); 1]));
																														id39fc2926bf6a01f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a1, 2u32, v643, v177, v601, v602, v644, cat_w(v626, R([vdupq_n_u32(0); 1])));
																														v647 = i16b2a99af9f68113(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v640, a0, a1, v626, a3);
																														v649 = cne_r(v647, splat(4294967295u32 as u32));
																														v650 = and_r(v640, v649);
																														v651 = bsl_r(v650, v647, v639);
																														v652 = orr_r(v638, v650);
																														(v655, v656) = (v652, v651);
																														break 'b134;
																													} else {
																														(v655, v656) = (v638, v639);
																														break 'b134;
																													}
																												}
																												v657 = bic_r(v617, v655);
																												v658 = any(&v657);
																												if v658 {
																													v661 = bsl_r(v657, add_r(v610, splat(1u32 as u32)), v610);
																													(v609, v610, v611, v612) = (v657, v661, v656, v655);
																													continue 'l104;
																												} else {
																													(v370, v371, v372, v373) = (v426, v656, v655, v428);
																													break 'b79;
																												}
																											} else {
																												(v370, v371, v372, v373) = (v426, v611, v612, v428);
																												break 'b79;
																											}
																										} else {
																											(v370, v371, v372, v373) = (v426, v611, v612, v428);
																											break 'b79;
																										}
																									}
																								} else {
																									(v370, v371, v372, v373) = (v426, v429, v427, v428);
																									break 'b79;
																								}
																							} else {
																								(v370, v371, v372, v373) = (v254, v382, v381, v236);
																								break 'b79;
																							}
																						} else {
																							(v370, v371, v372, v373) = (v254, v312, v313, v236);
																							break 'b79;
																						}
																					}
																					v374 = any(&v359);
																					if v374 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v234)[last(&v359)] as u32));
																						v665 = bsl_r(v359, splat(13u32 as u32), v371);
																						v666 = orr_r(v372, v359);
																						(v296, v297, v298, v299) = (v370, v666, v373, v665);
																						break 'b64;
																					} else {
																						(v296, v297, v298, v299) = (v370, v372, v373, v371);
																						break 'b64;
																					}
																				} else {
																					(v296, v297, v298, v299) = (v254, v313, v236, v312);
																					break 'b64;
																				}
																			} else {
																				(v296, v297, v298, v299) = (v254, v286, v236, v285);
																				break 'b64;
																			}
																		}
																		v300 = bic_r(v256, v296);
																		v301 = bic_r(v300, v297);
																		v303 = bsl_r(v301, add_r(v298, splat((1i64 as i32) as u32)), v298);
																		(v269, v270, v271) = (v297, v303, v299);
																		break 'b56;
																	} else {
																		(v269, v270, v271) = (v235, v236, v237);
																		break 'b56;
																	}
																}
																v272 = bic_r(v247, v269);
																v273 = any(&v272);
																if v273 {
																	v669 = ia26685167d72c7ef(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v272, a0, v200, v234);
																	v670 = bsl_r(v272, v669, v234);
																	(v233, v234, v235, v236, v237) = (v272, v670, v269, v270, v271);
																	continue 'l46;
																} else {
																	(v240, v241) = (v269, v271);
																	break 'b51;
																}
															} else {
																(v240, v241) = (v235, v237);
																break 'b51;
															}
														} else {
															(v240, v241) = (v235, v237);
															break 'b51;
														}
													}
													v242 = bic_r(v225, v240);
													v243 = bsl_r(v242, splat(4294967295u32 as u32), v241);
													v61 = v243;
													break 'b3;
												}
											} else {
												v61 = v224;
												break 'b3;
											}
										} else {
											v61 = v204;
											break 'b3;
										}
									} else {
										v61 = v196;
										break 'b3;
									}
								} else {
									v61 = v169;
									break 'b3;
								}
							} else {
								v61 = v160;
								break 'b3;
							}
						} else {
							v61 = v143;
							break 'b3;
						}
					} else {
						v61 = v126;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ef3fff013a292bf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v168: u32;
	let mut v172: R<1>;
	let mut v174: R<2>;
	v11 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (cx.fp as u64).wrapping_add(7936);
	v60 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v62 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v87 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(16u32) as u32), a28);
			v92 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v87, splat(v92 as u32));
			v94 = v93;
			v95 = bic_r(v11, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v99 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v100 = (v99 != 0u32);
					if v100 {
						v115 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v113 = bsl_r(v95, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
						v115 = v113;
						break 'b8;
					}
				}
				v116 = bsl_r(v95, v115, v93);
				v103 = v116;
				break 'b7;
			} else {
				v103 = v93;
				break 'b7;
			}
		}
		v104 = v103;
		v105 = and_r(v11, v104);
		v106 = bic_r(v11, v105);
		v107 = any(&v106);
		if v107 {
			v119 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v119);
			v122 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v122);
			v124 = v73.wrapping_add(20u64);
			v125 = (((v124 as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v59, v125);
			v127 = (((v76 as u64)) as *const u32).read_unaligned();
			v128 = id3b10584f4b290cf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v106, v120, v126, v123, v87, v127, 5u32);
			v130 = ceq_r(v128, splat(4294967295u32 as u32));
			v131 = and_r(v106, v130);
			v132 = orr_r(v105, v131);
			v133 = bic_r(v106, v132);
			v134 = any(&v133);
			if v134 {
				v137 = (cx.fp as u64).wrapping_add(20736);
				v138 = v73.wrapping_add(24u64);
				v139 = (((v138 as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v139);
				v142 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v142);
				v145 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v147 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v149);
				v151 = (cx.fp as u64).wrapping_add(22528);
				i3380e7ddd8b5b813(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v73, v140, v143, 8u32, v145, v147, v150);
				v153 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v153 as u64) as *const u8, (v151 as u64) as *mut u8, 56);
				core::ptr::copy((v151 as u64) as *const u8, (v137 as u64) as *mut u8, 56);
				v157 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v157);
				v160 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v160);
				v162 = (((v124 as u64)) as *const u32).read_unaligned();
				v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v162);
				v164 = (((v138 as u64)) as *const u32).read_unaligned();
				v165 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v164);
				v166 = id8d7ff183a65530c(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v133, v59, v120, v158, v161, v163, v165, v137, v123, v87, v128, 5u32);
				v168 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v87), splat(3u32 as u32))));
				v174 = add64(splat64(v123 as u64), cat_w(v172, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v172); stj_u32(v133, orr_r(splat(1342177280u32 as u32), v166), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fed73ad33ed950c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v114: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = add_r(a2, splat(4u32 as u32));
		v34 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v31), 1);
		v35 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v24, v34);
		v36 = add_r(a2, splat(12u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v36), 1);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = fla((cx.fp as u64).wrapping_add(11008), 288);
		v43 = a0.wrapping_add(208u64);
		v44 = add_r(a1, splat(24u32 as u32));
		v46 = add64(splat64(v26 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
		v47 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v44), 1);
		v48 = fla((cx.fp as u64).wrapping_add(20224), 288);
		ic41ad92c598ed03c(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, a0, v26, v24, v28, v30, v43, v47, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
		v50 = fla((cx.fp as u64).wrapping_add(83456), 288);
		cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(83456), &v2, 288);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(20224), &v2, 288);
		v54 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v28.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(v30).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v63 = iafe4d9291118365b(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v2, v42, v35, v41, splat(((v61 as i32)) as u32));
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v2, v65);
		v67 = bic_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			v70 = ceq_r(v41, splat(4u32 as u32));
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(2u32 as u32))));
			v77 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v67, v74), 1);
			v80 = and_r(v70, ceq_r(v77, splat(4294967295u32 as u32)));
			v81 = and_r(v67, v80);
			v82 = orr_r(v66, v81);
			v83 = bic_r(v67, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v89 = v70;
					v90 = and_r(v83, v89);
					v91 = bic_r(v83, v89);
					v92 = any(&v90);
					if v92 {
						v95 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v90, a0, v77);
						v98 = v95;
						break 'b8;
					} else {
						v98 = splat(v22 as u32);
						break 'b8;
					}
				}
				v99 = bsl_r(v91, splat(0u32 as u32), v98);
				v100 = fla((cx.fp as u64).wrapping_add(30464), 368);
				v101 = fla((cx.fp as u64).wrapping_add(42240), 368);
				i9bc972f9b7a2ba07(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v83, v42, a2, v35, v63);
				v103 = fla((cx.fp as u64).wrapping_add(98816), 368);
				cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(98816), &v83, 368);
				cpyb((cx.fp as u64).wrapping_add(30464), (cx.fp as u64).wrapping_add(42240), &v83, 368);
				v106 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v83, v100);
				(v108, v109, v110) = (v83, v106, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v111 = any(&v108);
						if v111 {
							v117 = cne_r(v109, splat(4294967295u32 as u32));
							v118 = and_r(v108, v117);
							v119 = any(&v118);
							if v119 {
								'b19: {
									v122 = and_r(v118, v89);
									v123 = any(&v122);
									if v123 {
										'b20: {
											v126 = cge_r(v109, v99);
											v127 = v126;
											v128 = bic_r(v122, v127);
											v129 = any(&v128);
											if v129 {
												v139 = i69198699c40bf27a(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v128, a0, v77, v109);
												v141 = bsl_r(v128, ceq_r(v139, R([vdupq_n_u32(0); 1])), v126);
												v144 = v141;
												break 'b20;
											} else {
												v144 = v126;
												break 'b20;
											}
										}
										v145 = bsl_r(v122, v144, v70);
										v132 = v145;
										break 'b19;
									} else {
										v132 = v70;
										break 'b19;
									}
								}
								'b25: {
									v133 = v132;
									v134 = and_r(v118, v133);
									v135 = bic_r(v118, v134);
									v136 = bic_r(v135, v82);
									v137 = any(&v136);
									if v137 {
										v147 = i1edf7910e0671ac3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v136, v42, a2, v35, v63, v109);
										v149 = ceq_r(v147, R([vdupq_n_u32(0); 1]));
										v150 = and_r(v136, v149);
										v151 = orr_r(v134, v150);
										v152 = bic_r(v136, v151);
										v153 = bic_r(v152, v82);
										v154 = any(&v153);
										if v154 {
											v161 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v153, v44), 1);
											v162 = fla((cx.fp as u64).wrapping_add(54272), 288);
											i5101d474396755d2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v153, a0, v26, v24, v28, v30, v43, 4294967295u32, a2, v35, v63, v109, v161);
											cpyb((cx.fp as u64).wrapping_add(54272), (cx.fp as u64).wrapping_add(83456), &v153, 288);
											v166 = ie15373bb8b1e2342(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v153, v162, a1, false, splat64(a3 as u64), add_r(a4, v110));
											v168 = bsl_r(v153, add_r(v110, v166), v110);
											v157 = v168;
											break 'b25;
										} else {
											v157 = v110;
											break 'b25;
										}
									} else {
										v157 = v110;
										break 'b25;
									}
								}
								v158 = bic_r(v118, v82);
								v159 = any(&v158);
								if v159 {
									v171 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v158, v100);
									v172 = bsl_r(v158, v171, v109);
									(v108, v109, v110) = (v158, v172, v157);
									continue 'l9;
								} else {
									v113 = v157;
									break 'b14;
								}
							} else {
								v113 = v110;
								break 'b14;
							}
						} else {
							v113 = v110;
							break 'b14;
						}
					}
					v114 = bsl_r(v83, v113, splat(0u32 as u32));
					v87 = v114;
					break 'b5;
				}
			} else {
				v87 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v87 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v87;
}

/// `consolidate_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i403d8fa7060f1dbb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
	v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v3, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v3);
	v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v3, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v3, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v3);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v3, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25700), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25700)) as *const u8, iota(0), 104);
	v51 = fla((cx.fp as u64).wrapping_add(25688), 104);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(25688)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(v50, v52), splat(0u32 as u32));
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i404345e4380a15a0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v12: i32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v35: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v72: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = 0i32;
		v15 = (l64(a0)[first(&v1) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 15] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			(v31, v32, v33, v34) = (v1, splat(0u32 as u32), splat(v12 as u32), v6);
			'l3: loop {
				'b9: {
					v35 = any(&v31);
					if v35 {
						v43 = clt_r(v32, a3);
						v44 = and_r(v31, v43);
						v45 = any(&v44);
						if v45 {
							v49 = lda_u64(add64(a0, splat64(280u64 as u64)), v44);
							v55 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a1, a2, and_r((lo::<1, 2>(shrv64(v49, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v32), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)));
							v56 = (words1(v32)[first(&v44) & 15] as u32);
							v57 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v44, a0, v56);
							v59 = ne64(v55, v57);
							v60 = and_r(v44, v59);
							v62 = lt64s(v55, v57);
							v63 = bic_r(v60, v62);
							v65 = bsl_r(v60, bsl_r(v63, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v33);
							v66 = orr_r(v34, v60);
							v67 = bic_r(v44, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v32, splat(1u32 as u32)), v32);
								(v31, v32, v33, v34) = (v67, v72, v65, v66);
								continue 'l3;
							} else {
								(v37, v38) = (v66, v65);
								break 'b9;
							}
						} else {
							(v37, v38) = (v34, v33);
							break 'b9;
						}
					} else {
						(v37, v38) = (v34, v33);
						break 'b9;
					}
				}
				v39 = bic_r(v1, v37);
				v40 = bsl_r(v39, splat((0i64 as i32) as u32), v38);
				v29 = v40;
				break 'b4;
			}
		} else {
			v27 = ic84bf8b54301ae6b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, a2, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}

/// `chains_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i404875362e79cb44(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v144: u32;
	let mut v147: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7680);
	v48 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v54 = cne_r(a27, splat(0u32 as u32));
	v55 = and_r(v6, v54);
	v56 = bic_r(v6, v55);
	v57 = any(&v56);
	if v57 {
		'b7: {
			if ((v42 == 0u32)) {
				v62 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 16], &v56, 176);
				v64 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v56, v62);
				v66 = ne64(v64, splat64(0u64 as u64));
				v67 = and_r(v56, v66);
				v68 = any(&v67);
				if v68 {
					sta_u32(add64(v64, splat64(0u64 as u64)), v67, splat(0u32 as u32));
					sta_u32(add64(v64, splat64(4u64 as u64)), v67, splat(0u32 as u32));
					sta_u32(add64(v64, splat64(8u64 as u64)), v67, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v57 {
				if ((0u32 < v44)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v56, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v56, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v56, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v56, v109);
							if v111 {
								v136 = a2.wrapping_add(((v80.wrapping_mul(v46) as u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v47 as u64); 16], &v110, 176);
								v139 = i5d7931b88961e5c0(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v137, splat64(v136 as u64));
								v142 = v139;
								break 'b25;
							} else {
								v142 = splat(v41 as u32);
								break 'b25;
							}
						}
						v144 = (words1(bsl_r(v132, splat(0u32 as u32), v142))[first(&v56) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, v87, a3, v144);
						if v57 {
							v147 = v80.wrapping_add(1u32);
							if v57 {
								if ((v147 < v44)) {
									v80 = v147;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v56, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i406b931a9931c31c(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i7f0e70b38f91b2ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

