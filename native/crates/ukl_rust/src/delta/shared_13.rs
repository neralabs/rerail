//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn i3785d08510cdf690(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v58: i64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v235: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v265: u64;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: u64;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v260: R<2>;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	v8 = k;
	v58 = 0i64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(48128);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v8, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v8, v110);
		v112 = bic_r(v8, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v65, v128);
			v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = iad160a0878844619(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v126, v129, v93, v131, v133);
			v135 = mul_r(splat(8u32 as u32), v93);
			v138 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(3u32 as u32))));
			v141 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v138), 1);
			v142 = ceq_r(v134, splat(4294967295u32 as u32));
			v145 = orr_r(v142, ceq_r(v141, splat(268435455u32 as u32)));
			v146 = and_r(v112, v145);
			v147 = orr_r(v111, v146);
			v148 = bic_r(v112, v147);
			v149 = any(&v148);
			if v149 {
				v154 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(5u32 as u32))));
				v156 = add64(splat64(v129 as u64), cat_w(v154, R([vdupq_n_u32(0); 2])));
				v157 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v154), 1);
				v160 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(0u32 as u32))));
				v163 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v160), 1);
				v164 = mul_r(splat(8u32 as u32), v163);
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(2u32 as u32))));
				v170 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v167), 1);
				v173 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32))));
				v176 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v173), 1);
				v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(1u32 as u32))));
				v182 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v179), 1);
				v184 = ceq_r(v157, splat(6u32 as u32));
				v185 = bic_r(v148, v184);
				v186 = bsl_r(v185, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
				v187 = add_r(splat(2u32 as u32), v134);
				v191 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v148, v187), 4);
				v192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v191);
				(v195, v196, v197) = (v148, splat(0u32 as u32), splat64(v58 as u64));
				'l13: loop {
					'b18: {
						v198 = any(&v195);
						if v198 {
							v214 = clt_r(v196, v182);
							v215 = and_r(v195, v214);
							v216 = any(&v215);
							if v216 {
								'b23: {
									v219 = fla((cx.fp as u64).wrapping_add(31232), 176);
									cpy(at((cx.fp as u64).wrapping_add(31232), iota(0), 176), [(v65 as u64); 8], &v215, 176);
									v221 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v219, v170, v176);
									v222 = fla((cx.fp as u64).wrapping_add(37632), 80);
									i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v219, v221);
									v224 = fla((cx.fp as u64).wrapping_add(49664), 80);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v215, 80);
									v226 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v222, v176, v196);
									v227 = bsl_w(v215, v226, v197);
									v228 = add_r(v196, splat(1u32 as u32));
									v230 = clt_r(v228, v182);
									v231 = and_r(v215, v230);
									v232 = any(&v231);
									if v232 {
										v235 = fla((cx.fp as u64).wrapping_add(23296), 128);
										sta_u64(add64(v235, mul64(cat_w(v196, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v231, v227);
										break 'b23;
									} else {
										break 'b23;
									}
								}
								v242 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v245 = and_r(v242, ceq_r(v228, v182));
								v246 = and_r(v215, v245);
								v249 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(2u32 as u32))));
								v252 = ld_u32(base_on(&v246, 0u64.wrapping_add((v129 as u64))), ix_on(v246, v249), 1);
								i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v215, v192, v141, v196, bsl_w(v246, cat_w(sub_r(splat(4294967295u32 as u32), v252), R([vdupq_n_u32(0); 2])), v227));
								v257 = bic_r(v215, v147);
								v258 = any(&v257);
								if v258 {
									v260 = bsl_r(v257, v228, v196);
									(v195, v196, v197) = (v257, v260, v227);
									continue 'l13;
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
					v200 = v186;
					v202 = lda_u64(add64(v192, splat64(600u64 as u64)), v148);
					v207 = add64(v192, add64(v202, cat_w(mul_r(splat(4u32 as u32), v141), R([vdupq_n_u32(0); 2]))));
					v208 = v200;
					sta_u32(v207, v148, v208);
					i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v192, v141, v208);
					if ((v133 != 4u32)) {
						return ;
					} else {
						if v149 {
							v265 = (cx.fp as u64).wrapping_add(27392);
							v266 = v79.wrapping_add(40u64);
							v267 = (((v266 as u64)) as *const u32).read_unaligned();
							v268 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v267);
							v269 = (cx.fp as u64).wrapping_add(28928);
							i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v79, v129, v268, 2u32, v131, v133);
							v271 = (cx.fp as u64).wrapping_add(34304);
							core::ptr::copy((v271 as u64) as *const u8, (v269 as u64) as *mut u8, 48);
							core::ptr::copy((v269 as u64) as *const u8, (v265 as u64) as *mut u8, 48);
							v274 = (((v266 as u64)) as *const u32).read_unaligned();
							v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v274);
							v276 = fla((cx.fp as u64).wrapping_add(23296), 128);
							v277 = sub_r(v182, splat(1u32 as u32));
							v278 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i1d06eab834bdbf53(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v126, v265, v275, v134, v276, v277, true, orr_r(v278, add_r(v141, splat(1u32 as u32))));
							v283 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v284 = bic_r(v148, v283);
							{ let i = words2(v154); stj_u32(v148, bsl_r(v284, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v288 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v289 = and_r(v148, v288);
							v290 = any(&v289);
							if v290 {
								v293 = (((v266 as u64)) as *const u32).read_unaligned();
								v294 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v289, v65, v293);
								v296 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								if4d725fd541e9eb5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v289, splat64(v294 as u64), splat(v296 as u32), v134, v192, v141);
								return ;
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
		} else {
			return ;
		}
	}
}

