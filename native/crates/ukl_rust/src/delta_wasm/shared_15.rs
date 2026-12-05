//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `cache_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2a9d3e5bddec47bb(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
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
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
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
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = iff17553a6dcc2a7f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `wv_level`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ae1b2f60c2a28e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<4>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v312: u32;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v242: R<4>;
	let mut v244: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v250: R<4>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v260: R<4>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v280: bool;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v18 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = fla((cx.fp as u64).wrapping_add(8960), 288);
	v55 = fla((cx.fp as u64).wrapping_add(38656), 288);
	ifa7c731a43dc70a0(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v5, a0, a1, a2, a4, a5, a3, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
	v57 = fla((cx.fp as u64).wrapping_add(76800), 288);
	cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(76800), &v5, 288);
	v59 = fla((cx.fp as u64).wrapping_add(48128), 288);
	cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(38656), &v5, 288);
	v61 = fla((cx.fp as u64).wrapping_add(18176), 288);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
	cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
	(v65, v66, v67, v68, v69) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v70 = any(&v65);
			if v70 {
				v76 = clt_r(splat(v66 as u32), v53);
				v77 = and_r(v65, v76);
				v78 = any(&v77);
				if v78 {
					'b11: {
						v81 = if22de45d850b7652(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v77, a1, v42, v66);
						v83 = add64(splat64(a1 as u64), cat_w(v81, R([vdupq_n_u32(0); 2])));
						v84 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v77, v81), 1);
						v85 = ceq_r(v84, splat(6u32 as u32));
						v88 = orr_r(v85, ceq_r(v84, splat(8u32 as u32)));
						v89 = and_r(v77, v88);
						v90 = orr_r(v67, v89);
						v91 = bic_r(v77, v90);
						v92 = any(&v91);
						if v92 {
							'b12: {
								v95 = add_r(v81, splat(24u32 as u32));
								v97 = add64(splat64(a1 as u64), cat_w(v95, R([vdupq_n_u32(0); 2])));
								v98 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v91, v95), 1);
								v99 = ceq_r(v98, splat(4294967295u32 as u32));
								v100 = v99;
								v101 = bic_r(v91, v100);
								v102 = any(&v101);
								if v102 {
									v108 = add_r(v81, splat(12u32 as u32));
									v111 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v101, v108), 1);
									v114 = bsl_r(v101, cne_r(and_r(v111, splat(255u32 as u32)), splat(255u32 as u32)), v99);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v99;
									break 'b12;
								}
							}
							'b17: {
								v118 = v117;
								v119 = bic_r(v91, v118);
								v120 = any(&v119);
								if v120 {
									v122 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v81), 1);
									v124 = bsl_r(v119, ceq_r(v122, splat(7u32 as u32)), v117);
									v127 = v124;
									break 'b17;
								} else {
									v127 = v117;
									break 'b17;
								}
							}
							v128 = v127;
							v129 = and_r(v91, v128);
							v130 = bic_r(v91, v129);
							v131 = any(&v130);
							if v131 {
								'b22: {
									v133 = add_r(v81, splat(4u32 as u32));
									v136 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v133), 1);
									v137 = ia3a41aa1ee65f989(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v130, a2, v136);
									v138 = ceq_r(v137, splat(4294967295u32 as u32));
									v139 = v138;
									v140 = bic_r(v130, v139);
									v141 = any(&v140);
									if v141 {
										v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v150 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v140, v147), 1);
										v152 = bsl_r(v140, ceq_r(v150, splat(4294967295u32 as u32)), v138);
										v155 = v152;
										break 'b22;
									} else {
										v155 = v138;
										break 'b22;
									}
								}
								'b25: {
									v156 = v155;
									v157 = bic_r(v130, v156);
									v158 = any(&v157);
									if v158 {
										v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(4u32 as u32))));
										v166 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v163), 1);
										v168 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v171 = add_r(add_r(splat(v168 as u32), mul_r(splat(128u32 as u32), v166)), splat(8u32 as u32));
										v174 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v157, v171), 1);
										v177 = bsl_r(v157, ceq_r(cne_r(v174, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v155);
										v180 = v177;
										break 'b25;
									} else {
										v180 = v155;
										break 'b25;
									}
								}
								v181 = v180;
								v182 = and_r(v130, v181);
								v183 = orr_r(v129, v182);
								v184 = bic_r(v130, v90);
								v185 = bic_r(v184, v183);
								v186 = any(&v185);
								if v186 {
									'b30: {
										v188 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v95), 1);
										v189 = add_r(splat(4u32 as u32), v188);
										v190 = (((v34 as u64)) as *const u32).read_unaligned();
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v190 as u32), a5), v189)));
										v197 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v185, v194), 1);
										v198 = add_r(v81, splat(12u32 as u32));
										v200 = add64(splat64(a1 as u64), cat_w(v198, R([vdupq_n_u32(0); 2])));
										v201 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v185, v198), 1);
										v205 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v201.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v206 = and_r(v185, v205);
										v207 = bic_r(v185, v205);
										v208 = any(&v206);
										if v208 {
											v211 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v206, a2, a3, v137);
											v214 = v211;
											break 'b30;
										} else {
											v214 = splat(v18 as u32);
											break 'b30;
										}
									}
									'b33: {
										v215 = bsl_r(v207, splat(4294967295u32 as u32), v214);
										v216 = ceq_r(v215, splat(4294967295u32 as u32));
										v219 = and_r(v216, cne_r(and_r(v197, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v220 = v219;
										v221 = and_r(v185, v220);
										v222 = any(&v221);
										if v222 {
											v224 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v221, a2, a3, v137);
											v226 = bsl_r(v221, cne_r(v224, splat(4294967295u32 as u32)), v219);
											v229 = v226;
											break 'b33;
										} else {
											v229 = v219;
											break 'b33;
										}
									}
									'b36: {
										v230 = v229;
										v231 = and_r(v185, v230);
										v232 = bic_r(v185, v230);
										v233 = any(&v231);
										if v233 {
											v235 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v231, a2, a3, v137);
											v236 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v231, a2, a3, v137);
											v237 = add_r(splat(v33 as u32), v236);
											v241 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v231, v237), 4);
											v242 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v231, a0, v241);
											v244 = lda_u32(add64(v242, splat64(344u64 as u64)), v231);
											v246 = if910b309a49c1694(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v231, splat64(a0 as u64), splat64(a3 as u64), v235, v197, sub_r(v244, splat(1u32 as u32)));
											v247 = bsl_w(v231, v246, v68);
											v250 = v247;
											break 'b36;
										} else {
											v250 = v68;
											break 'b36;
										}
									}
									'b41: {
										v251 = any(&v232);
										if v251 {
											'b42: {
												v254 = cne_r(v215, splat(4294967295u32 as u32));
												v255 = and_r(v232, v254);
												v256 = bic_r(v232, v254);
												v257 = any(&v255);
												if v257 {
													v266 = add_r(splat(v33 as u32), v215);
													v270 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v255, v266), 4);
													v271 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v255, a0, v270);
													v273 = lda_u32(add64(v271, splat64(344u64 as u64)), v255);
													v275 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v255, v271, v197, sub_r(v273, splat(1u32 as u32)));
													v276 = bsl_w(v255, v275, v250);
													v279 = v276;
													break 'b42;
												} else {
													v279 = v250;
													break 'b42;
												}
											}
											v280 = any(&v256);
											if v280 {
												v282 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v256, v198), 1);
												v284 = and_r(R(core::array::from_fn(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v285 = (((v34 as u64)) as *const u32).read_unaligned();
												v289 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v285 as u32), a5), splat(2u32 as u32))));
												v292 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v256, v289), 1);
												v294 = iacc8e3bae7e2e971(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v256, v54, v137, v284, v292);
												v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v137), splat(1u32 as u32))));
												v301 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v256, v298), 1);
												v302 = sub_r(v301, splat(1u32 as u32));
												v303 = i43e89cb472cf4ee5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v256, a0, v294, v197);
												v304 = fla((cx.fp as u64).wrapping_add(36608), 80);
												i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v256, a0, v303);
												v306 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v256, 80);
												v308 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v256, v304, v197, v302);
												v309 = bsl_w(v256, v308, v279);
												v260 = v309;
												break 'b41;
											} else {
												v260 = v279;
												break 'b41;
											}
										} else {
											v260 = v250;
											break 'b41;
										}
									}
									v262 = lt64s(v69, v260);
									v263 = and_r(v185, v262);
									v264 = bsl_w(v263, v260, v69);
									(v105, v106) = (v260, v264);
									break 'b11;
								} else {
									(v105, v106) = (v68, v69);
									break 'b11;
								}
							} else {
								(v105, v106) = (v68, v69);
								break 'b11;
							}
						} else {
							(v105, v106) = (v68, v69);
							break 'b11;
						}
					}
					if v92 {
						v312 = v66.wrapping_add(1u32);
						(v65, v66, v67, v68, v69) = (v91, v312, v90, v105, v106);
						continue 'l1;
					} else {
						v72 = v106;
						break 'b6;
					}
				} else {
					v72 = v69;
					break 'b6;
				}
			} else {
				v72 = v69;
				break 'b6;
			}
		}
		return add64(v72, splat64((1i64 as i64) as u64));
	}
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2aed593c571aae8e(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v30 = a2;
			break 'b3;
		} else {
			v22 = ceq_r(a2, splat(0u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = ceq_r(a2, splat(1u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = bsl_r(v23, bsl_r(v26, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b11162b33ac0135(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b13b2cc92fbb7a6(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b216ffa2b1006a2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = i5161d02507036394(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<2, 4>(v16);
		v22 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v24 = clt_r(v17, v22);
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i494668c632a546e8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<2, 4>(v29);
			v31 = sub_r(v17, v22);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v26);
			v40 = bsl_r(v26, add_r(add_r(v22, mul_r(v31, v36)), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b4a80d1f5386941(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	if8bbf44c7b413be9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b4ab8e5cbd20486(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i46598fae14a2de76(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b5bf4f29de8400a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 436u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `po_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2b7bb976d34707a9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: bool;
	let mut v20: u32;
	let mut v22: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v29: i64;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v42: bool;
	let mut v36: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v88: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v46: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v94: u64;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v83: u32;
	let mut v114: R<2>;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v153: u32;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v20 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v24 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v26 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v29 = ((-1i64 as i32) as i64);
			v30 = i5685df0d8238c497(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v4, a0, splat64(v22 as u64), splat64(v24 as u64), v29, v29);
			(v38, v39, v40, v41) = (v4, 0u32, splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v42 = any(&v38);
					if v42 {
						v49 = clt_r(splat(v39 as u32), v30);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							'b20: {
								v55 = i614de8e77ee93ccc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v50, a0, splat64(v22 as u64), splat64(v24 as u64), v29, v29, ((v39 as i64)));
								v56 = cne_r(v55, splat(4294967295u32 as u32));
								v57 = v56;
								v58 = and_r(v50, v57);
								v59 = any(&v58);
								if v59 {
									v62 = cat_w(v55, R([vdupq_n_u32(0); 2]));
									v63 = fla((cx.fp as u64).wrapping_add(10240), 8);
									v64 = i55a1ca17e7b5732e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v58, splat64(a0 as u64), splat64(v22 as u64), v62, v63);
									v66 = bsl_r(v58, ceq_r(v64, splat(1u32 as u32)), v56);
									v69 = v66;
									break 'b20;
								} else {
									v69 = v56;
									break 'b20;
								}
							}
							v70 = v69;
							v71 = and_r(v50, v70);
							v72 = fla((cx.fp as u64).wrapping_add(10240), 8);
							v73 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
							v76 = and_r(v69, eq64(v73, a2));
							v77 = and_r(v50, v76);
							v78 = bsl_r(v77, splat(if true { u32::MAX } else { 0 }), v40);
							v79 = orr_r(v41, v77);
							v80 = bic_r(v50, v79);
							v81 = any(&v80);
							if v81 {
								v83 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v80, v83, v78, v79);
								continue 'l3;
							} else {
								(v44, v45) = (v79, v78);
								break 'b11;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b11;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b11;
					}
				}
				v46 = bic_r(v4, v44);
				(v33, v34, v35) = (v46, v44, v45);
				break 'b4;
			}
		} else {
			(v33, v34, v35) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b14: {
		v36 = any(&v33);
		if v36 {
			'b19: {
				if v36 {
					if ((0u32 < v26)) {
						(v90, v91, v92, v93) = (v33, 0u32, v34, v35);
						'l21: loop {
							'b27: {
								v94 = (v91 as u64);
								v98 = eq64(and_r(shr64(a3, (v94 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v99 = and_r(v90, v98);
								v100 = bic_r(v90, v99);
								v101 = bic_r(v100, v92);
								v102 = any(&v101);
								if v102 {
									v114 = i5b51bf976b6182f7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v101, a0, a1, v91);
									(v122, v123, v124, v125) = (v101, 0u32, v93, v92);
									'l26: loop {
										v126 = any(&v122);
										if v126 {
											v129 = clt_r(splat(v123 as u32), v114);
											v130 = and_r(v122, v129);
											v131 = any(&v130);
											if v131 {
												v134 = fla((cx.fp as u64).wrapping_add(10240), 8);
												v135 = icdba88067ba9c8ac(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v130, splat64(a0 as u64), splat64(a1 as u64), splat(v91 as u32), v123, v134);
												v136 = ceq_r(v135, splat(1u32 as u32));
												v137 = v136;
												v138 = and_r(v130, v137);
												v139 = ld64n((cx.fp as u64).wrapping_add(10240) as u64);
												v142 = and_r(v136, eq64(v139, a2));
												v143 = and_r(v130, v142);
												v144 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), v124);
												v145 = orr_r(v125, v143);
												v146 = bic_r(v130, v145);
												v147 = any(&v146);
												if v147 {
													v150 = v123.wrapping_add(1u32);
													(v122, v123, v124, v125) = (v146, v150, v144, v145);
													continue 'l26;
												} else {
													(v117, v118) = (v145, v144);
													break 'b27;
												}
											} else {
												(v117, v118) = (v125, v124);
												break 'b27;
											}
										} else {
											(v117, v118) = (v125, v124);
											break 'b27;
										}
									}
								} else {
									(v117, v118) = (v92, v93);
									break 'b27;
								}
							}
							v119 = bic_r(v90, v117);
							v120 = any(&v119);
							if v120 {
								v153 = v91.wrapping_add(1u32);
								if v120 {
									if ((v153 < v26)) {
										(v90, v91, v92, v93) = (v119, v153, v117, v118);
										continue 'l21;
									} else {
										(v104, v105) = (v117, v118);
										break 'b19;
									}
								} else {
									(v104, v105) = (v117, v118);
									break 'b19;
								}
							} else {
								(v104, v105) = (v117, v118);
								break 'b19;
							}
						}
					} else {
						(v104, v105) = (v34, v35);
						break 'b19;
					}
				} else {
					(v104, v105) = (v34, v35);
					break 'b19;
				}
			}
			v106 = bic_r(v33, v104);
			v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v105);
			v88 = v107;
			break 'b14;
		} else {
			v88 = v35;
			break 'b14;
		}
	}
	return v88;
}

/// `rr_string`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2bacd24b4b731e73(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<4>;
	let mut v86: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	'b3: {
		v2 = k;
		v18 = fla((cx.fp as u64).wrapping_add(4096), 24);
		zrob((cx.fp as u64).wrapping_add(4096), &v2, 24);
		v20 = lda_u64(a0, v2);
		{ let i = words2(iota(0)); stj_u64(v2, v20, |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v22 = fla((cx.fp as u64).wrapping_add(4104), 24);
		v23 = add64(a0, splat64(8u64 as u64));
		v24 = lda_u64(v23, v2);
		v25 = add64(a0, splat64(40u64 as u64));
		v26 = lda_u64(v23, v2);
		v27 = id28831fd08c0a0dc(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v2, v24, v25, v26, a1);
		{ let i = words2(iota(0)); stj_u32(v2, v27, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v29 = fla((cx.fp as u64).wrapping_add(4108), 24);
		v30 = lda_u64(v23, v2);
		v31 = lda_u64(v23, v2);
		v32 = i783c9e6182a2a272(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v2, v30, v25, v31, a1);
		{ let i = words2(iota(0)); stj_u32(v2, v32, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(4112), 24);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(5120), 24);
		cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 24);
		v38 = fla((cx.fp as u64).wrapping_add(1536), 24);
		cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5120), &v2, 24);
		v41 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
		v43 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
		v45 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
		v47 = lda_u64(add64(a0, splat64(24u64 as u64)), v2);
		v48 = lda_u64(v23, v2);
		v49 = lda_u64(v23, v2);
		v50 = i35442d3e9788e8d6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, v48, v25, v49, a1);
		v55 = lda_u32(add64(v47, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v50)), R([vdupq_n_u32(0); 2]))), v2);
		v57 = cne_r(and_r(v55, splat(65535u32 as u32)), splat(46u32 as u32));
		v60 = orr_r(v57, clt_r(sub_r(v45, v43), splat(2u32 as u32)));
		v61 = v60;
		v62 = bic_r(v2, v61);
		v65 = lda_u8(add64(v41, cat_w(v43, R([vdupq_n_u32(0); 2]))), v62);
		v68 = orr_r(v60, cne_r(v65, splat((34i64 as i32) as u32)));
		v69 = v68;
		v70 = bic_r(v2, v69);
		v71 = sub_r(v45, splat(1u32 as u32));
		v74 = lda_u8(add64(v41, cat_w(v71, R([vdupq_n_u32(0); 2]))), v70);
		v78 = orr_r(v68, cne_r(v74, splat((34i64 as i32) as u32)));
		v79 = and_r(v2, v78);
		v80 = bic_r(v2, v79);
		v81 = any(&v80);
		if v81 {
			v83 = fla((cx.fp as u64).wrapping_add(2304), 24);
			zrob((cx.fp as u64).wrapping_add(2304), &v80, 24);
			{ let i = words2(iota(0)); stj_u64(v80, v41, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(2312), 24);
			{ let i = words2(iota(0)); stj_u32(v80, add_r(v43, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v89 = fla((cx.fp as u64).wrapping_add(2316), 24);
			{ let i = words2(iota(0)); stj_u32(v80, v71, |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v91 = fla((cx.fp as u64).wrapping_add(2320), 24);
			{ let i = words2(iota(0)); stj_u8(v80, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			cpy(l64(a2), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v80, 24);
			v94 = i3a19e397a5cfcdb2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v80, v83);
			v95 = bsl_r(v80, v94, splat(if false { u32::MAX } else { 0 }));
			v98 = v95;
			break 'b3;
		} else {
			v98 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v98;
}

/// `kept_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2bb8733da26237c8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v49: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v68: R<2>;
	let mut v123: R<2>;
	let mut v74: u32;
	let mut v84: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v114: R<2>;
	let mut v121: R<2>;
	let mut v100: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v24 = fla((cx.fp as u64).wrapping_add(39680), 368);
	v25 = fla((cx.fp as u64).wrapping_add(51456), 368);
	i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v2, a0, splat(v22 as u32));
	v27 = fla((cx.fp as u64).wrapping_add(93184), 368);
	cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v2, 368);
	v30 = fla((cx.fp as u64).wrapping_add(39984), 368);
	{ let i = words2(iota(0)); stj_u32(v2, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(39960), 368);
	{ let i = words2(iota(0)); stj_u64(v2, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(39944), 368);
	{ let i = words2(iota(0)); stj_u64(v2, a4, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v2, 368);
	v39 = fla((cx.fp as u64).wrapping_add(19968), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v42 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v23);
	(v44, v45, v46) = (v2, v42, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v44);
			if v47 {
				v52 = cne_r(v45, splat(4294967295u32 as u32));
				v53 = and_r(v44, v52);
				v54 = any(&v53);
				if v54 {
					'b11: {
						v57 = i672666225ecadebd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, a0, a1, v45);
						v59 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
						v60 = and_r(v53, v59);
						v61 = bic_r(v53, v60);
						v62 = any(&v61);
						if v62 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v62 {
											if ((0u32 < a3)) {
												v74 = 0u32;
												'l22: loop {
													v75 = add_r(splat(a7 as u32), v46);
													v76 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, a0, v22, v45);
													v77 = fla((cx.fp as u64).wrapping_add(39680), 80);
													i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, a0, v76);
													v79 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v61, 80);
													v81 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v61, v77, v45, splat(v74 as u32));
													id4a042f6e1d1be64(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v61, a6, v75, v74, v81);
													if v62 {
														v100 = v74.wrapping_add(1u32);
														if v62 {
															if ((v100 < a3)) {
																v74 = v100;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v84 = add_r(splat(a7 as u32), v46);
									v86 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v87 = mul_r(splat(4u32 as u32), v84);
									{ let i = words2(v87); stj_u32(v61, splat(a5 as u32), |j| ((0u64.wrapping_add((v86 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i1bb49b315a390193(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v61, a6, v84, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v46)));
										{ let i = words2(v114); stj_u64(v61, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v121 = bsl_r(v61, add_r(v46, splat(1u32 as u32)), v46);
							v68 = v121;
							break 'b11;
						} else {
							v68 = v46;
							break 'b11;
						}
					}
					if v54 {
						v123 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v53, v23);
						(v44, v45, v46) = (v53, v123, v68);
						continue 'l1;
					} else {
						v49 = v68;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		return v49;
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c04efaa71897ee7(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
				v35 = (cx.fp as u64).wrapping_add(10792);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (cx.fp as u64).wrapping_add(10796);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = i0c7ecd8476d1d252(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c8d5c06ee50d776(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v27: R<2>;
	let mut v58: R<2>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v144: R<2>;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: u64;
	let mut v157: u64;
	let mut v160: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v168: u32;
	let mut v171: R<2>;
	let mut v172: u32;
	let mut v173: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v189: u32;
	let mut v193: u32;
	let mut v194: bool;
	let mut v245: bool;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v295: R<2>;
	let mut v296: u32;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v254: u32;
	let mut v257: u64;
	let mut v258: u32;
	let mut v260: bool;
	let mut v297: bool;
	let mut v210: u32;
	let mut v214: u32;
	let mut v215: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	let mut v265: u32;
	let mut v270: u32;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v345: R<2>;
	let mut v346: u32;
	let mut v233: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v224: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v306: u32;
	let mut v310: u32;
	let mut v311: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v317: u32;
	let mut v319: bool;
	let mut v347: bool;
	let mut v238: R<2>;
	let mut v240: u32;
	let mut v284: u32;
	let mut v322: bool;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v380: R<2>;
	let mut v381: u32;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v356: u32;
	let mut v360: u32;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v387: bool;
	let mut v292: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v402: u32;
	let mut v405: u32;
	let mut v409: u32;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v342: u32;
	let mut v377: u32;
	let mut v422: bool;
	let mut v433: R<2>;
	let mut v434: u32;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v554: R<2>;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v562: u32;
	let mut v563: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v440: bool;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v575: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v550: u32;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v453: u32;
	let mut v457: u32;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v471: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v477: u32;
	let mut v592: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v603: u32;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: bool;
	let mut v611: R<2>;
	let mut v612: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v617: u64;
	let mut v619: i64;
	let mut v620: i32;
	let mut v622: u32;
	let mut v625: i64;
	let mut v626: u32;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v931: u64;
	let mut v932: u32;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v962: bool;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: bool;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v650: bool;
	let mut v664: R<2>;
	let mut v665: u32;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v973: u64;
	let mut v975: u32;
	let mut v979: R<2>;
	let mut v980: R<2>;
	let mut v981: bool;
	let mut v547: u32;
	let mut v498: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v674: bool;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v983: u64;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: bool;
	let mut v928: u32;
	let mut v523: u32;
	let mut v527: u32;
	let mut v528: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v682: u32;
	let mut v687: u32;
	let mut v691: u32;
	let mut v692: u32;
	let mut v696: u32;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v710: u32;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v716: u32;
	let mut v540: bool;
	let mut v541: R<2>;
	let mut v544: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v545: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v738: u64;
	let mut v739: u32;
	let mut v742: R<2>;
	let mut v743: u32;
	let mut v744: R<2>;
	let mut v925: u32;
	let mut v745: bool;
	let mut v773: bool;
	let mut v747: R<2>;
	let mut v777: R<2>;
	let mut v780: R<2>;
	let mut v748: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v762: u64;
	let mut v763: u32;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: u32;
	let mut v768: R<2>;
	let mut v769: u32;
	let mut v771: R<2>;
	let mut v781: R<2>;
	let mut v782: R<2>;
	let mut v783: bool;
	let mut v809: R<2>;
	let mut v811: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v785: bool;
	let mut v888: R<2>;
	let mut v889: u32;
	let mut v890: R<2>;
	let mut v825: R<2>;
	let mut v827: R<2>;
	let mut v832: bool;
	let mut v793: u32;
	let mut v795: R<2>;
	let mut v798: R<2>;
	let mut v891: bool;
	let mut v837: u32;
	let mut v838: u32;
	let mut v839: bool;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v845: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v802: R<2>;
	let mut v803: bool;
	let mut v896: R<2>;
	let mut v897: R<2>;
	let mut v898: bool;
	let mut v893: R<2>;
	let mut v851: bool;
	let mut v852: R<2>;
	let mut v855: R<2>;
	let mut v846: R<2>;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: bool;
	let mut v805: u32;
	let mut v901: R<2>;
	let mut v904: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v911: bool;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v867: R<2>;
	let mut v914: u32;
	let mut v917: R<2>;
	let mut v919: R<4>;
	let mut v920: R<2>;
	let mut v868: bool;
	let mut v873: R<2>;
	let mut v875: R<2>;
	let mut v881: R<2>;
	let mut v883: R<2>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 2]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (cx.fp as u64).wrapping_add(7936);
	v89 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v91 = (cx.fp as u64).wrapping_add(61440);
	core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 176);
	core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v94 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v27, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v86) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(8u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v27, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v27, v133);
		v135 = bic_r(v27, v134);
		v136 = any(&v135);
		if v136 {
			v148 = cne_r(v116, splat(0u32 as u32));
			v149 = and_r(v135, v148);
			v150 = orr_r(v134, v149);
			v151 = bic_r(v135, v150);
			v152 = any(&v151);
			if v152 {
				v155 = (cx.fp as u64).wrapping_add(26880);
				idca692cf6ee881ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v157 = (cx.fp as u64).wrapping_add(59392);
				core::ptr::copy((v157 as u64) as *const u8, (v155 as u64) as *mut u8, 216);
				v160 = (((v155.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
				v162 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v163 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v162);
				v164 = id6ef84928ce932ee(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v88, v105);
				v166 = (((v163.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v167 = v163.wrapping_add(504u64);
				v168 = (((v167 as u64)) as *const u32).read_unaligned();
				(v171, v172) = (v151, 0u32);
				'l13: loop {
					'b18: {
						v173 = any(&v171);
						if v173 {
							v176 = splat(if ((v172 < v164)) { u32::MAX } else { 0 });
							v177 = and_r(v171, v176);
							v178 = any(&v177);
							if v178 {
								'b23: {
									v182 = 2656u32.wrapping_add(16u32.wrapping_mul(v172));
									v185 = (((v163.wrapping_add(((v182 as u64))) as u64)) as *const u32).read_unaligned();
									v189 = (((v163.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v193 = (((v163.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v194 = (v193 == 0u32);
									if v194 {
										v198 = bsl_r(v177, splat(if ((v189 > 0u32)) { u32::MAX } else { 0 }), splat(if v194 { u32::MAX } else { 0 }));
										v201 = v198;
										break 'b23;
									} else {
										v201 = splat(if v194 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								'b35: {
									v202 = v201;
									v203 = and_r(v177, v202);
									v204 = any(&v203);
									if v204 {
										'b40: {
											v210 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
											v214 = (((v163.wrapping_add(((v210.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (v214 != 0u32);
											v216 = splat(if v215 { u32::MAX } else { 0 });
											v217 = and_r(v203, v216);
											v218 = any(&v217);
											if v218 {
												v233 = i82956a2cc830246d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v217, v163, v210);
												v234 = bsl_r(v217, splat(if v233 { u32::MAX } else { 0 }), splat(if v215 { u32::MAX } else { 0 }));
												v237 = v234;
												break 'b40;
											} else {
												v237 = splat(if v215 { u32::MAX } else { 0 });
												break 'b40;
											}
										}
										v238 = bsl_r(v203, v237, splat(if false { u32::MAX } else { 0 }));
										v221 = v238;
										break 'b35;
									} else {
										v221 = splat(if false { u32::MAX } else { 0 });
										break 'b35;
									}
								}
								v224 = v163.wrapping_add(((v182.wrapping_add(8u32) as u64)));
								v225 = v221;
								v226 = bic_r(v177, v225);
								v228 = (words2(bsl_r(v226, splat(0u32 as u32), splat(1u32 as u32)))[first(&v177) & 7] as u32);
								(((v224 as u64)) as *mut u32).write_unaligned(v228);
								v230 = bic_r(v177, v150);
								v231 = any(&v230);
								if v231 {
									v240 = v172.wrapping_add(1u32);
									(v171, v172) = (v230, v240);
									continue 'l13;
								} else {
									(v243, v244) = (v151, 0u32);
									break 'b18;
								}
							} else {
								(v243, v244) = (v151, 0u32);
								break 'b18;
							}
						} else {
							(v243, v244) = (v151, 0u32);
							break 'b18;
						}
					}
					'l18: loop {
						'b26: {
							v245 = any(&v243);
							if v245 {
								v248 = splat(if ((v244 < v164)) { u32::MAX } else { 0 });
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									'b36: {
										v254 = 2656u32.wrapping_add(16u32.wrapping_mul(v244));
										v257 = v163.wrapping_add(((v254.wrapping_add(8u32) as u64)));
										v258 = (((v257 as u64)) as *const u32).read_unaligned();
										v260 = (((v258 & 1u32)) != 0u32);
										if v260 {
											v265 = (((v163.wrapping_add(((v254 as u64))) as u64)) as *const u32).read_unaligned();
											v270 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v265)) as u64))) as u64)) as *const u32).read_unaligned();
											v274 = (((v163.wrapping_add(((v270.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v275 = idc5f4d97ebd31f06(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v249, v163, v164, v166, v274, v274);
											v276 = bsl_r(v249, splat(if v275 { u32::MAX } else { 0 }), splat(if v260 { u32::MAX } else { 0 }));
											v279 = v276;
											break 'b36;
										} else {
											v279 = splat(if v260 { u32::MAX } else { 0 });
											break 'b36;
										}
									}
									'b49: {
										v280 = v279;
										v281 = and_r(v249, v280);
										v282 = any(&v281);
										if v282 {
											v284 = (((v257 as u64)) as *const u32).read_unaligned();
											(((v257 as u64)) as *mut u32).write_unaligned(((v284 | 2u32)));
											break 'b49;
										} else {
											break 'b49;
										}
									}
									v289 = bic_r(v249, v150);
									v290 = any(&v289);
									if v290 {
										v292 = v244.wrapping_add(1u32);
										(v243, v244) = (v289, v292);
										continue 'l18;
									} else {
										(v295, v296) = (v151, 0u32);
										break 'b26;
									}
								} else {
									(v295, v296) = (v151, 0u32);
									break 'b26;
								}
							} else {
								(v295, v296) = (v151, 0u32);
								break 'b26;
							}
						}
						'l26: loop {
							'b39: {
								v297 = any(&v295);
								if v297 {
									v300 = splat(if ((v296 < v164)) { u32::MAX } else { 0 });
									v301 = and_r(v295, v300);
									v302 = any(&v301);
									if v302 {
										'b50: {
											v306 = 2656u32.wrapping_add(16u32.wrapping_mul(v296));
											v310 = (((v163.wrapping_add(((v306.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = (v310 == 0u32);
											v312 = splat(if v311 { u32::MAX } else { 0 });
											v313 = and_r(v301, v312);
											v317 = (((base_on(&v313, (v163.wrapping_add(((v306.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v319 = (v311 & ((v317 > 0u32)));
											if v319 {
												v322 = ida864d8332990bea(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v301, v163, v164, v166, v296);
												v323 = bsl_r(v301, splat(if v322 { u32::MAX } else { 0 }), splat(if v319 { u32::MAX } else { 0 }));
												v326 = v323;
												break 'b50;
											} else {
												v326 = splat(if v319 { u32::MAX } else { 0 });
												break 'b50;
											}
										}
										'b62: {
											v327 = v326;
											v328 = and_r(v301, v327);
											v329 = any(&v328);
											if v329 {
												v333 = v163.wrapping_add(((v306.wrapping_add(8u32) as u64)));
												v334 = (((v333 as u64)) as *const u32).read_unaligned();
												(((v333 as u64)) as *mut u32).write_unaligned(((v334 | 8u32)));
												break 'b62;
											} else {
												break 'b62;
											}
										}
										v339 = bic_r(v301, v150);
										v340 = any(&v339);
										if v340 {
											v342 = v296.wrapping_add(1u32);
											(v295, v296) = (v339, v342);
											continue 'l26;
										} else {
											(v345, v346) = (v151, 0u32);
											break 'b39;
										}
									} else {
										(v345, v346) = (v151, 0u32);
										break 'b39;
									}
								} else {
									(v345, v346) = (v151, 0u32);
									break 'b39;
								}
							}
							'l39: loop {
								'b53: {
									v347 = any(&v345);
									if v347 {
										v350 = splat(if ((v346 < v164)) { u32::MAX } else { 0 });
										v351 = and_r(v345, v350);
										v352 = any(&v351);
										if v352 {
											'b63: {
												v356 = 2656u32.wrapping_add(16u32.wrapping_mul(v346));
												v360 = (((v163.wrapping_add(((v356.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v363 = splat(if ((((v360 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
												v364 = and_r(v351, v363);
												v365 = any(&v364);
												if v365 {
													(((v163.wrapping_add(((v356.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
													break 'b63;
												} else {
													break 'b63;
												}
											}
											v374 = bic_r(v351, v150);
											v375 = any(&v374);
											if v375 {
												v377 = v346.wrapping_add(1u32);
												(v345, v346) = (v374, v377);
												continue 'l39;
											} else {
												(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b53;
											}
										} else {
											(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b53;
										}
									} else {
										(v380, v381, v382, v383, v384, v385, v386) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b53;
									}
								}
								'l53: loop {
									'b66: {
										v387 = any(&v380);
										if v387 {
											v396 = splat(if ((v381 < v164)) { u32::MAX } else { 0 });
											v397 = and_r(v380, v396);
											v398 = any(&v397);
											if v398 {
												'b76: {
													v402 = 2656u32.wrapping_add(16u32.wrapping_mul(v381));
													v405 = (((v163.wrapping_add(((v402 as u64))) as u64)) as *const u32).read_unaligned();
													v409 = (((v163.wrapping_add(((v402.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
													v413 = (((v163.wrapping_add(((v402.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
													v415 = splat(if ((v413 != 0u32)) { u32::MAX } else { 0 });
													v416 = and_r(v397, v415);
													v417 = bic_r(v397, v416);
													v418 = bic_r(v417, v150);
													v419 = any(&v418);
													if v419 {
														v422 = id967122a4d5c978b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v418, v163, v164, v166, v381);
														(v433, v434, v435, v436, v437, v438, v439) = (v418, 0u32, v382, v383, v384, v385, v386);
														'l75: loop {
															v440 = any(&v433);
															if v440 {
																v443 = splat(if ((v434 < v409)) { u32::MAX } else { 0 });
																v444 = and_r(v433, v443);
																v445 = any(&v444);
																if v445 {
																	'b101: {
																		'b97: {
																			v453 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v405.wrapping_add(v434))) as u64))) as u64)) as *const u32).read_unaligned();
																			v457 = (((v163.wrapping_add(((v453.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v459 = splat(if ((v457 == 0u32)) { u32::MAX } else { 0 });
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = splat(if ((v457 == 2u32)) { u32::MAX } else { 0 });
																			v464 = and_r(v461, v463);
																			v465 = bsl_r(v464, splat(3u32 as u32), splat(0u32 as u32));
																			v466 = orr_r(v460, v464);
																			v467 = bic_r(v461, v466);
																			v471 = (((base_on(&v467, (v163.wrapping_add(((v453.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			v473 = splat(if ((v471 == 4294967295u32)) { u32::MAX } else { 0 });
																			v474 = bic_r(v467, v473);
																			v477 = (words2(bsl_r(v467, bsl_r(v474, splat(2u32 as u32), splat(1u32 as u32)), v465))[first(&v444) & 7] as u32);
																			if v422 {
																				if ((v477 == 3u32)) {
																					(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																					break 'b101;
																				} else {
																					break 'b97;
																				}
																			} else {
																				break 'b97;
																			}
																		}
																		if v445 {
																			'b115: {
																				if ((v477 == 0u32)) {
																					v498 = bsl_r(v444, add_r(v435, splat(1u32 as u32)), v435);
																					(v502, v503, v504, v505) = (v498, v436, v437, v438);
																					break 'b115;
																				} else {
																					if ((v477 == 1u32)) {
																						v509 = bsl_r(v444, add_r(v436, splat(1u32 as u32)), v436);
																						(v502, v503, v504, v505) = (v435, v509, v437, v438);
																						break 'b115;
																					} else {
																						if ((v477 == 2u32)) {
																							v514 = bsl_r(v444, add_r(v437, splat(1u32 as u32)), v437);
																							(v502, v503, v504, v505) = (v435, v436, v514, v438);
																							break 'b115;
																						} else {
																							v517 = bsl_r(v444, add_r(v438, splat(1u32 as u32)), v438);
																							(v502, v503, v504, v505) = (v435, v436, v437, v517);
																							break 'b115;
																						}
																					}
																				}
																			}
																			'b130: {
																				v506 = (v477 == 2u32);
																				if v506 {
																					'b133: {
																						v523 = (((v163.wrapping_add(((v453.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v527 = (((v163.wrapping_add(((v453.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v528 = (v523 == v527);
																						v529 = splat(if v528 { u32::MAX } else { 0 });
																						v530 = bic_r(v444, v529);
																						v531 = any(&v530);
																						if v531 {
																							v540 = idc5f4d97ebd31f06(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v530, v163, v164, v166, v523, v527);
																							v541 = bsl_r(v530, splat(if v540 { u32::MAX } else { 0 }), splat(if v528 { u32::MAX } else { 0 }));
																							v544 = v541;
																							break 'b133;
																						} else {
																							v544 = splat(if v528 { u32::MAX } else { 0 });
																							break 'b133;
																						}
																					}
																					v545 = bsl_r(v444, v544, splat(if v506 { u32::MAX } else { 0 }));
																					v534 = v545;
																					break 'b130;
																				} else {
																					v534 = splat(if v506 { u32::MAX } else { 0 });
																					break 'b130;
																				}
																			}
																			v535 = v534;
																			v536 = and_r(v444, v535);
																			v538 = bsl_r(v536, add_r(v439, splat(1u32 as u32)), v439);
																			(v486, v487, v488, v489, v490) = (v502, v503, v504, v505, v538);
																			break 'b101;
																		} else {
																			(v486, v487, v488, v489, v490) = (v435, v436, v437, v438, v439);
																			break 'b101;
																		}
																	}
																	v491 = bic_r(v444, v150);
																	v492 = any(&v491);
																	if v492 {
																		v547 = v434.wrapping_add(1u32);
																		(v433, v434, v435, v436, v437, v438, v439) = (v491, v547, v486, v487, v488, v489, v490);
																		continue 'l75;
																	} else {
																		(v425, v426, v427, v428, v429) = (v486, v487, v488, v489, v490);
																		break 'b76;
																	}
																} else {
																	(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																	break 'b76;
																}
															} else {
																(v425, v426, v427, v428, v429) = (v435, v436, v437, v438, v439);
																break 'b76;
															}
														}
													} else {
														(v425, v426, v427, v428, v429) = (v382, v383, v384, v385, v386);
														break 'b76;
													}
												}
												v430 = bic_r(v397, v150);
												v431 = any(&v430);
												if v431 {
													v550 = v381.wrapping_add(1u32);
													(v380, v381, v382, v383, v384, v385, v386) = (v430, v550, v425, v426, v427, v428, v429);
													continue 'l53;
												} else {
													(v389, v390, v391, v392, v393) = (v425, v426, v427, v429, v428);
													break 'b66;
												}
											} else {
												(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
												break 'b66;
											}
										} else {
											(v389, v390, v391, v392, v393) = (v382, v383, v384, v386, v385);
											break 'b66;
										}
									}
									if v152 {
										v554 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v389));
										v556 = add_r(v554, mul_r(splat(4u32 as u32), v390));
										v558 = add_r(v556, mul_r(splat(4u32 as u32), v391));
										(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v151, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v392, splat(0u32 as u32));
										'l77: loop {
											'b88: {
												v575 = any(&v561);
												if v575 {
													v586 = splat(if ((v562 < v164)) { u32::MAX } else { 0 });
													v587 = and_r(v561, v586);
													v588 = any(&v587);
													if v588 {
														'b98: {
															v592 = 2656u32.wrapping_add(16u32.wrapping_mul(v562));
															v595 = (((v163.wrapping_add(((v592 as u64))) as u64)) as *const u32).read_unaligned();
															v599 = (((v163.wrapping_add(((v592.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
															v603 = (((v163.wrapping_add(((v592.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
															v605 = splat(if ((v603 != 0u32)) { u32::MAX } else { 0 });
															v606 = and_r(v587, v605);
															v607 = any(&v606);
															if v607 {
																v611 = bsl_r(v606, add_r(v563, splat(1u32 as u32)), v563);
																v612 = (cx.fp as u64).wrapping_add(44544);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v614 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																v615 = (cx.fp as u64).wrapping_add(50944);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v614);
																v617 = (cx.fp as u64).wrapping_add(62976);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v619 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 0u32);
																v620 = (v619 as i32);
																core::ptr::copy((v88 as u64) as *const u8, (v612 as u64) as *mut u8, 176);
																v622 = ib4fe5e86441cf403(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v160, v562);
																i1fd3e81df688698b(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v612, v622);
																core::ptr::copy((v617 as u64) as *const u8, (v615 as u64) as *mut u8, 80);
																v625 = ib8653624513351ac(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v606, v615, v562, 1u32);
																v626 = (v625 as u32);
																v627 = ceq_r(v564, splat(0u32 as u32));
																v629 = orr_r(v627, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v620 as u32).0[r]), vreinterpretq_s32_u32(v565.0[r])))));
																v630 = ceq_r(splat(v620 as u32), v565);
																v634 = orr_r(v629, and_r(v630, clt_r(splat(v626 as u32), v566)));
																v635 = and_r(v606, v634);
																v636 = bsl_r(v635, splat(v620 as u32), v565);
																v637 = bsl_r(v635, splat(v626 as u32), v566);
																v638 = bsl_r(v635, splat(v603 as u32), v564);
																(v641, v642, v643, v644, v645) = (v606, v611, v638, v636, v637);
																break 'b98;
															} else {
																(v641, v642, v643, v644, v645) = (v58, v563, v564, v565, v566);
																break 'b98;
															}
														}
														'b112: {
															v646 = bic_r(v587, v641);
															v647 = bic_r(v646, v150);
															v648 = any(&v647);
															if v648 {
																v650 = id967122a4d5c978b(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v647, v163, v164, v166, v562);
																(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v647, 0u32, v567, v568, v569, v570, v571, v572, v573, v574);
																'l111: loop {
																	v674 = any(&v664);
																	if v674 {
																		v677 = splat(if ((v665 < v599)) { u32::MAX } else { 0 });
																		v678 = and_r(v664, v677);
																		v679 = any(&v678);
																		if v679 {
																			'b137: {
																				'b136: {
																					v682 = v595.wrapping_add(v665);
																					v687 = (((v163.wrapping_add(((v166.wrapping_add(4u32.wrapping_mul(v682)) as u64))) as u64)) as *const u32).read_unaligned();
																					v691 = (((v163.wrapping_add(((v687.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v692 = v687.wrapping_add(48u32);
																					v696 = (((v163.wrapping_add(((v687.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v698 = splat(if ((v696 == 0u32)) { u32::MAX } else { 0 });
																					v699 = and_r(v678, v698);
																					v700 = bic_r(v678, v699);
																					v702 = splat(if ((v696 == 2u32)) { u32::MAX } else { 0 });
																					v703 = and_r(v700, v702);
																					v704 = bsl_r(v703, splat(3u32 as u32), splat(0u32 as u32));
																					v705 = orr_r(v699, v703);
																					v706 = bic_r(v700, v705);
																					v710 = (((base_on(&v706, (v163.wrapping_add(((v687.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v712 = splat(if ((v710 == 4294967295u32)) { u32::MAX } else { 0 });
																					v713 = bic_r(v706, v712);
																					v716 = (words2(bsl_r(v706, bsl_r(v713, splat(2u32 as u32), splat(1u32 as u32)), v704))[first(&v678) & 7] as u32);
																					if v650 {
																						if ((v716 == 3u32)) {
																							(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																							break 'b137;
																						} else {
																							break 'b136;
																						}
																					} else {
																						break 'b136;
																					}
																				}
																				if v679 {
																					v738 = v163.wrapping_add(((v687.wrapping_add(8u32) as u64)));
																					v739 = (((v738 as u64)) as *const u32).read_unaligned();
																					(v742, v743, v744) = (v678, 0u32, splat(4294967295u32 as u32));
																					'l142: loop {
																						'b147: {
																							v745 = any(&v742);
																							if v745 {
																								'b148: {
																									v773 = (v743 < 8u32);
																									if v773 {
																										v777 = bsl_r(v742, ceq_r(v744, splat(4294967295u32 as u32)), splat(if v773 { u32::MAX } else { 0 }));
																										v780 = v777;
																										break 'b148;
																									} else {
																										v780 = splat(if v773 { u32::MAX } else { 0 });
																										break 'b148;
																									}
																								}
																								v781 = v780;
																								v782 = and_r(v742, v781);
																								v783 = any(&v782);
																								if v783 {
																									'b161: {
																										v785 = (v739 != 0u32);
																										if v785 {
																											v793 = (((v163.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v743))) as u64))) as u64)) as *const u32).read_unaligned();
																											v795 = bsl_r(v782, splat(if ((v793 == v739)) { u32::MAX } else { 0 }), splat(if v785 { u32::MAX } else { 0 }));
																											v798 = v795;
																											break 'b161;
																										} else {
																											v798 = splat(if v785 { u32::MAX } else { 0 });
																											break 'b161;
																										}
																									}
																									v799 = v798;
																									v800 = and_r(v782, v799);
																									v801 = bsl_r(v800, splat(v743 as u32), v744);
																									v802 = bic_r(v782, v150);
																									v803 = any(&v802);
																									if v803 {
																										v805 = v743.wrapping_add(1u32);
																										(v742, v743, v744) = (v802, v805, v801);
																										continue 'l142;
																									} else {
																										v747 = v801;
																										break 'b147;
																									}
																								} else {
																									v747 = v744;
																									break 'b147;
																								}
																							} else {
																								v747 = v744;
																								break 'b147;
																							}
																						}
																						'b153: {
																							v748 = bic_r(v678, v150);
																							if any(&v748) { (((v163.wrapping_add(((v687.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v747)[last(&v748)] as u32)); }
																							v753 = ceq_r(v747, splat(4294967295u32 as u32));
																							v754 = (v716 == 0u32);
																							v756 = and_r(v753, splat(if v754 { u32::MAX } else { 0 }));
																							v757 = and_r(v748, v756);
																							v759 = bsl_r(v757, add_r(v666, splat(1u32 as u32)), v666);
																							v762 = v163.wrapping_add(((v687.wrapping_add(28u32) as u64)));
																							v763 = (((base_on(&v748, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v765 = cgt_r(splat(v763 as u32), v667);
																							v766 = and_r(v748, v765);
																							v767 = (((base_on(&v766, (v762 as u64)) as u64)) as *const u32).read_unaligned();
																							v768 = bsl_r(v766, splat(v767 as u32), v667);
																							v769 = if081202b281e0fbc(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v748, v163, v687);
																							v771 = bsl_r(v748, add_r(v668, splat(v769 as u32)), v668);
																							if v754 {
																								v809 = bsl_r(v748, add_r(v669, splat(1u32 as u32)), v669);
																								v811 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v669));
																								{ let i = words2(v811); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v818, v819, v820, v821, v822) = (v809, v670, v671, v672, v673);
																								break 'b153;
																							} else {
																								if ((v716 == 1u32)) {
																									v825 = bsl_r(v748, add_r(v670, splat(1u32 as u32)), v670);
																									v827 = add_r(v554, mul_r(splat(4u32 as u32), v670));
																									{ let i = words2(v827); stj_u32(v748, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v818, v819, v820, v821, v822) = (v669, v825, v671, v672, v673);
																									break 'b153;
																								} else {
																									'b166: {
																										v832 = (v716 == 2u32);
																										if v832 {
																											'b172: {
																												v837 = (((base_on(&v748, (v163.wrapping_add(((v692.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																												v838 = (((base_on(&v748, (v738 as u64)) as u64)) as *const u32).read_unaligned();
																												v839 = (v837 == v838);
																												v840 = splat(if v839 { u32::MAX } else { 0 });
																												v841 = bic_r(v748, v840);
																												v842 = any(&v841);
																												if v842 {
																													v851 = idc5f4d97ebd31f06(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v841, v163, v164, v166, v837, v838);
																													v852 = bsl_r(v841, splat(if v851 { u32::MAX } else { 0 }), splat(if v839 { u32::MAX } else { 0 }));
																													v855 = v852;
																													break 'b172;
																												} else {
																													v855 = splat(if v839 { u32::MAX } else { 0 });
																													break 'b172;
																												}
																											}
																											v856 = bsl_r(v748, v855, splat(if v832 { u32::MAX } else { 0 }));
																											v845 = v856;
																											break 'b166;
																										} else {
																											v845 = splat(if v832 { u32::MAX } else { 0 });
																											break 'b166;
																										}
																									}
																									'b179: {
																										v846 = v845;
																										v847 = and_r(v748, v846);
																										v848 = bic_r(v748, v846);
																										v849 = any(&v847);
																										if v849 {
																											v859 = bsl_r(v847, add_r(v671, splat(1u32 as u32)), v671);
																											v861 = add_r(v556, mul_r(splat(4u32 as u32), v671));
																											{ let i = words2(v861); stj_u32(v847, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v867 = v859;
																											break 'b179;
																										} else {
																											v867 = v671;
																											break 'b179;
																										}
																									}
																									v868 = any(&v848);
																									if v868 {
																										if v832 {
																											v873 = bsl_r(v848, add_r(v672, splat(1u32 as u32)), v672);
																											v875 = add_r(v556, mul_r(splat(4u32 as u32), v672));
																											{ let i = words2(v875); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v873, v673);
																											break 'b153;
																										} else {
																											v881 = bsl_r(v848, add_r(v673, splat(1u32 as u32)), v673);
																											v883 = add_r(v558, mul_r(splat(4u32 as u32), v673));
																											{ let i = words2(v883); stj_u32(v848, splat(v682 as u32), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v881);
																											break 'b153;
																										}
																									} else {
																										(v818, v819, v820, v821, v822) = (v669, v670, v867, v672, v673);
																										break 'b153;
																									}
																								}
																							}
																						}
																						(v888, v889, v890) = (v748, 0u32, splat(v692 as u32));
																						'l158: loop {
																							'b171: {
																								v891 = any(&v888);
																								if v891 {
																									v896 = splat(if ((v889 < v691)) { u32::MAX } else { 0 });
																									v897 = and_r(v888, v896);
																									v898 = any(&v897);
																									if v898 {
																										v901 = add_r(v890, splat(8u32 as u32));
																										v904 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v897, v901), 1);
																										v909 = bsl_r(v897, add_r(v890, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v904)))), v890);
																										v910 = bic_r(v897, v150);
																										v911 = any(&v910);
																										if v911 {
																											v914 = v889.wrapping_add(1u32);
																											(v888, v889, v890) = (v910, v914, v909);
																											continue 'l158;
																										} else {
																											v893 = v909;
																											break 'b171;
																										}
																									} else {
																										v893 = v890;
																										break 'b171;
																									}
																								} else {
																									v893 = v890;
																									break 'b171;
																								}
																							}
																							if v650 {
																								v917 = add_r(v893, splat(12u32 as u32));
																								v919 = add64(splat64(v163 as u64), cat_w(v917, R([vdupq_n_u32(0); 2])));
																								v920 = ld_u32(base_on(&v748, 0u64.wrapping_add((v163 as u64))), ix_on(v748, v917), 1);
																								{ let i = words2(v917); stj_u32(v748, orr_r(v920, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v163 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							} else {
																								(v725, v726, v727, v728, v729, v730, v731, v732) = (v759, v768, v771, v818, v819, v820, v821, v822);
																								break 'b137;
																							}
																						}
																					}
																				} else {
																					(v725, v726, v727, v728, v729, v730, v731, v732) = (v666, v667, v668, v669, v670, v671, v672, v673);
																					break 'b137;
																				}
																			}
																			v733 = bic_r(v678, v150);
																			v734 = any(&v733);
																			if v734 {
																				v925 = v665.wrapping_add(1u32);
																				(v664, v665, v666, v667, v668, v669, v670, v671, v672, v673) = (v733, v925, v725, v726, v727, v728, v729, v730, v731, v732);
																				continue 'l111;
																			} else {
																				(v653, v654, v655, v656, v657, v658, v659, v660) = (v725, v726, v727, v728, v729, v730, v731, v732);
																				break 'b112;
																			}
																		} else {
																			(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																			break 'b112;
																		}
																	} else {
																		(v653, v654, v655, v656, v657, v658, v659, v660) = (v666, v667, v668, v669, v670, v671, v672, v673);
																		break 'b112;
																	}
																}
															} else {
																(v653, v654, v655, v656, v657, v658, v659, v660) = (v567, v568, v569, v570, v571, v572, v573, v574);
																break 'b112;
															}
														}
														v661 = bic_r(v587, v150);
														v662 = any(&v661);
														if v662 {
															v928 = v562.wrapping_add(1u32);
															(v561, v562, v563, v564, v565, v566, v567, v568, v569, v570, v571, v572, v573, v574) = (v661, v928, v642, v643, v644, v645, v653, v654, v655, v656, v657, v658, v659, v660);
															continue 'l77;
														} else {
															(v577, v578, v579, v580, v581, v582, v583) = (v642, v654, v653, v655, v643, v644, v645);
															break 'b88;
														}
													} else {
														(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
														break 'b88;
													}
												} else {
													(v577, v578, v579, v580, v581, v582, v583) = (v563, v568, v567, v569, v564, v565, v566);
													break 'b88;
												}
											}
											if v152 {
												'b106: {
													v931 = v163.wrapping_add(476u64);
													v932 = i211ef757a1b49ec0(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v151, v163, v164);
													(((v931 as u64)) as *mut u32).write_unaligned(v932);
													(((v163.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v577)[last(&v151)] as u32));
													(((v163.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v578)[last(&v151)] as u32));
													(((v163.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v389)[last(&v151)] as u32));
													(((v167 as u64)) as *mut u32).write_unaligned(v168);
													(((v163.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v390)[last(&v151)] as u32));
													(((v163.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v554)[last(&v151)] as u32));
													(((v163.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v391)[last(&v151)] as u32));
													(((v163.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v556)[last(&v151)] as u32));
													(((v163.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v151)] as u32));
													(((v163.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v558)[last(&v151)] as u32));
													(((v163.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v579)[last(&v151)] as u32));
													(((v163.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v392)[last(&v151)] as u32));
													(((v163.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v580)[last(&v151)] as u32));
													v960 = cne_r(v581, splat(0u32 as u32));
													v961 = and_r(v151, v960);
													v962 = any(&v961);
													if v962 {
														(((v163.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v581)[last(&v961)] as u32));
														(((v163.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v582)[last(&v961)] as i32));
														(((v163.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v583)[last(&v961)] as u32));
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v973 = v113.wrapping_add(412u64);
												v975 = (((v163.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
												(((v973 as u64)) as *mut u32).write_unaligned(v975.wrapping_sub(320u32));
												v979 = cne_r(v577, splat(0u32 as u32));
												v980 = and_r(v151, v979);
												v981 = any(&v980);
												if v981 {
													v983 = v113.wrapping_add(360u64);
													(((v983 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v581))[last(&v980)] as u32));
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

/// `k0_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c95641f6613ee6d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v7 = (cx.fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (cx.fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (cx.fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (cx.fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = i9d11533e3b419eeb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `house_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2c96efa5e952fbff(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2caedeb6e6926cda(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v38: bool;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: bool;
	let mut v44: bool;
	let mut v72: bool;
	let mut v106: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v56: u32;
	let mut v68: bool;
	let mut v57: u32;
	let mut v60: u64;
	let mut v64: u32;
	let mut v65: bool;
	let mut v66: bool;
	let mut v126: u32;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v165: u32;
	let mut v76: u32;
	let mut v90: bool;
	let mut v127: u64;
	let mut v128: u32;
	let mut v131: u64;
	let mut v170: u32;
	let mut v213: u64;
	let mut v79: bool;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v157: u32;
	let mut v84: bool;
	let mut v182: u64;
	let mut v183: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v194: u32;
	let mut v198: u32;
	let mut v200: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v225: u32;
	let mut v205: u32;
	let mut v219: u32;
	let mut v220: bool;
	let mut v259: u32;
	let mut v236: u32;
	let mut v237: bool;
	let mut v240: bool;
	let mut v262: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v249: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(6912);
		(((v21 as u64)) as *mut u32).write_unaligned(0u32);
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, false);
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						'b16: {
							v47 = v21.wrapping_add(56u64);
							v48 = (((v21 as u64)) as *const u32).read_unaligned();
							v52 = ic4215d0645da25cd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v29, v47.wrapping_add((((v48 as u64)).wrapping_mul(32u64))));
							v53 = (v52 == v24);
							v54 = (0u32 < v52);
							if v54 {
								v72 = v53;
								break 'b16;
							} else {
								v72 = v54;
								break 'b16;
							}
						}
						'b31: {
							if v72 {
								v56 = 0u32;
								'l30: loop {
									v57 = (((v21 as u64)) as *const u32).read_unaligned();
									v60 = v47.wrapping_add((((v57 as u64)).wrapping_mul(32u64)));
									v64 = (((v60.wrapping_add((((v56 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v65 = (v64 == v56);
									v66 = any(&v4);
									if v66 {
										v76 = v56.wrapping_add(1u32);
										if v66 {
											'b65: {
												v79 = (v76 < v52);
												if v79 {
													v84 = v65;
													break 'b65;
												} else {
													v84 = v79;
													break 'b65;
												}
											}
											if v84 {
												v56 = v76;
												continue 'l30;
											} else {
												v68 = v65;
												break 'b31;
											}
										} else {
											v68 = v65;
											break 'b31;
										}
									} else {
										v68 = v65;
										break 'b31;
									}
								}
							} else {
								v68 = v53;
								break 'b31;
							}
						}
						'b48: {
							if v30 {
								v90 = v30;
								break 'b48;
							} else {
								v90 = v68;
								break 'b48;
							}
						}
						v91 = v21.wrapping_add(36u64);
						v92 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v91.wrapping_add((((v92 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v97 = v21.wrapping_add(16u64);
						v98 = (((v21 as u64)) as *const u32).read_unaligned();
						(((v21 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(1u32));
						(((v97.wrapping_add((((v98 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v52);
						v43 = v90;
						break 'b9;
					}
				}
				v44 = any(&v4);
				if v44 {
					v106 = v29.wrapping_add(1u32);
					if v44 {
						if ((v106 < v26)) {
							(v29, v30) = (v106, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = false;
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b19: {
			if ((v24 <= 8u32)) {
				if ((!v38)) {
					'b34: {
						if v39 {
							if ((0u32 < v24)) {
								v126 = 0u32;
								'l42: loop {
									v127 = v21.wrapping_add(56u64);
									v128 = (((v21 as u64)) as *const u32).read_unaligned();
									v131 = v127.wrapping_add((((v128 as u64)).wrapping_mul(32u64)));
									(((v131.wrapping_add((((v126 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v126);
									if v39 {
										v157 = v126.wrapping_add(1u32);
										if v39 {
											if ((v157 < v24)) {
												v126 = v157;
												continue 'l42;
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
					v137 = v21.wrapping_add(36u64);
					v138 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v21.wrapping_add(16u64);
					v144 = (((v21 as u64)) as *const u32).read_unaligned();
					(((v21 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v24);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v122 = (cx.fp as u64).wrapping_add(6916);
			v123 = (((v21 as u64)) as *const u32).read_unaligned();
			(((v122 as u64)) as *mut u32).write_unaligned(v123);
			if v39 {
				if v27 {
					v165 = 0u32;
					'l43: loop {
						'b59: {
							v170 = (((v20.wrapping_add(((64u32.wrapping_add(v165.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v170 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v39 {
									v182 = v21.wrapping_add(36u64);
									v183 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v182.wrapping_add((((v183 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v170);
									v188 = v21.wrapping_add(16u64);
									v189 = (((v21 as u64)) as *const u32).read_unaligned();
									v192 = v188.wrapping_add((((v189 as u64)).wrapping_mul(4u64)));
									v193 = v21.wrapping_add(56u64);
									v194 = (((v21 as u64)) as *const u32).read_unaligned();
									v198 = ic4215d0645da25cd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, v20, v165, v193.wrapping_add((((v194 as u64)).wrapping_mul(32u64))));
									(((v192 as u64)) as *mut u32).write_unaligned(v198);
									v200 = (((v21 as u64)) as *const u32).read_unaligned();
									(((v21 as u64)) as *mut u32).write_unaligned(v200.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v39 {
							v205 = v165.wrapping_add(1u32);
							if v39 {
								if ((v205 < v26)) {
									v165 = v205;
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
		if v39 {
			'b64: {
				v213 = (cx.fp as u64).wrapping_add(6924);
				(((v213 as u64)) as *mut u32).write_unaligned(0u32);
				if v39 {
					if v27 {
						v217 = 0u32;
						'l70: loop {
							'b82: {
								v219 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 != 0u32);
								if v220 {
									v236 = (((v20.wrapping_add(((64u32.wrapping_add(v217.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v237 = (v236 == 32u32);
									v240 = v237;
									break 'b82;
								} else {
									v240 = v220;
									break 'b82;
								}
							}
							'b85: {
								if v240 {
									v244 = 1u32;
									break 'b85;
								} else {
									v244 = 0u32;
									break 'b85;
								}
							}
							v245 = (((v213 as u64)) as *const u32).read_unaligned();
							(((v213 as u64)) as *mut u32).write_unaligned(v245.wrapping_add(v244));
							if v39 {
								v249 = v217.wrapping_add(1u32);
								if v39 {
									if ((v249 < v26)) {
										v217 = v249;
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v222 = (cx.fp as u64).wrapping_add(6920);
				v223 = (((v213 as u64)) as *const u32).read_unaligned();
				v225 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v225 == 3u32)) {
					v259 = v24;
					break 'b79;
				} else {
					v259 = 0u32;
					break 'b79;
				}
			}
			(((v222 as u64)) as *mut u32).write_unaligned(v223.wrapping_add(v259));
			v262 = (cx.fp as u64).wrapping_add(15872);
			core::ptr::copy((v21 as u64) as *const u8, (v262 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i2ce564647ee83af1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v65: u32;
	'b3: {
		v3 = k;
		v14 = (cx.fp as u64).wrapping_add(7424);
		v15 = (cx.fp as u64).wrapping_add(14336);
		ie6c0bb9264eb0079(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v17 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 216);
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		v21 = (((v15.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(21248);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v24);
		v26 = (cx.fp as u64).wrapping_add(23296);
		icae2f24fbcc09aa5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v25, v21);
		v28 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v31 = (((v23 as u64)) as *const u32).read_unaligned();
		v32 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v31);
		v34 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v35 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v34);
		v36 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		v40 = (((v38.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(28928);
		i631850ca9559c62b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v35, v14, v40);
		v43 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v43 as u64) as *const u8, (v41 as u64) as *mut u8, 104);
		v46 = (((v41.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v48 = (((v41.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v41.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v36 as u64) as *mut u8, 64);
		v52 = (((v36 as u64)) as *const u64).read_unaligned();
		v54 = (((v52.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			if ((v50 != 0u32)) {
				v65 = (((v46.wrapping_add(((v48.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v60 = v65;
				break 'b3;
			} else {
				v60 = 0u32;
				break 'b3;
			}
		}
	}
	return v60;
}