/// `ukl_sg_inclusive_sum_ref`, called.
pub(super) unsafe fn i37b8a2e1a74c960a(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u32;
	v0 = k;
	v4 = 0u32;
	(v7, v8, v9) = (a0, 1u32, splat(v4 as u32));
	'l1: loop {
		v10 = { let v = words2(v7); let l = words2(splat(v8 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
		v11 = iota(cx.lid0 % 32);
		v13 = cge_r(v11, splat(v8 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = bsl_r(v15, v7, bsl_r(v14, v10, v9));
		v19 = cge_r(a1, splat(v8 as u32));
		v20 = and_r(v0, v19);
		v22 = bsl_r(v20, add_r(v7, v17), v7);
		v23 = any(&v0);
		if v23 {
			v25 = v8.wrapping_shl(1u32 as u32);
			if v23 {
				if ((v25 < 8u32)) {
					(v7, v8, v9) = (v22, v25, v17);
					continue 'l1;
				} else {
					return v22;
				}
			} else {
				return v22;
			}
		} else {
			return v22;
		}
	}
}

/// `enc_resid`, called.
pub(super) unsafe fn i37ee9115bb7c9799(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<4>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(1024), 16);
	v9 = fla((cx.fp as u64).wrapping_add(5376), 16);
	{ let i = words2(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5384), 16);
	{ let i = words2(iota(0)); stj_u64(v1, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6144), 16);
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(1536), &v1, 16);
	v20 = fla((cx.fp as u64).wrapping_add(2048), 16);
	v21 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i46f26d1637f0fd62(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v23 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	cpyb((cx.fp as u64).wrapping_add(2048), (cx.fp as u64).wrapping_add(2560), &v1, 16);
	v26 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v27 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2048)) as *const u8, iota(0), 16);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v27, v28), |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v32 = fla((cx.fp as u64).wrapping_add(1032), 16);
	v33 = ld_u64(((cx.fp as u64).wrapping_add(1032)) as *const u8, iota(0), 16);
	v34 = v33;
	v35 = fla((cx.fp as u64).wrapping_add(2056), 16);
	v36 = ld_u64(((cx.fp as u64).wrapping_add(2056)) as *const u8, iota(0), 16);
	v38 = add64(v34, v36);
	v39 = ld_u64(((cx.fp as u64).wrapping_add(3072)) as *const u8, iota(0), 16);
	v40 = ld_u64(((cx.fp as u64).wrapping_add(1024)) as *const u8, iota(0), 16);
	v42 = lt64(v39, v40);
	v43 = bic_r(v1, v42);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v38, cat_w(bsl_r(v43, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, a0, |j| (((cx.fp as u64).wrapping_add(5376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64).wrapping_add(5384)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(6144), (cx.fp as u64).wrapping_add(5376), &v1, 16);
	v54 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v56 = fla((cx.fp as u64).wrapping_add(3584), 16);
	i42b3ca7be1642b06(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, v54, v26);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v59 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `src_item`, called.
pub(super) unsafe fn i38034171e6f84b06(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v13: i64;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v117: R<4>;
	let mut v121: R<4>;
	let mut v126: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v13 = 0i64;
		v14 = fla((cx.fp as u64).wrapping_add(7424), 80);
		v16 = lda_u32(add64(a0, splat64(192u64 as u64)), v2);
		v17 = fla((cx.fp as u64).wrapping_add(9984), 80);
		v18 = (l64(a0)[first(&v2) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, v16);
			v25 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		} else {
			i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v18, v16);
			v29 = fla((cx.fp as u64).wrapping_add(27136), 80);
			cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(27136), &v2, 80);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v2, 80);
	(v34, v35, v36, v37, v38, v39, v40) = (v2, a1, splat(0u32 as u32), splat(v10 as u32), splat64(v13 as u64), splat(v10 as u32), v8);
	'l4: loop {
		'b9: {
			v41 = fla((cx.fp as u64).wrapping_add(7472), 80);
			v42 = ld_u32(((cx.fp as u64).wrapping_add(7472)) as *const u8, iota(0), 80);
			v43 = fla((cx.fp as u64).wrapping_add(7468), 80);
			v44 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
			v45 = sub_r(v42, v44);
			v46 = i17d5ea36d93c24c6(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v34, v14);
			v47 = add_r(v45, v46);
			v48 = clt_r(v35, v47);
			v49 = v48;
			v50 = bic_r(v34, v49);
			v51 = add_r(v36, splat(1u32 as u32));
			v53 = lda_u32(add64(a0, splat64(196u64 as u64)), v50);
			v56 = orr_r(v48, ceq_r(v51, v53));
			v57 = and_r(v34, v56);
			v58 = any(&v57);
			if v58 {
				'b10: {
					sta_u8(a3, v57, and_r(cge_r(v35, v45), splat(1)));
					v62 = cne_r(lda_u8(a3, v57), R([vdupq_n_u32(0); 2]));
					v63 = v62;
					v64 = and_r(v57, v63);
					v65 = bic_r(v57, v63);
					v66 = any(&v64);
					if v66 {
						v76 = fla((cx.fp as u64).wrapping_add(7440), 80);
						v77 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v78 = ld_u64(((cx.fp as u64).wrapping_add(7440)) as *const u8, iota(0), 80);
						v80 = lda_u32(add64(v78, splat64(8u64 as u64)), v64);
						v81 = bsl_r(v64, v80, v37);
						v84 = idae6ae3260372046(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v64, v77, 0u32, sub_r(add_r(v81, v35), v45), splat(1u32 as u32), 0u64);
						v86 = bsl_w(v64, v84, v38);
						v88 = bsl_r(v64, (lo::<2, 4>(v86)), v39);
						(v91, v92, v93) = (v88, v81, v86);
						break 'b10;
					} else {
						(v91, v92, v93) = (v39, v37, v38);
						break 'b10;
					}
				}
				v94 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
				v96 = bsl_r(v65, add_r(v94, v35), v91);
				sta_u32(a2, v57, v96);
				v98 = fla((cx.fp as u64).wrapping_add(15872), 80);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(7424), &v57, 80);
				v100 = orr_r(v40, v57);
				(v69, v70, v71, v72) = (v100, v92, v93, v96);
				break 'b9;
			} else {
				(v69, v70, v71, v72) = (v40, v37, v38, v39);
				break 'b9;
			}
		}
		'b15: {
			v73 = bic_r(v34, v69);
			v74 = any(&v73);
			if v74 {
				'b16: {
					v103 = bsl_r(v73, sub_r(v35, v47), v35);
					v104 = fla((cx.fp as u64).wrapping_add(7476), 80);
					v105 = ld_u32(((cx.fp as u64).wrapping_add(7476)) as *const u8, iota(0), 80);
					v106 = fla((cx.fp as u64).wrapping_add(13312), 80);
					v107 = (l64(a0)[first(&v73) & 7] as u64);
					v109 = eq64(a0, splat64(v107 as u64));
					v110 = bic_r(v73, v109);
					v111 = any(&v110);
					if v111 {
						i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, a0, v105);
						v117 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					} else {
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v73, v107, v105);
						v121 = fla((cx.fp as u64).wrapping_add(27136), 80);
						cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(27136), &v73, 80);
						break 'b16;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(13312), &v73, 80);
				v114 = v103;
				break 'b15;
			} else {
				v114 = v35;
				break 'b15;
			}
		}
		if v74 {
			v126 = bsl_r(v73, v51, v36);
			if v74 {
				(v34, v35, v36, v37, v38, v39, v40) = (v73, v114, v126, v70, v71, v72, v69);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
pub(super) unsafe fn i3808afbac743e7f1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v34 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v34), 1);
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v44 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
							v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v44), 1);
							v29 = v47;
							break 'b6;
						} else {
							v52 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v55 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v52), 1);
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v18), 1);
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i381f46c9b5c3aa79(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v71: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v127: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v150: R<2>;
	let mut v146: u32;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v162: u64;
	let mut v164: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v258: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v228: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v242: u32;
	let mut v243: bool;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v229: R<2>;
	let mut v231: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v321: bool;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: u32;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v375: bool;
	let mut v306: R<2>;
	let mut v348: u32;
	let mut v349: bool;
	let mut v350: R<2>;
	let mut v353: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v419: bool;
	let mut v315: R<2>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v396: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v370: R<2>;
	let mut v406: R<2>;
	let mut v454: u32;
	let mut v455: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<4>;
	let mut v611: R<4>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v479: bool;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v626: bool;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: bool;
	let mut v596: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: u32;
	let mut v643: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v662: R<2>;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: R<4>;
	let mut v667: u64;
	let mut v668: u32;
	let mut v669: u32;
	let mut v670: R<4>;
	let mut v672: u64;
	let mut v674: u64;
	let mut v675: i64;
	let mut v676: R<4>;
	let mut v678: i32;
	let mut v679: u32;
	let mut v681: u32;
	let mut v684: i64;
	let mut v685: R<4>;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<4>;
	let mut v705: R<4>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v1063: R<2>;
	let mut v1064: R<2>;
	let mut v1065: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: bool;
	let mut v534: R<2>;
	let mut v535: bool;
	let mut v713: u32;
	let mut v714: bool;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v1076: u64;
	let mut v1078: u32;
	let mut v1082: R<2>;
	let mut v1083: R<2>;
	let mut v1084: bool;
	let mut v592: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v744: bool;
	let mut v728: R<2>;
	let mut v729: bool;
	let mut v1086: u64;
	let mut v552: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: bool;
	let mut v1034: R<2>;
	let mut v563: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v766: R<2>;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v789: u32;
	let mut v577: u32;
	let mut v578: u32;
	let mut v579: bool;
	let mut v580: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v588: R<2>;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v810: R<2>;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v1030: R<2>;
	let mut v819: bool;
	let mut v844: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v821: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v857: R<2>;
	let mut v860: R<2>;
	let mut v863: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v827: R<2>;
	let mut v828: bool;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v836: R<4>;
	let mut v837: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v871: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v886: R<2>;
	let mut v887: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v949: R<2>;
	let mut v950: R<2>;
	let mut v951: R<2>;
	let mut v952: R<2>;
	let mut v892: R<2>;
	let mut v894: R<2>;
	let mut v899: bool;
	let mut v953: bool;
	let mut v903: R<2>;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v901: R<2>;
	let mut v959: R<2>;
	let mut v960: R<2>;
	let mut v961: bool;
	let mut v955: R<2>;
	let mut v956: R<2>;
	let mut v914: u32;
	let mut v915: u32;
	let mut v916: bool;
	let mut v917: R<2>;
	let mut v920: R<2>;
	let mut v966: R<2>;
	let mut v967: R<2>;
	let mut v970: R<2>;
	let mut v971: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v978: R<2>;
	let mut v979: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v985: R<2>;
	let mut v988: R<2>;
	let mut v990: R<2>;
	let mut v991: R<2>;
	let mut v992: R<2>;
	let mut v993: bool;
	let mut v921: R<2>;
	let mut v922: bool;
	let mut v934: R<2>;
	let mut v936: R<2>;
	let mut v942: R<2>;
	let mut v944: R<2>;
	let mut v997: R<2>;
	let mut v998: u32;
	let mut v999: u32;
	let mut v1000: bool;
	let mut v1001: R<2>;
	let mut v1004: R<2>;
	let mut v1021: R<2>;
	let mut v1023: R<4>;
	let mut v1024: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1008: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1018: R<2>;
	v28 = k;
	v58 = 0u32;
	v60 = R([vdupq_n_u32(0); 2]);
	v71 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				v161 = (cx.fp as u64).wrapping_add(19968);
				v162 = (cx.fp as u64).wrapping_add(26624);
				ib62032ab51178294(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v164 = (cx.fp as u64).wrapping_add(59904);
				core::ptr::copy((v164 as u64) as *const u8, (v162 as u64) as *mut u8, 208);
				core::ptr::copy((v162 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
				v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
				v170 = i7dc132019a802865(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
				v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v177 = v169.wrapping_add(504u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				(v181, v182, v183) = (v157, splat(0u32 as u32), splat(v58 as u32));
				'l13: loop {
					'b18: {
						v184 = any(&v181);
						if v184 {
							v187 = clt_r(v182, splat(v170 as u32));
							v188 = and_r(v181, v187);
							v189 = any(&v188);
							if v189 {
								'b25: {
									v193 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v182));
									v196 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v193), 1);
									v197 = add_r(v193, splat(4u32 as u32));
									v200 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v197), 1);
									v201 = add_r(v193, splat(12u32 as u32));
									v204 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v188, v201), 1);
									v205 = ceq_r(v204, splat(0u32 as u32));
									v208 = and_r(v205, cgt_r(v200, splat(0u32 as u32)));
									v209 = and_r(v188, v208);
									v210 = any(&v209);
									if v210 {
										'b29: {
											v214 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v196));
											v217 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v214), 1);
											v218 = add_r(v217, splat(20u32 as u32));
											v221 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v209, v218), 1);
											v222 = cne_r(v221, splat(0u32 as u32));
											v223 = v222;
											v224 = and_r(v209, v223);
											v225 = any(&v224);
											if v225 {
												v242 = (words2(v217)[first(&v224) & 7] as u32);
												v243 = if930789122f90fb5(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v224, v169, v242);
												v244 = bsl_r(v224, splat(if v243 { u32::MAX } else { 0 }), v222);
												v247 = v244;
												break 'b29;
											} else {
												v247 = v222;
												break 'b29;
											}
										}
										v248 = bsl_r(v209, v247, splat(if false { u32::MAX } else { 0 }));
										v228 = v248;
										break 'b25;
									} else {
										v228 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v229 = add_r(v193, splat(8u32 as u32));
								v231 = add64(splat64(v169 as u64), cat_w(v229, R([vdupq_n_u32(0); 2])));
								v232 = v228;
								v233 = and_r(v188, v232);
								v234 = bic_r(v188, v232);
								v236 = bsl_r(v234, splat(0u32 as u32), bsl_r(v233, splat(1u32 as u32), v183));
								v237 = (words2(v236)[first(&v188) & 7] as u32);
								{ let i = words2(v229); stj_u32(v188, splat(v237 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v239 = bic_r(v188, v156);
								v240 = any(&v239);
								if v240 {
									v251 = bsl_r(v239, add_r(v182, splat(1u32 as u32)), v182);
									(v181, v182, v183) = (v239, v251, v236);
									continue 'l13;
								} else {
									(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b18;
								}
							} else {
								(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b18;
							}
						} else {
							(v254, v255, v256, v257) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(if v71 { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					'l18: loop {
						'b28: {
							v258 = any(&v254);
							if v258 {
								v261 = clt_r(v255, splat(v170 as u32));
								v262 = and_r(v254, v261);
								v263 = any(&v262);
								if v263 {
									'b36: {
										v267 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v255));
										v268 = add_r(v267, splat(8u32 as u32));
										v270 = add64(splat64(v169 as u64), cat_w(v268, R([vdupq_n_u32(0); 2])));
										v271 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v262, v268), 1);
										v273 = cne_r(and_r(v271, splat(1u32 as u32)), splat(0u32 as u32));
										v274 = v273;
										v275 = and_r(v262, v274);
										v276 = any(&v275);
										if v276 {
											v281 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v267), 1);
											v283 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v281));
											v286 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v283), 1);
											v287 = add_r(v286, splat(8u32 as u32));
											v290 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v275, v287), 1);
											v291 = bsl_r(v275, v290, v256);
											v292 = (words2(v291)[first(&v275) & 7] as u32);
											v293 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v275, v169, v170, v176, v292, v292);
											v294 = bsl_r(v275, splat(if v293 { u32::MAX } else { 0 }), v257);
											v295 = v293;
											v296 = bsl_r(v275, splat(if v295 { u32::MAX } else { 0 }), v273);
											(v299, v300, v301) = (v296, v291, v294);
											break 'b36;
										} else {
											(v299, v300, v301) = (v273, v256, v257);
											break 'b36;
										}
									}
									'b46: {
										v302 = v299;
										v303 = and_r(v262, v302);
										v304 = any(&v303);
										if v304 {
											v306 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v303, v268), 1);
											{ let i = words2(v268); stj_u32(v303, orr_r(v306, splat(2u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b46;
										} else {
											break 'b46;
										}
									}
									v311 = bic_r(v262, v156);
									v312 = any(&v311);
									if v312 {
										v315 = bsl_r(v311, add_r(v255, splat(1u32 as u32)), v255);
										(v254, v255, v256, v257) = (v311, v315, v300, v301);
										continue 'l18;
									} else {
										(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
										break 'b28;
									}
								} else {
									(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
									break 'b28;
								}
							} else {
								(v318, v319, v320) = (v157, splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }));
								break 'b28;
							}
						}
						'l28: loop {
							'b39: {
								v321 = any(&v318);
								if v321 {
									v324 = clt_r(v319, splat(v170 as u32));
									v325 = and_r(v318, v324);
									v326 = any(&v325);
									if v326 {
										'b47: {
											v330 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v319));
											v331 = add_r(v330, splat(12u32 as u32));
											v334 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v325, v331), 1);
											v335 = ceq_r(v334, splat(0u32 as u32));
											v336 = v335;
											v337 = and_r(v325, v336);
											v338 = add_r(v330, splat(4u32 as u32));
											v341 = ld_u32(base_on(&v337, 0u64.wrapping_add((v169 as u64))), ix_on(v337, v338), 1);
											v344 = bsl_r(v325, and_r(v335, cgt_r(v341, splat(0u32 as u32))), v320);
											v345 = (words2(v344)[first(&v325) & 7] != 0);
											if v345 {
												v348 = (words2(v319)[first(&v325) & 7] as u32);
												v349 = i6b8c6bbf330ee88f(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v325, v169, v170, v176, v348);
												v350 = bsl_r(v325, splat(if v349 { u32::MAX } else { 0 }), splat(if v345 { u32::MAX } else { 0 }));
												v353 = v350;
												break 'b47;
											} else {
												v353 = splat(if v345 { u32::MAX } else { 0 });
												break 'b47;
											}
										}
										'b59: {
											v354 = v353;
											v355 = and_r(v325, v354);
											v356 = any(&v355);
											if v356 {
												v358 = add_r(v330, splat(8u32 as u32));
												v360 = add64(splat64(v169 as u64), cat_w(v358, R([vdupq_n_u32(0); 2])));
												v361 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v355, v358), 1);
												{ let i = words2(v358); stj_u32(v355, orr_r(v361, splat(8u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v366 = bic_r(v325, v156);
										v367 = any(&v366);
										if v367 {
											v370 = bsl_r(v366, add_r(v319, splat(1u32 as u32)), v319);
											(v318, v319, v320) = (v366, v370, v344);
											continue 'l28;
										} else {
											(v373, v374) = (v157, splat(0u32 as u32));
											break 'b39;
										}
									} else {
										(v373, v374) = (v157, splat(0u32 as u32));
										break 'b39;
									}
								} else {
									(v373, v374) = (v157, splat(0u32 as u32));
									break 'b39;
								}
							}
							'l39: loop {
								'b50: {
									v375 = any(&v373);
									if v375 {
										v378 = clt_r(v374, splat(v170 as u32));
										v379 = and_r(v373, v378);
										v380 = any(&v379);
										if v380 {
											'b60: {
												v384 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v374));
												v385 = add_r(v384, splat(8u32 as u32));
												v388 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v379, v385), 1);
												v391 = cne_r(and_r(v388, splat(8u32 as u32)), splat(0u32 as u32));
												v392 = and_r(v379, v391);
												v393 = any(&v392);
												if v393 {
													v396 = add_r(v384, splat(12u32 as u32));
													{ let i = words2(v396); stj_u32(v392, splat(9u32 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v402 = bic_r(v379, v156);
											v403 = any(&v402);
											if v403 {
												v406 = bsl_r(v402, add_r(v374, splat(1u32 as u32)), v374);
												(v373, v374) = (v402, v406);
												continue 'l39;
											} else {
												(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
												break 'b50;
											}
										} else {
											(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
											break 'b50;
										}
									} else {
										(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v157, splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32));
										break 'b50;
									}
								}
								'l50: loop {
									'b63: {
										v419 = any(&v409);
										if v419 {
											v428 = clt_r(v410, splat(v170 as u32));
											v429 = and_r(v409, v428);
											v430 = any(&v429);
											if v430 {
												'b73: {
													v434 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v410));
													v437 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v434), 1);
													v438 = add_r(v434, splat(4u32 as u32));
													v441 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v438), 1);
													v442 = add_r(v434, splat(12u32 as u32));
													v445 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v429, v442), 1);
													v447 = cne_r(v445, splat(0u32 as u32));
													v448 = and_r(v429, v447);
													v449 = bic_r(v429, v448);
													v450 = bic_r(v449, v156);
													v451 = any(&v450);
													if v451 {
														v454 = (words2(v410)[first(&v450) & 7] as u32);
														v455 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v450, v169, v170, v176, v454);
														(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v450, splat(0u32 as u32), v411, v412, v413, v414, v415, v416, v417, v418);
														'l72: loop {
															v479 = any(&v469);
															if v479 {
																v482 = clt_r(v470, v441);
																v483 = and_r(v469, v482);
																v484 = any(&v483);
																if v484 {
																	'b98: {
																		'b94: {
																			v489 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), add_r(v437, v470)));
																			v492 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v489), 1);
																			v493 = add_r(v492, splat(20u32 as u32));
																			v496 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v493), 1);
																			v498 = ceq_r(v496, splat(0u32 as u32));
																			v499 = and_r(v483, v498);
																			v500 = bsl_r(v499, splat(0u32 as u32), v471);
																			v501 = bic_r(v483, v499);
																			v503 = ceq_r(v496, splat(2u32 as u32));
																			v504 = and_r(v501, v503);
																			v505 = bsl_r(v504, splat(3u32 as u32), v500);
																			v506 = orr_r(v499, v504);
																			v507 = bic_r(v501, v506);
																			v508 = add_r(v492, splat(16u32 as u32));
																			v511 = ld_u32(base_on(&v507, 0u64.wrapping_add((v169 as u64))), ix_on(v507, v508), 1);
																			v513 = ceq_r(v511, splat(4294967295u32 as u32));
																			v514 = and_r(v507, v513);
																			v515 = bic_r(v507, v513);
																			v517 = bsl_r(v515, splat(2u32 as u32), bsl_r(v514, splat(1u32 as u32), v472));
																			v518 = bsl_r(v507, v517, v505);
																			v519 = (words2(v518)[first(&v483) & 7] as u32);
																			if v455 {
																				if ((v519 == 3u32)) {
																					(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																					break 'b98;
																				} else {
																					break 'b94;
																				}
																			} else {
																				break 'b94;
																			}
																		}
																		if v484 {
																			'b112: {
																				if ((v519 == 0u32)) {
																					v541 = bsl_r(v483, add_r(v473, splat(1u32 as u32)), v473);
																					(v545, v546, v547, v548) = (v541, v474, v475, v476);
																					break 'b112;
																				} else {
																					if ((v519 == 1u32)) {
																						v552 = bsl_r(v483, add_r(v474, splat(1u32 as u32)), v474);
																						(v545, v546, v547, v548) = (v473, v552, v475, v476);
																						break 'b112;
																					} else {
																						if ((v519 == 2u32)) {
																							v557 = bsl_r(v483, add_r(v475, splat(1u32 as u32)), v475);
																							(v545, v546, v547, v548) = (v473, v474, v557, v476);
																							break 'b112;
																						} else {
																							v560 = bsl_r(v483, add_r(v476, splat(1u32 as u32)), v476);
																							(v545, v546, v547, v548) = (v473, v474, v475, v560);
																							break 'b112;
																						}
																					}
																				}
																			}
																			if ((v519 == 2u32)) {
																				'b129: {
																					v563 = add_r(add_r(v492, splat(48u32 as u32)), splat(4u32 as u32));
																					v566 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v563), 1);
																					v567 = add_r(v492, splat(8u32 as u32));
																					v570 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v483, v567), 1);
																					v571 = ceq_r(v566, v570);
																					v572 = v571;
																					v573 = bic_r(v483, v572);
																					v574 = any(&v573);
																					if v574 {
																						v577 = (words2(v566)[first(&v573) & 7] as u32);
																						v578 = (words2(v570)[first(&v573) & 7] as u32);
																						v579 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v573, v169, v170, v176, v577, v578);
																						v580 = bsl_r(v573, splat(if v579 { u32::MAX } else { 0 }), v571);
																						v583 = v580;
																						break 'b129;
																					} else {
																						v583 = v571;
																						break 'b129;
																					}
																				}
																				v584 = bsl_r(v483, v583, v477);
																				v585 = (words2(v584)[first(&v483) & 7] != 0);
																				if v585 {
																					v588 = bsl_r(v483, add_r(v478, splat(1u32 as u32)), v478);
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v588);
																					break 'b98;
																				} else {
																					(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v584, v478);
																					break 'b98;
																				}
																			} else {
																				(v528, v529, v530, v531, v532, v533) = (v545, v546, v547, v548, v477, v478);
																				break 'b98;
																			}
																		} else {
																			(v528, v529, v530, v531, v532, v533) = (v473, v474, v475, v476, v477, v478);
																			break 'b98;
																		}
																	}
																	v534 = bic_r(v483, v156);
																	v535 = any(&v534);
																	if v535 {
																		v592 = bsl_r(v534, add_r(v470, splat(1u32 as u32)), v470);
																		(v469, v470, v471, v472, v473, v474, v475, v476, v477, v478) = (v534, v592, v518, v517, v528, v529, v530, v531, v532, v533);
																		continue 'l72;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465) = (v518, v517, v528, v529, v530, v531, v532, v533);
																		break 'b73;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																	break 'b73;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465) = (v471, v472, v473, v474, v475, v476, v477, v478);
																break 'b73;
															}
														}
													} else {
														(v458, v459, v460, v461, v462, v463, v464, v465) = (v411, v412, v413, v414, v415, v416, v417, v418);
														break 'b73;
													}
												}
												v466 = bic_r(v429, v156);
												v467 = any(&v466);
												if v467 {
													v596 = bsl_r(v466, add_r(v410, splat(1u32 as u32)), v410);
													(v409, v410, v411, v412, v413, v414, v415, v416, v417, v418) = (v466, v596, v458, v459, v460, v461, v462, v463, v464, v465);
													continue 'l50;
												} else {
													(v421, v422, v423, v424, v425) = (v460, v461, v462, v465, v463);
													break 'b63;
												}
											} else {
												(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
												break 'b63;
											}
										} else {
											(v421, v422, v423, v424, v425) = (v413, v414, v415, v418, v416);
											break 'b63;
										}
									}
									if v158 {
										v600 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v421));
										v602 = add_r(v600, mul_r(splat(4u32 as u32), v422));
										v604 = add_r(v602, mul_r(splat(4u32 as u32), v423));
										(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v157, splat(0u32 as u32), splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v71 { u32::MAX } else { 0 }), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32));
										'l74: loop {
											'b85: {
												v626 = any(&v607);
												if v626 {
													v637 = clt_r(v608, splat(v170 as u32));
													v638 = and_r(v607, v637);
													v639 = any(&v638);
													if v639 {
														'b95: {
															v643 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v608));
															v646 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v643), 1);
															v647 = add_r(v643, splat(4u32 as u32));
															v650 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v647), 1);
															v651 = add_r(v643, splat(12u32 as u32));
															v654 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v638, v651), 1);
															v656 = cne_r(v654, splat(0u32 as u32));
															v657 = and_r(v638, v656);
															v658 = any(&v657);
															if v658 {
																v662 = bsl_r(v657, add_r(v609, splat(1u32 as u32)), v609);
																v663 = (cx.fp as u64).wrapping_add(20144);
																v664 = (((v663 as u64)) as *const u32).read_unaligned();
																v665 = fla((cx.fp as u64).wrapping_add(45568), 176);
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 8], &v657, 176);
																v667 = (l64(v665)[first(&v657) & 7] as u64);
																v668 = (words2(v608)[first(&v657) & 7] as u32);
																v669 = ib8b5b1dbfe65381b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v664, v668);
																v670 = fla((cx.fp as u64).wrapping_add(51968), 80);
																i71ddea7bf67dc3de(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v669);
																v672 = (cx.fp as u64).wrapping_add(64000);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 8], &v657, 80);
																v674 = (l64(v670)[first(&v657) & 7] as u64);
																v675 = id4b8dfa2b3569724(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 0u32);
																v676 = bsl_w(v657, splat64(v675 as u64), v610);
																v678 = (words2((lo::<2, 4>(v676)))[first(&v657) & 7] as i32);
																v679 = (((v663 as u64)) as *const u32).read_unaligned();
																cpy(at((cx.fp as u64).wrapping_add(45568), iota(0), 176), [(v94 as u64); 8], &v657, 176);
																v681 = ib8b5b1dbfe65381b(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v679, v668);
																i71ddea7bf67dc3de(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v667, v681);
																cpy(at((cx.fp as u64).wrapping_add(51968), iota(0), 80), [(v672 as u64); 8], &v657, 80);
																v684 = id4b8dfa2b3569724(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v657, v674, v668, 1u32);
																v685 = bsl_w(v657, splat64(v684 as u64), v611);
																v687 = (words2((lo::<2, 4>(v685)))[first(&v657) & 7] as u32);
																v688 = ceq_r(v612, splat(0u32 as u32));
																v690 = orr_r(v688, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v678 as u32).0[r]), vreinterpretq_s32_u32(v613.0[r])))));
																v691 = ceq_r(splat(v678 as u32), v613);
																v695 = orr_r(v690, and_r(v691, clt_r(splat(v687 as u32), v614)));
																v696 = and_r(v657, v695);
																v697 = bsl_r(v696, splat(v678 as u32), v613);
																v698 = bsl_r(v696, splat(v687 as u32), v614);
																v699 = bsl_r(v696, v654, v612);
																(v702, v703, v704, v705, v706, v707, v708) = (v657, v662, v676, v685, v699, v697, v698);
																break 'b95;
															} else {
																(v702, v703, v704, v705, v706, v707, v708) = (v60, v609, v610, v611, v612, v613, v614);
																break 'b95;
															}
														}
														'b109: {
															v709 = bic_r(v638, v702);
															v710 = bic_r(v709, v156);
															v711 = any(&v710);
															if v711 {
																v713 = (words2(v608)[first(&v710) & 7] as u32);
																v714 = i9f08afdbb2e71968(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v710, v169, v170, v176, v713);
																(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v710, splat(0u32 as u32), v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																'l108: loop {
																	v744 = any(&v731);
																	if v744 {
																		v747 = clt_r(v732, v650);
																		v748 = and_r(v731, v747);
																		v749 = any(&v748);
																		if v749 {
																			'b135: {
																				'b132: {
																					v752 = add_r(v646, v732);
																					v754 = add_r(splat(v176 as u32), mul_r(splat(4u32 as u32), v752));
																					v757 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v754), 1);
																					v758 = add_r(v757, splat(24u32 as u32));
																					v761 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v758), 1);
																					v762 = add_r(v757, splat(48u32 as u32));
																					v763 = add_r(v757, splat(20u32 as u32));
																					v766 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v763), 1);
																					v768 = ceq_r(v766, splat(0u32 as u32));
																					v769 = and_r(v748, v768);
																					v770 = bsl_r(v769, splat(0u32 as u32), v733);
																					v771 = bic_r(v748, v769);
																					v773 = ceq_r(v766, splat(2u32 as u32));
																					v774 = and_r(v771, v773);
																					v775 = bsl_r(v774, splat(3u32 as u32), v770);
																					v776 = orr_r(v769, v774);
																					v777 = bic_r(v771, v776);
																					v778 = add_r(v757, splat(16u32 as u32));
																					v781 = ld_u32(base_on(&v777, 0u64.wrapping_add((v169 as u64))), ix_on(v777, v778), 1);
																					v783 = ceq_r(v781, splat(4294967295u32 as u32));
																					v784 = and_r(v777, v783);
																					v785 = bic_r(v777, v783);
																					v787 = bsl_r(v785, splat(2u32 as u32), bsl_r(v784, splat(1u32 as u32), v734));
																					v788 = bsl_r(v777, v787, v775);
																					v789 = (words2(v788)[first(&v748) & 7] as u32);
																					if v714 {
																						if ((v789 == 3u32)) {
																							(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																							break 'b135;
																						} else {
																							break 'b132;
																						}
																					} else {
																						break 'b132;
																					}
																				}
																				if v749 {
																					v810 = add_r(v757, splat(8u32 as u32));
																					v812 = add64(splat64(v169 as u64), cat_w(v810, R([vdupq_n_u32(0); 2])));
																					v813 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v748, v810), 1);
																					(v816, v817, v818) = (v748, splat(0u32 as u32), splat(4294967295u32 as u32));
																					'l140: loop {
																						'b145: {
																							v819 = any(&v816);
																							if v819 {
																								v844 = clt_r(v817, splat(8u32 as u32));
																								v847 = and_r(v844, ceq_r(v818, splat(4294967295u32 as u32)));
																								v848 = and_r(v816, v847);
																								v849 = any(&v848);
																								if v849 {
																									v852 = cne_r(v813, splat(0u32 as u32));
																									v853 = v852;
																									v854 = and_r(v848, v853);
																									v857 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(13u32 as u32), v817)));
																									v860 = ld_u32(base_on(&v854, 0u64.wrapping_add((v169 as u64))), ix_on(v854, v857), 1);
																									v863 = and_r(v852, ceq_r(v860, v813));
																									v864 = and_r(v848, v863);
																									v865 = bsl_r(v864, v817, v818);
																									v866 = bic_r(v848, v156);
																									v867 = any(&v866);
																									if v867 {
																										v871 = bsl_r(v866, add_r(v817, splat(1u32 as u32)), v817);
																										(v816, v817, v818) = (v866, v871, v865);
																										continue 'l140;
																									} else {
																										v821 = v865;
																										break 'b145;
																									}
																								} else {
																									v821 = v818;
																									break 'b145;
																								}
																							} else {
																								v821 = v818;
																								break 'b145;
																							}
																						}
																						'b150: {
																							v822 = bic_r(v748, v156);
																							v823 = add_r(v757, splat(44u32 as u32));
																							{ let i = words2(v823); stj_u32(v822, v821, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v827 = ceq_r(v821, splat(4294967295u32 as u32));
																							v828 = (v789 == 0u32);
																							v830 = and_r(v827, splat(if v828 { u32::MAX } else { 0 }));
																							v831 = and_r(v822, v830);
																							v833 = bsl_r(v831, add_r(v735, splat(1u32 as u32)), v735);
																							v834 = add_r(v757, splat(28u32 as u32));
																							v836 = add64(splat64(v169 as u64), cat_w(v834, R([vdupq_n_u32(0); 2])));
																							v837 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v834), 1);
																							v839 = cgt_r(v837, v736);
																							v840 = and_r(v822, v839);
																							v841 = ld_u32(base_on(&v840, 0u64.wrapping_add((v169 as u64))), ix_on(v840, v834), 1);
																							v842 = bsl_r(v840, v841, v736);
																							if v828 {
																								v875 = bsl_r(v822, add_r(v737, splat(1u32 as u32)), v737);
																								v877 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v737));
																								{ let i = words2(v877); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v884, v885, v886, v887, v888, v889) = (v875, v738, v739, v740, v741, v742);
																								break 'b150;
																							} else {
																								if ((v789 == 1u32)) {
																									v892 = bsl_r(v822, add_r(v738, splat(1u32 as u32)), v738);
																									v894 = add_r(v600, mul_r(splat(4u32 as u32), v738));
																									{ let i = words2(v894); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v884, v885, v886, v887, v888, v889) = (v737, v892, v739, v740, v741, v742);
																									break 'b150;
																								} else {
																									'b160: {
																										v899 = (v789 == 2u32);
																										if v899 {
																											'b164: {
																												v903 = add_r(v762, splat(4u32 as u32));
																												v906 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v903), 1);
																												v907 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v810), 1);
																												v908 = ceq_r(v906, v907);
																												v909 = v908;
																												v910 = bic_r(v822, v909);
																												v911 = any(&v910);
																												if v911 {
																													v914 = (words2(v906)[first(&v910) & 7] as u32);
																													v915 = (words2(v907)[first(&v910) & 7] as u32);
																													v916 = ide2975d62a372bd7(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v910, v169, v170, v176, v914, v915);
																													v917 = bsl_r(v910, splat(if v916 { u32::MAX } else { 0 }), v908);
																													v920 = v917;
																													break 'b164;
																												} else {
																													v920 = v908;
																													break 'b164;
																												}
																											}
																											v921 = bsl_r(v822, v920, v739);
																											v922 = (words2(v921)[first(&v822) & 7] != 0);
																											if v922 {
																												v925 = bsl_r(v822, add_r(v740, splat(1u32 as u32)), v740);
																												v927 = add_r(v602, mul_r(splat(4u32 as u32), v740));
																												{ let i = words2(v927); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v884, v885, v886, v887, v888, v889) = (v737, v738, v921, v925, v741, v742);
																												break 'b150;
																											} else {
																												v901 = v921;
																												break 'b160;
																											}
																										} else {
																											v901 = v739;
																											break 'b160;
																										}
																									}
																									if v899 {
																										v934 = bsl_r(v822, add_r(v741, splat(1u32 as u32)), v741);
																										v936 = add_r(v602, mul_r(splat(4u32 as u32), v741));
																										{ let i = words2(v936); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v934, v742);
																										break 'b150;
																									} else {
																										v942 = bsl_r(v822, add_r(v742, splat(1u32 as u32)), v742);
																										v944 = add_r(v604, mul_r(splat(4u32 as u32), v742));
																										{ let i = words2(v944); stj_u32(v822, v752, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v884, v885, v886, v887, v888, v889) = (v737, v738, v901, v740, v741, v942);
																										break 'b150;
																									}
																								}
																							}
																						}
																						(v949, v950, v951, v952) = (v822, splat(0u32 as u32), v762, v743);
																						'l153: loop {
																							'b163: {
																								v953 = any(&v949);
																								if v953 {
																									v959 = clt_r(v950, v761);
																									v960 = and_r(v949, v959);
																									v961 = any(&v960);
																									if v961 {
																										'b173: {
																											v966 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v951), 1);
																											v967 = add_r(v951, splat(4u32 as u32));
																											v970 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v967), 1);
																											v971 = add_r(v951, splat(8u32 as u32));
																											v974 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v971), 1);
																											v975 = add_r(v951, splat(12u32 as u32));
																											v978 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v975), 1);
																											v979 = add_r(v951, splat(28u32 as u32));
																											v982 = ld_u32((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v960, v979), 1);
																											v983 = cne_r(v966, splat(5u32 as u32));
																											v985 = and_r(v983, cne_r(v966, splat(7u32 as u32)));
																											v988 = and_r(v985, ceq_r(and_r(v978, splat(255u32 as u32)), splat(255u32 as u32)));
																											v990 = and_r(v988, cne_r(v982, splat(0u32 as u32)));
																											v991 = v990;
																											v992 = and_r(v960, v991);
																											v993 = any(&v992);
																											if v993 {
																												v997 = orr_r(v974, R(core::array::from_fn(|r| vshlq_u32(v982.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																												v998 = (words2(v970)[first(&v992) & 7] as u32);
																												v999 = (words2(v997)[first(&v992) & 7] as u32);
																												v1000 = i73945fe00172c21e(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v992, v169, v172, v174, v998, v999);
																												v1001 = bsl_r(v992, splat(if v1000 { u32::MAX } else { 0 }), v990);
																												v1004 = v1001;
																												break 'b173;
																											} else {
																												v1004 = v990;
																												break 'b173;
																											}
																										}
																										v1005 = v1004;
																										v1006 = and_r(v960, v1005);
																										v1008 = bsl_r(v1006, add_r(v952, splat(1u32 as u32)), v952);
																										v1013 = bsl_r(v960, add_r(v951, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v974)))), v951);
																										v1014 = bic_r(v960, v156);
																										v1015 = any(&v1014);
																										if v1015 {
																											v1018 = bsl_r(v1014, add_r(v950, splat(1u32 as u32)), v950);
																											(v949, v950, v951, v952) = (v1014, v1018, v1013, v1008);
																											continue 'l153;
																										} else {
																											(v955, v956) = (v1013, v1008);
																											break 'b163;
																										}
																									} else {
																										(v955, v956) = (v951, v952);
																										break 'b163;
																									}
																								} else {
																									(v955, v956) = (v951, v952);
																									break 'b163;
																								}
																							}
																							if v714 {
																								v1021 = add_r(v955, splat(12u32 as u32));
																								v1023 = add64(splat64(v169 as u64), cat_w(v1021, R([vdupq_n_u32(0); 2])));
																								v1024 = ld_u32(base_on(&v822, 0u64.wrapping_add((v169 as u64))), ix_on(v822, v1021), 1);
																								{ let i = words2(v1021); stj_u32(v822, orr_r(v1024, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							} else {
																								(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v833, v842, v884, v885, v886, v887, v888, v889, v956);
																								break 'b135;
																							}
																						}
																					}
																				} else {
																					(v798, v799, v800, v801, v802, v803, v804, v805, v806) = (v735, v736, v737, v738, v739, v740, v741, v742, v743);
																					break 'b135;
																				}
																			}
																			v807 = bic_r(v748, v156);
																			v808 = any(&v807);
																			if v808 {
																				v1030 = bsl_r(v807, add_r(v732, splat(1u32 as u32)), v732);
																				(v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v807, v1030, v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				continue 'l108;
																			} else {
																				(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v788, v787, v798, v799, v800, v801, v802, v803, v804, v805, v806);
																				break 'b109;
																			}
																		} else {
																			(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b109;
																		}
																	} else {
																		(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																		break 'b109;
																	}
																}
															} else {
																(v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727) = (v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625);
																break 'b109;
															}
														}
														v728 = bic_r(v638, v156);
														v729 = any(&v728);
														if v729 {
															v1034 = bsl_r(v728, add_r(v608, splat(1u32 as u32)), v608);
															(v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618, v619, v620, v621, v622, v623, v624, v625) = (v728, v1034, v703, v704, v705, v706, v707, v708, v717, v718, v719, v720, v721, v722, v723, v724, v725, v726, v727);
															continue 'l74;
														} else {
															(v628, v629, v630, v631, v632, v633, v634) = (v727, v703, v720, v719, v706, v707, v708);
															break 'b85;
														}
													} else {
														(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
														break 'b85;
													}
												} else {
													(v628, v629, v630, v631, v632, v633, v634) = (v625, v609, v618, v617, v612, v613, v614);
													break 'b85;
												}
											}
											if v158 {
												'b103: {
													(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v628)[last(&v157)] as u32));
													(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v629)[last(&v157)] as u32));
													(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v630)[last(&v157)] as u32));
													(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v421)[last(&v157)] as u32));
													(((v177 as u64)) as *mut u32).write_unaligned(v178);
													(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v157)] as u32));
													(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v600)[last(&v157)] as u32));
													(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v423)[last(&v157)] as u32));
													(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v602)[last(&v157)] as u32));
													(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v425)[last(&v157)] as u32));
													(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v157)] as u32));
													(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v631)[last(&v157)] as u32));
													(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v157)] as u32));
													v1063 = cne_r(v632, splat(0u32 as u32));
													v1064 = and_r(v157, v1063);
													v1065 = any(&v1064);
													if v1065 {
														(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v632)[last(&v1064)] as u32));
														(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v633)[last(&v1064)] as i32));
														(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v1064)] as u32));
														break 'b103;
													} else {
														break 'b103;
													}
												}
												v1076 = v119.wrapping_add(408u64);
												v1078 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v1076 as u64)) as *mut u32).write_unaligned(v1078.wrapping_sub(320u32));
												v1082 = cne_r(v629, splat(0u32 as u32));
												v1083 = and_r(v157, v1082);
												v1084 = any(&v1083);
												if v1084 {
													v1086 = v119.wrapping_add(360u64);
													(((v1086 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v632))[last(&v1083)] as u32));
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
	}
}

/// `k0_pass_keep`'s chunk of every lane.
pub(super) unsafe fn i382ed6573aae1ef9(cx: Cx) {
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
	i02a3e3f920f684f5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_size`, called.
pub(super) unsafe fn i384e2ba0dc18659e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v9 = i330fe2aefa908178(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, splat(a3 as u32));
		v12 = ne64(and_r(v9, splat64(1u64 as u64)), splat64(0u64 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lo::<2, 4>(shr64(v9, (1u64 as u32) % 64));
			v19 = clt_r(v17, splat(1u32 as u32));
			v20 = bic_r(v13, v19);
			v22 = bsl_r(v13, bsl_r(v20, v17, splat(1u32 as u32)), splat(1u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(1u32 as u32);
			break 'b3;
		}
	}
	return v25;
}

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i3858689babcee529(cx: Cx) {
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
	i1efbbb57f8029680(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ungiven_one`, called.
pub(super) unsafe fn i387ae78148a85046(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u64, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: i32;
	let mut v17: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v29: u32;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v58: u64;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v93: R<2>;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v106: u32;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v113: R<4>;
	let mut v114: i32;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v123: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v17 = 0i64;
		v19 = ic8ec9a2537188642(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v29 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v27 < v29)) {
					v37 = v27;
					break 'b6;
				} else {
					v37 = v29;
					break 'b6;
				}
			}
			(v39, v40, v41, v42, v43) = (v23, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v22);
			'l7: loop {
				'b12: {
					v44 = any(&v39);
					if v44 {
						v52 = clt_r(v40, splat(v37 as u32));
						v53 = and_r(v39, v52);
						v54 = any(&v53);
						if v54 {
							'b17: {
								v58 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v59 = mul_r(splat(4u32 as u32), v40);
								v64 = ld_u32((0u64.wrapping_add((v58 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v53, v59), 1);
								v65 = bsl_r(v53, v64, v41);
								v66 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v67 = v66;
								v68 = and_r(v53, v67);
								v69 = any(&v68);
								if v69 {
									v72 = i7f5e908a1eb5b5ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v68, a0, a1, a2, a3, v40, a4);
									v73 = bsl_r(v68, v72, v66);
									v76 = v73;
									break 'b17;
								} else {
									v76 = v66;
									break 'b17;
								}
							}
							v77 = v76;
							v78 = and_r(v53, v77);
							v79 = bsl_r(v78, splat(0u32 as u32), v42);
							v80 = orr_r(v43, v78);
							v81 = bic_r(v53, v80);
							v82 = any(&v81);
							if v82 {
								v85 = bsl_r(v81, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v81, v85, v65, v79, v80);
								continue 'l7;
							} else {
								(v46, v47) = (v80, v79);
								break 'b12;
							}
						} else {
							(v46, v47) = (v43, v42);
							break 'b12;
						}
					} else {
						(v46, v47) = (v43, v42);
						break 'b12;
					}
				}
				v48 = bic_r(v23, v46);
				v49 = any(&v48);
				if v49 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v49 {
									if ((0u32 < a4)) {
										(v95, v96) = (0u32, splat64(v17 as u64));
										'l28: loop {
											v97 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, a0, a1, a2);
											v98 = fla((cx.fp as u64).wrapping_add(14592), 80);
											i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, a0, v97);
											v100 = fla((cx.fp as u64).wrapping_add(26624), 80);
											cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v48, 80);
											v102 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v48, v98, a2, splat(v95 as u32));
											v103 = bsl_w(v48, v102, v96);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v48, a5, a6, v95, v103);
											if v49 {
												v123 = v95.wrapping_add(1u32);
												if v49 {
													if ((v123 < a4)) {
														(v95, v96) = (v123, v103);
														continue 'l28;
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
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v106 = ((-1i64 as i32) as u32);
							v108 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v109 = mul_r(splat(4u32 as u32), a6);
							v113 = add64(splat64(a5 as u64), add64(splat64(v108 as u64), cat_w(v109, R([vdupq_n_u32(0); 2]))));
							v114 = (v106 as i32);
							{ let i = words2(v109); stj_u32(v48, splat(v114 as u32), |j| ((0u64.wrapping_add((v108 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v48, a5, a6, v114);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v93 = bsl_r(v48, splat(1u32 as u32), v47);
					v33 = v93;
					break 'b5;
				} else {
					v33 = v47;
					break 'b5;
				}
			}
		} else {
			v33 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v33;
}

/// `work_of`, called.
pub(super) unsafe fn i3891942290728e77(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	v1 = k;
	v8 = fla((cx.fp as u64).wrapping_add(512), 64);
	v9 = (!63u32);
	{ let i = words2(iota(0)); stj_u64(v1, add64(a0, splat64(((((623u32 & v9)) as u64)) as u64)), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(520), 64);
	{ let i = words2(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v16 = fla((cx.fp as u64).wrapping_add(524), 64);
	{ let i = words2(iota(0)); stj_u32(v1, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(528), 64);
	{ let i = words2(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v23 = mul_r(splat(4u32 as u32), a1);
	v26 = and_r(add_r(add_r(splat(64u32 as u32), v23), splat(63u32 as u32)), splat(v9 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(532), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64).wrapping_add(532)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v31 = and_r(add_r(add_r(v26, v23), splat(63u32 as u32)), splat(v9 as u32));
	v32 = fla((cx.fp as u64).wrapping_add(536), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(536)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v36 = and_r(add_r(add_r(v31, v23), splat(63u32 as u32)), splat(v9 as u32));
	v37 = fla((cx.fp as u64).wrapping_add(540), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(540)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v39 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v44 = and_r(add_r(add_r(v36, mul_r(splat(4u32 as u32), add_r(v39, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v45 = fla((cx.fp as u64).wrapping_add(544), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(544)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v47 = ld_u32(((cx.fp as u64).wrapping_add(524)) as *const u8, iota(0), 64);
	v52 = and_r(add_r(add_r(v44, mul_r(splat(4u32 as u32), add_r(v47, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v9 as u32));
	v53 = fla((cx.fp as u64).wrapping_add(548), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v52, |j| (((cx.fp as u64).wrapping_add(548)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v57 = and_r(add_r(add_r(v52, v23), splat(63u32 as u32)), splat(v9 as u32));
	v58 = fla((cx.fp as u64).wrapping_add(552), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v57, |j| (((cx.fp as u64).wrapping_add(552)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v62 = and_r(add_r(add_r(v57, v23), splat(63u32 as u32)), splat(v9 as u32));
	v63 = fla((cx.fp as u64).wrapping_add(556), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v62, |j| (((cx.fp as u64).wrapping_add(556)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v67 = and_r(add_r(add_r(v62, v23), splat(63u32 as u32)), splat(v9 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(560), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(560)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v71 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v74 = and_r(add_r(add_r(v67, v71), splat(63u32 as u32)), splat(v9 as u32));
	v75 = fla((cx.fp as u64).wrapping_add(564), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v74, |j| (((cx.fp as u64).wrapping_add(564)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v79 = and_r(add_r(add_r(v74, v23), splat(63u32 as u32)), splat(v9 as u32));
	v80 = fla((cx.fp as u64).wrapping_add(568), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v79, |j| (((cx.fp as u64).wrapping_add(568)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v84 = and_r(add_r(add_r(v79, v71), splat(63u32 as u32)), splat(v9 as u32));
	v85 = fla((cx.fp as u64).wrapping_add(572), 64);
	{ let i = words2(iota(0)); stj_u32(v1, v84, |j| (((cx.fp as u64).wrapping_add(572)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	v87 = fla((cx.fp as u64).wrapping_add(3072), 64);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(512), &v1, 64);
	return ;
}

/// `runs_set`, called.
pub(super) unsafe fn i38ac87805eb4f2d8(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<2>;
	let mut v29: R<2>;
	let mut v33: R<4>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		{ let i = words2(v22); stj_u64(v0, a3, |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 2]))));
		{ let i = words2(v29); stj_u32(v0, (lo::<2, 4>(a3)), |j| ((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	}
}

/// `phase_gone`, called.
pub(super) unsafe fn i38d4e0bbb07c2dd7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v91: R<2>;
	'b3: {
		v2 = k;
		v15 = lda_u64(a1, v2);
		v16 = lda_u64(a1, v2);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v2, v24);
		v26 = bsl_r(v25, v18, v20);
		v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
		v32 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v31);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10240), 24);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			ia06bf9be81d9b53b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		} else {
			i495df60100717442(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v2, 24);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
	v58 = sub_r(a3, v57);
	v59 = fla((cx.fp as u64).wrapping_add(9488), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
	v62 = cge_r(v58, v60);
	v63 = and_r(v2, v62);
	v64 = bic_r(v2, v63);
	v65 = any(&v64);
	if v65 {
		v67 = a2.wrapping_add(352u64);
		v68 = (((v67 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = fla((cx.fp as u64).wrapping_add(9492), 24);
		v71 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v72 = add_r(v71, v58);
		v73 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
		v74 = i72269bf54f7390b7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v73);
		v75 = v69.wrapping_add(40u32);
		v77 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v75, v72, 0u32, v74);
		v78 = (((v67 as u64)) as *const u64).read_unaligned();
		v79 = (v78 as u32);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v81 = add_r(v80, v58);
		v82 = lda_u64(a1, v64);
		v84 = lda_u32(add64(a1, splat64(44u64 as u64)), v64);
		v88 = lda_u32(add64(v82, cat_w(add_r(v84, v36), R([vdupq_n_u32(0); 2]))), v64);
		v89 = v79.wrapping_add(40u32);
		v91 = i0470c2290403bc50(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v89, v81, 1u32, cat_w(v88, R([vdupq_n_u32(0); 2])));
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_count_inner`, called.
pub(super) unsafe fn i38e9cf01e1edb750(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v40: u32;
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
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v162: R<4>;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: u32;
	let mut v186: u32;
	let mut v190: R<2>;
	v10 = k;
	v40 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla((cx.fp as u64).wrapping_add(26624), 4);
				{ let i = words2(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla((cx.fp as u64).wrapping_add(19968), 200);
				v118 = fla((cx.fp as u64).wrapping_add(26368), 4);
				v119 = i67e38734376a172c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v70, v73, v84, v117, v118);
				v120 = fla((cx.fp as u64).wrapping_add(27136), 136);
				zrob((cx.fp as u64).wrapping_add(27136), &v103, 136);
				zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v124 = fla((cx.fp as u64).wrapping_add(27168), 136);
				zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v103, 32);
				{ let i = words2(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v127 = fla((cx.fp as u64).wrapping_add(27200), 136);
				zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v103, 64);
				{ let i = words2(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v130 = fla((cx.fp as u64).wrapping_add(27264), 136);
				{ let i = words2(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v132 = fla((cx.fp as u64).wrapping_add(27268), 136);
				{ let i = words2(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
				v134 = i81a59728370512cc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v136);
				v138 = (cx.fp as u64).wrapping_add(33792);
				core::ptr::copy((v56 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v103, v138, ((v140 as u32)));
				v144 = (((v70.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v103, v56, v144);
				v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v148 = (v147 as u32);
				if v104 {
					(v151, v152) = (splat(v40 as u32), 0u32);
					'l13: loop {
						v156 = bsl_r(v103, splat(400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32))) as u32), v151);
						v160 = add_r(v156, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(v152 as u32))));
						v162 = add64(splat64(v137 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
						v164 = ((v152 as u64)).wrapping_mul(4u64);
						v166 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v164 as u64))) as *const u8, iota(0), 136);
						{ let i = words2(v160); stj_u32(v103, v166, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v176 = v152.wrapping_add(1u32);
							if v104 {
								if ((v176 < 8u32)) {
									(v151, v152) = (v156, v176);
									continue 'l13;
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
			}
			v170 = cne_r(v134, splat(4294967295u32 as u32));
			v171 = and_r(v103, v170);
			v172 = any(&v171);
			if v172 {
				v186 = 400u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
				v190 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words2(v190); stj_u32(v171, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_clear_items_n`, called.
pub(super) unsafe fn i38ea60f592ff8f1c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

