//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_value`, called.
pub(super) unsafe fn i8a4928639a0d35ef(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = ifa366a05c8f38a43(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `atoms_end`, called.
pub(super) unsafe fn i8a95bcad73b37de1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v8 = lda_u64(a0, v2);
	v10 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	v11 = add_r(v10, splat(64u32 as u32));
	v14 = and_r(v11, splat(((!7u32)) as u32));
	v15 = lda_u64(a0, v2);
	v18 = lda_u32(add64(v15, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = add_r(v14, mul_r(v18, splat((8i64 as i32) as u32)));
	v26 = lda_u32(add64(v8, cat_w(add_r(v21, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
	return v26;
}

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn i8a9e9e65390bae68(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v41: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v150: u32;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v161: u32;
	let mut v203: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v181: bool;
	let mut v214: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v183: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v225: u64;
	let mut v226: bool;
	let mut v194: u32;
	let mut v188: R<2>;
	let mut v192: R<2>;
	let mut v235: u64;
	let mut v236: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v269: u32;
	let mut v270: R<2>;
	let mut v271: u32;
	let mut v274: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v298: bool;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v300: bool;
	let mut v337: u32;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v309: u32;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v313: u64;
	let mut v318: R<2>;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v335: R<2>;
	v11 = k;
	v41 = 0u32;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				'b17: {
					v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
					v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
					v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v139 = 4u32.wrapping_add(v138);
					v140 = (((v79 as u64)) as *const u32).read_unaligned();
					if v126 {
						if ((0u32 < v136)) {
							(v143, v144, v145, v146, v147, v148) = (v125, 0u32, splat(v41 as u32), splat(v41 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l18: loop {
								'b25: {
									v150 = (((base_on(&v143, (v134.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
									v151 = bsl_r(v143, splat(v150 as u32), v145);
									v152 = v150;
									v156 = 384u32.wrapping_add(4u32.wrapping_mul(v152.wrapping_mul(v144).wrapping_add(3u32)));
									v157 = bsl_r(v143, splat(v156 as u32), v146);
									v158 = v156;
									v161 = (((base_on(&v143, (v134.wrapping_add(((v158 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v161.wrapping_shr(28u32 as u32) != 5u32)) {
										(v175, v176) = (v147, v148);
										break 'b25;
									} else {
										v181 = any(&v143);
										if v181 {
											v183 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v143, v131, v134, v144, v140);
											if v183 {
												v188 = bsl_r(v143, add_r(v147, splat(((v161 & 268435455u32)) as u32)), v147);
												(v175, v176) = (v188, v148);
												break 'b25;
											} else {
												v192 = bsl_r(v143, add_r(v148, splat(((v161 & 268435455u32)) as u32)), v148);
												(v175, v176) = (v147, v192);
												break 'b25;
											}
										} else {
											(v175, v176) = (v147, v148);
											break 'b25;
										}
									}
								}
								v177 = bic_r(v143, v124);
								v178 = any(&v177);
								if v178 {
									v194 = v144.wrapping_add(1u32);
									if v178 {
										if ((v194 < v136)) {
											(v143, v144, v145, v146, v147, v148) = (v177, v194, v151, v157, v175, v176);
											continue 'l18;
										} else {
											(v165, v166) = (v176, v175);
											break 'b17;
										}
									} else {
										(v165, v166) = (v176, v175);
										break 'b17;
									}
								} else {
									(v165, v166) = (v176, v175);
									break 'b17;
								}
							}
						} else {
							(v165, v166) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b17;
						}
					} else {
						(v165, v166) = (splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				}
				v167 = bic_r(v125, v124);
				v168 = any(&v167);
				if v168 {
					'b28: {
						v203 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v203 != 0u32)) {
							v214 = 0u32;
							break 'b28;
						} else {
							v209 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v210 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v62, v209);
							v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v214 = v212;
							break 'b28;
						}
					}
					v215 = v76.wrapping_add(28u64);
					v216 = (((v215 as u64)) as *const u32).read_unaligned();
					v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v62, v216);
					v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v220 = 4u32.wrapping_mul(v139);
					v225 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v214 as u32), v165))), R([vdupq_n_u32(0); 2])))[first(&v167) & 7] as u64);
					v226 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v87, 4u32, v225);
					if ((!v226)) {
						return ;
					} else {
						if v168 {
							v235 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v219 as u32), v166))), R([vdupq_n_u32(0); 2])))[first(&v167) & 7] as u64);
							v236 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v87, 7u32, v235);
							if ((!v236)) {
								return ;
							} else {
								if v168 {
									'b49: {
										v243 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v244 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v62, v243);
										v245 = (((v215 as u64)) as *const u32).read_unaligned();
										v246 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v62, v245);
										v248 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v249 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, v62, v248);
										if v168 {
											if ((0u32 < v136)) {
												(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v167, 0u32, splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v41 as u32), splat(v219 as u32), splat(v41 as u32), splat(v41 as u32), splat(v214 as u32));
												'l50: loop {
													'b55: {
														v262 = v134.wrapping_add(324u64);
														v263 = (((base_on(&v252, (v262 as u64)) as u64)) as *const u32).read_unaligned();
														v264 = bsl_r(v252, splat(v263 as u32), v254);
														v265 = v263;
														v269 = 384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v253).wrapping_add(3u32)));
														v270 = bsl_r(v252, splat(v269 as u32), v255);
														v271 = v269;
														v274 = (((base_on(&v252, (v134.wrapping_add(((v271 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
														if ((v274.wrapping_shr(28u32 as u32) != 5u32)) {
															(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
															break 'b55;
														} else {
															v298 = any(&v252);
															if v298 {
																v300 = i83f8b882f593e240(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v252, v131, v134, v253, v140);
																if v300 {
																	v303 = (((v262 as u64)) as *const u32).read_unaligned();
																	v304 = bsl_r(v252, splat(v303 as u32), v256);
																	v305 = v303;
																	v309 = 384u32.wrapping_add(4u32.wrapping_mul(v305.wrapping_mul(v253).wrapping_add(3u32)));
																	v310 = bsl_r(v252, splat(v309 as u32), v257);
																	v311 = v309;
																	v313 = v134.wrapping_add(((v311 as u64)));
																	(((v313 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v258))[last(&v252)] as u32));
																	v318 = bsl_r(v252, add_r(v258, splat(((v274 & 268435455u32)) as u32)), v258);
																	(v288, v289, v290, v291, v292, v293) = (v304, v310, v318, v259, v260, v261);
																	break 'b55;
																} else {
																	v320 = (((v262 as u64)) as *const u32).read_unaligned();
																	v321 = bsl_r(v252, splat(v320 as u32), v259);
																	v322 = v320;
																	v326 = 384u32.wrapping_add(4u32.wrapping_mul(v322.wrapping_mul(v253).wrapping_add(3u32)));
																	v327 = bsl_r(v252, splat(v326 as u32), v260);
																	v328 = v326;
																	v330 = v134.wrapping_add(((v328 as u64)));
																	(((v330 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v261))[last(&v252)] as u32));
																	v335 = bsl_r(v252, add_r(v261, splat(((v274 & 268435455u32)) as u32)), v261);
																	(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v321, v327, v335);
																	break 'b55;
																}
															} else {
																(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
																break 'b55;
															}
														}
													}
													v294 = bic_r(v252, v124);
													v295 = any(&v294);
													if v295 {
														v337 = v253.wrapping_add(1u32);
														if v295 {
															if ((v337 < v136)) {
																(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v294, v337, v264, v270, v288, v289, v290, v291, v292, v293);
																continue 'l50;
															} else {
																(v278, v279) = (v293, v290);
																break 'b49;
															}
														} else {
															(v278, v279) = (v293, v290);
															break 'b49;
														}
													} else {
														(v278, v279) = (v293, v290);
														break 'b49;
													}
												}
											} else {
												(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
												break 'b49;
											}
										} else {
											(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
											break 'b49;
										}
									}
									v280 = bic_r(v167, v124);
									v281 = any(&v280);
									if v281 {
										(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v278)[last(&v280)] as u32));
										(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
										(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v279)[last(&v280)] as u32));
										(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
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

/// `wv_parent`, called.
pub(super) unsafe fn i8a9eda39d461de15(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = if618213a39674ffa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

/// `probe_of`, called.
pub(super) unsafe fn i8aae7c398d4a61f3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	v0 = k;
	v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v7 = fla((cx.fp as u64).wrapping_add(17664), 352);
	ie54d516a7579ceed(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = fla((cx.fp as u64).wrapping_add(57856), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v0, 352);
	v12 = fla((cx.fp as u64).wrapping_add(6700), 352);
	{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6680), 352);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6664), 352);
	{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(29184), 352);
	cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `replace_rows_replace_items_inner`, called.
pub(super) unsafe fn i8aaf1d4058cae468(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `phase_enc`, called.
pub(super) unsafe fn i8af63fef6cfc295b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v6: R<2>;
	let mut v10: u32;
	let mut v21: i64;
	let mut v28: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: i64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v170: bool;
	let mut v156: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v172: R<2>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v204: bool;
	let mut v339: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v248: R<4>;
	let mut v249: u64;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<4>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v277: R<4>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v302: R<4>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v347: R<4>;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v364: u64;
	let mut v365: u64;
	let mut v367: R<4>;
	let mut v369: R<4>;
	let mut v372: R<4>;
	let mut v373: R<4>;
	let mut v375: R<4>;
	let mut v377: R<4>;
	let mut v380: R<4>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v385: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v391: R<4>;
	let mut v393: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v399: R<4>;
	let mut v401: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: R<4>;
	let mut v409: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: u64;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v329: u32;
	let mut v332: R<2>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v434: u32;
	v6 = k;
	v10 = 0u32;
	v21 = 0i64;
	v28 = 0u64;
	v36 = add64(a0, splat64(328u64 as u64));
	v37 = lda_u32(v36, v6);
	v38 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v37); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v39 = lda_u32(v36, v6);
	v40 = bsl_r(v6, { let w0 = words2(a1); let w1 = words2(v39); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v41 = add64(a0, splat64(240u64 as u64));
	v43 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v44 = i38f6bfca385fbed3(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v41, v43, v38);
	v46 = ceq_r(v44, splat(0u32 as u32));
	v47 = and_r(v6, v46);
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		'b5: {
			v51 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v53 = lda_u32(add64(a0, splat64(312u64 as u64)), v48);
			v55 = ceq_r(v53, splat(2u32 as u32));
			v56 = bic_r(v48, v55);
			v57 = mul_r(v40, splat(128u32 as u32));
			v59 = bsl_r(v56, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v60 = fla((cx.fp as u64).wrapping_add(13312), 32);
			i35104cf23de65895(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v48, v41, v38, splat(0u32 as u32), v59);
			v62 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v48, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v48, 32);
			v66 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(16u64)) as *const u8, iota(0), 32);
			v68 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(20u64)) as *const u8, iota(0), 32);
			v69 = sub_r(v57, v66);
			v70 = add_r(v69, splat(128u32 as u32));
			v72 = clt_r(v68, v70);
			v73 = bic_r(v48, v72);
			v74 = bsl_r(v73, v70, v68);
			v75 = ceq_r(v44, splat(6u32 as u32));
			v76 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v48, a0, v51, splat(0u32 as u32));
			v77 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v48, a0, v51, splat(0u32 as u32), v75);
			v78 = sub_r(v68, splat(1u32 as u32));
			v79 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v48, a0, v51, v78);
			v80 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v48, a0, v51, v78, v75);
			v81 = cgt_r(v69, splat(0u32 as u32));
			v82 = v81;
			v83 = and_r(v48, v82);
			v84 = bic_r(v48, v82);
			v85 = any(&v83);
			if v85 {
				v89 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v83, a0, v51, sub_r(v69, splat(1u32 as u32)));
				v92 = v89;
				break 'b5;
			} else {
				v92 = splat64(v21 as u64);
				break 'b5;
			}
		}
		'b8: {
			v93 = bsl_w(v84, splat64((0i64 as i64) as u64), v92);
			if v85 {
				v96 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v83, a0, v51, sub_r(v69, splat(1u32 as u32)), v75);
				v99 = v96;
				break 'b8;
			} else {
				v99 = splat64(v21 as u64);
				break 'b8;
			}
		}
		v100 = bsl_w(v84, splat64((0i64 as i64) as u64), v99);
		(v102, v103) = (v48, 0u32);
		'l9: loop {
			'b14: {
				v104 = any(&v102);
				if v104 {
					v107 = clt_r(splat(v103 as u32), v44);
					v108 = and_r(v102, v107);
					v109 = any(&v108);
					if v109 {
						v112 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v113 = (v103 as u64);
						v114 = v113.wrapping_mul(8u64);
						v115 = add64(v112, splat64(v114 as u64));
						v116 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v103, v76, v77);
						{ let i = words2(iota(0)); stj_u64(v108, v116, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v118 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v119 = add64(v118, splat64(v114 as u64));
						v120 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v114 as u64))) as *const u8, iota(0), 48);
						v121 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v103, v79, v80);
						v122 = ia594d4904cebeef4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v120, v121, v68);
						{ let i = words2(iota(0)); stj_u64(v108, v122, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v124 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words2(iota(0)); stj_u64(v108, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v127 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v128 = add64(v127, splat64(v114 as u64));
						v129 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words2(iota(0)); stj_u64(v108, splat64(v129 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v131 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v132 = add64(v131, splat64(v114 as u64));
						v133 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v108, v103, v93, v100);
						{ let i = words2(iota(0)); stj_u64(v108, v133, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v135 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v136 = add64(v135, splat64(v114 as u64));
						{ let i = words2(iota(0)); stj_u64(v108, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v139 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words2(iota(0)); stj_u64(v108, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v142 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words2(iota(0)); stj_u64(v108, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v145 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words2(iota(0)); stj_u64(v108, splat64(v129 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v148 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v149 = v113.wrapping_mul(4u64);
						{ let i = words2(iota(0)); stj_u32(v108, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v152 = bic_r(v108, v47);
						v153 = any(&v152);
						if v153 {
							v156 = v103.wrapping_add(1u32);
							(v102, v103) = (v152, v156);
							continue 'l9;
						} else {
							(v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169) = (v48, v69, splat(if false { u32::MAX } else { 0 }), v81, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
							break 'b14;
						}
					} else {
						(v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169) = (v48, v69, splat(if false { u32::MAX } else { 0 }), v81, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
						break 'b14;
					}
				} else {
					(v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169) = (v48, v69, splat(if false { u32::MAX } else { 0 }), v81, splat64(v21 as u64), splat64(v21 as u64), splat(v10 as u32), splat64(v28 as u64), splat64(v21 as u64), splat64(v28 as u64), splat64(v21 as u64));
					break 'b14;
				}
			}
			'l14: loop {
				'b21: {
					v170 = any(&v159);
					if v170 {
						v175 = clt_r(v160, v74);
						v176 = and_r(v159, v175);
						v177 = any(&v176);
						if v177 {
							v180 = i781e6296d15e5921(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v176, a0, v51, v160);
							v181 = i857529c63f61abdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v176, a0, v51, v160, v75);
							v182 = v180;
							v185 = sub64(v182, v181);
							v186 = eor_r(v180, v181);
							v192 = bsl_r(v176, orr_r(v161, and_r(v75, lt64s(and_r(v186, eor_r(v180, v185)), splat64((0i64 as i64) as u64)))), v161);
							(v195, v196, v197, v198, v199, v200, v201, v202, v203) = (v176, 0u32, v163, v164, v165, v166, v167, v168, v169);
							'l22: loop {
								'b30: {
									v204 = any(&v195);
									if v204 {
										v218 = clt_r(splat(v196 as u32), v44);
										v219 = and_r(v195, v218);
										v220 = any(&v219);
										if v220 {
											v223 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v196, v180, v181);
											v224 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v225 = (v196 as u64);
											v226 = v225.wrapping_mul(8u64);
											v227 = add64(v224, splat64(v226 as u64));
											v228 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v230 = lt64s(v223, v228);
											v231 = and_r(v219, v230);
											v232 = bic_r(v219, v230);
											v233 = bsl_w(v231, v223, v197);
											v234 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v235 = bsl_w(v232, v234, v233);
											{ let i = words2(iota(0)); stj_u64(v219, v235, |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v237 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v238 = add64(v237, splat64(v226 as u64));
											v239 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v241 = lt64s(v239, v223);
											v242 = and_r(v219, v241);
											v243 = bic_r(v219, v241);
											v244 = bsl_w(v242, v223, v198);
											v245 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v246 = bsl_w(v243, v245, v244);
											{ let i = words2(iota(0)); stj_u64(v219, v246, |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v248 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v249 = v225.wrapping_mul(4u64);
											v250 = add64(v248, splat64(v249 as u64));
											v251 = ceq_r(v162, R([vdupq_n_u32(0); 2]));
											v252 = v251;
											v253 = bic_r(v219, v252);
											v254 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v255 = add64(v254, splat64(v226 as u64));
											v256 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v259 = orr_r(v251, ne64(v223, v256));
											v260 = and_r(v219, v259);
											v261 = bic_r(v219, v259);
											v263 = bsl_r(v261, splat(0u32 as u32), bsl_r(v260, splat(1u32 as u32), v199));
											v264 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v249 as u64))) as *const u8, iota(0), 24);
											{ let i = words2(iota(0)); stj_u32(v219, add_r(v264, v263), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v249 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v219, v223, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v268 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v269 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v271 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v272 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v274 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											v275 = fla((cx.fp as u64).wrapping_add(33792), 16);
											i4899ec5747c1e171(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v223, v271, v160, v274);
											v277 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v219, 16);
											v280 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v281 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v282 = add64(v281, splat64(v226 as u64));
											v283 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v219, v283, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v285 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v286 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v287 = add64(v286, splat64(v226 as u64));
											v288 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v219, v288, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v290 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v291 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v292 = add64(v291, splat64(v226 as u64));
											v293 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v219, v293, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v295 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v296 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v297 = add64(v296, splat64(v226 as u64));
											v298 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v226 as u64))) as *const u8, iota(0), 48);
											{ let i = words2(iota(0)); stj_u64(v219, v298, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v300 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i77e9c29e3eb22874(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v280, v268);
											v302 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v219, 16);
											v306 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v308 = ld_u64(((cx.fp as u64).wrapping_add(35328).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v309 = bsl_w(v219, v306, v200);
											v310 = bsl_w(v219, v308, v201);
											v311 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i8e93ee3f396af2a4(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v219, v290, v268);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v219, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v219, 16);
											v316 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v318 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v319 = bsl_w(v219, v316, v202);
											v320 = bsl_w(v219, v318, v203);
											{ let i = words2(iota(0)); stj_u64(v219, v309, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v219, v310, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v219, v319, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											{ let i = words2(iota(0)); stj_u64(v219, v320, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v226 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v325 = bic_r(v219, v47);
											v326 = any(&v325);
											if v326 {
												v329 = v196.wrapping_add(1u32);
												(v195, v196, v197, v198, v199, v200, v201, v202, v203) = (v325, v329, v235, v246, v263, v309, v310, v319, v320);
												continue 'l22;
											} else {
												(v206, v207, v208, v209, v210, v211, v212) = (v235, v246, v263, v309, v310, v319, v320);
												break 'b30;
											}
										} else {
											(v206, v207, v208, v209, v210, v211, v212) = (v197, v198, v199, v200, v201, v202, v203);
											break 'b30;
										}
									} else {
										(v206, v207, v208, v209, v210, v211, v212) = (v197, v198, v199, v200, v201, v202, v203);
										break 'b30;
									}
								}
								v213 = bic_r(v176, v47);
								v214 = bsl_r(v213, splat(if true { u32::MAX } else { 0 }), v162);
								v215 = any(&v213);
								if v215 {
									v332 = add_r(v160, splat(1u32 as u32));
									(v159, v160, v161, v162, v163, v164, v165, v166, v167, v168, v169) = (v213, v332, v192, v214, v206, v207, v208, v209, v210, v211, v212);
									continue 'l14;
								} else {
									v172 = v192;
									break 'b21;
								}
							}
						} else {
							v172 = v161;
							break 'b21;
						}
					} else {
						v172 = v161;
						break 'b21;
					}
				}
				(v335, v336, v337, v338) = (v48, 0u32, splat(v10 as u32), splat(v10 as u32));
				'l23: loop {
					v339 = any(&v335);
					if v339 {
						v342 = clt_r(splat(v336 as u32), v44);
						v343 = and_r(v335, v342);
						v344 = any(&v343);
						if v344 {
							'b39: {
								v347 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v41), &v343, 104);
								v349 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v350 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v351 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v352 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v359 = bsl_r(v343, add_r(v350, mul_r(add_r(mul_r(add_r(mul_r(v38, v352), v40), splat(6u32 as u32)), splat(v336 as u32)), splat(64u32 as u32))), v337);
								v360 = lda_u64(v41, v343);
								v362 = add64(v360, cat_w(v359, R([vdupq_n_u32(0); 2])));
								v363 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v364 = (v336 as u64);
								v365 = v364.wrapping_mul(8u64);
								v367 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v362, v343, v367);
								v369 = lda_u64(v41, v343);
								v372 = add64(v369, cat_w(add_r(v359, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
								v373 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v375 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v372, v343, v375);
								v377 = lda_u64(v41, v343);
								v380 = add64(v377, cat_w(add_r(v359, splat(16u32 as u32)), R([vdupq_n_u32(0); 2])));
								v381 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v383 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v380, v343, v383);
								v385 = lda_u64(v41, v343);
								v388 = add64(v385, cat_w(add_r(v359, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v389 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v391 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v388, v343, v391);
								v393 = lda_u64(v41, v343);
								v396 = add64(v393, cat_w(add_r(v359, splat(32u32 as u32)), R([vdupq_n_u32(0); 2])));
								v397 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v399 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v396, v343, v399);
								v401 = lda_u64(v41, v343);
								v404 = add64(v401, cat_w(add_r(v359, splat(40u32 as u32)), R([vdupq_n_u32(0); 2])));
								v405 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v407 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v365 as u64))) as *const u8, iota(0), 48);
								sta_u64(v404, v343, v407);
								v409 = lda_u64(v41, v343);
								v412 = add64(v409, cat_w(add_r(v359, splat(56u32 as u32)), R([vdupq_n_u32(0); 2])));
								v413 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v414 = v364.wrapping_mul(4u64);
								v416 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v414 as u64))) as *const u8, iota(0), 24);
								v417 = (v336 == 0u32);
								if v417 {
									v420 = bsl_r(v343, v172, splat(if v417 { u32::MAX } else { 0 }));
									v423 = v420;
									break 'b39;
								} else {
									v423 = splat(if v417 { u32::MAX } else { 0 });
									break 'b39;
								}
							}
							v424 = v423;
							v425 = and_r(v343, v424);
							v426 = bic_r(v343, v424);
							v428 = bsl_r(v426, splat(0u32 as u32), bsl_r(v425, splat(65536u32 as u32), v338));
							sta_u32(v412, v343, orr_r(v416, v428));
							v431 = bic_r(v343, v47);
							v432 = any(&v431);
							if v432 {
								v434 = v336.wrapping_add(1u32);
								(v335, v336, v337, v338) = (v431, v434, v359, v428);
								continue 'l23;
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
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
pub(super) unsafe fn i8afac8cd5ada5826(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iaa9e27404cce2c9c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ib3fee7850d5b7c8d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wave_join_scan`'s chunk of every lane.
pub(super) unsafe fn i8b624a58dc871ece(cx: Cx) {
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
	i7fb1716f6f12b379(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_encruns_inner`, called.
pub(super) unsafe fn i8b63b4735526e266(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v77: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v105: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u64;
	let mut v115: u32;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: R<4>;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v143: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v6, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v6, v94);
		v96 = bic_r(v6, v95);
		v97 = any(&v96);
		if v97 {
			v108 = (cx.fp as u64).wrapping_add(19968);
			v109 = (cx.fp as u64).wrapping_add(26624);
			i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v63, v66, false);
			v111 = (cx.fp as u64).wrapping_add(75776);
			core::ptr::copy((v111 as u64) as *const u8, (v109 as u64) as *mut u8, 208);
			core::ptr::copy((v109 as u64) as *const u8, (v108 as u64) as *mut u8, 208);
			v115 = (((v109.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v117 = v63.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v119, splat(v115 as u32));
			v122 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v96, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v96, 64);
			v125 = (((v117 as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v125);
			v127 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v129 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v49, v129);
			v131 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v96, 64);
			v133 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v96);
			v136 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i52731383dc0380b3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v130, v108, v135);
			v138 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v96, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v96, 104);
			v141 = fla((cx.fp as u64).wrapping_add(44288), 352);
			id9595516f11ddbea(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, splat64(v108 as u64), v116, v126, v127);
			v143 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v96, 352);
			i046d51ec2d6e3652(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v96, v141, v77);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_stats_items_n`, called.
pub(super) unsafe fn i8b7a19a894160eb9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v16 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v20, v16);
		v23 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (cx.fp as u64).wrapping_add(25088);
			i70255fc8397d1b28(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v9, v27);
			v38 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 280);
			v40 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 280);
			v42 = (cx.fp as u64).wrapping_add(34828);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (cx.fp as u64).wrapping_add(34840);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (cx.fp as u64).wrapping_add(34832);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (cx.fp as u64).wrapping_add(34844);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (cx.fp as u64).wrapping_add(34836);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (cx.fp as u64).wrapping_add(34848);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn i8b8a89a9fd5f81ce(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: u32;
	v1 = k;
	v10 = i56e7040f14f4d86d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, splat(0u32 as u32), 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, 1u32, v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(splat(v18 as u32), v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = id5c53dbc4a6cccf1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, splat(v18 as u32), 1u32, 2u32, add_r(sub_r(a3, v13), splat(v18 as u32)));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v37 = v18.wrapping_add(1u32);
						(v17, v18, v19) = (v26, v37, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i8b8f9a3434951ad9(cx: Cx) {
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
	iea452dba41f974fc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_header_items_inner`, called.
pub(super) unsafe fn i8b9f2b6313737215(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words2(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout_items`'s chunk of every lane.
pub(super) unsafe fn i8ba82a9caad5c702(cx: Cx) {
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
	i5e0e39a8d22061f3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_seal`'s chunk of every lane.
pub(super) unsafe fn i8bd0638d8422593d(cx: Cx) {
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
	i6d8f26d00a05738c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_derived`, called.
pub(super) unsafe fn i8c6a24a02cfa0484(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: bool;
	let mut v8: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v21: R<2>;
	let mut v18: u32;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: u32;
	let mut v41: R<4>;
	let mut v43: u64;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: u32;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v21 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b7: {
				v18 = i99b0eef847ec2bd4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
				if ((0u32 < v18)) {
					(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
					'l6: loop {
						'b10: {
							v28 = i71d243772d9d25c9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v23, a0, v14, v24);
							v29 = v28;
							v30 = and_r(v23, v29);
							v31 = any(&v30);
							if v31 {
								v40 = idc8ab3b1850e5a90(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v30, a0, v14, v24);
								v41 = fla((cx.fp as u64).wrapping_add(14592), 80);
								i9752f09c39d40a18(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v30, a0, v40);
								v43 = (cx.fp as u64).wrapping_add(26624);
								cpy(at((cx.fp as u64).wrapping_add(14592), iota(0), 80), [(v43 as u64); 8], &v30, 80);
								v45 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v30, v41, splat(v24 as u32), splat(2u32 as u32));
								v46 = bsl_w(v30, v45, v25);
								v48 = bsl_r(v30, eq64(v46, a1), v28);
								(v51, v52) = (v48, v46);
								break 'b10;
							} else {
								(v51, v52) = (v28, v25);
								break 'b10;
							}
						}
						v53 = v51;
						v54 = and_r(v23, v53);
						v55 = bsl_r(v54, splat(if true { u32::MAX } else { 0 }), v26);
						v56 = orr_r(v27, v54);
						v57 = bic_r(v23, v56);
						v58 = any(&v57);
						if v58 {
							v60 = v24.wrapping_add(1u32);
							if v58 {
								if ((v60 < v18)) {
									(v23, v24, v25, v26, v27) = (v57, v60, v52, v55, v56);
									continue 'l6;
								} else {
									(v33, v34) = (v56, v55);
									break 'b7;
								}
							} else {
								(v33, v34) = (v56, v55);
								break 'b7;
							}
						} else {
							(v33, v34) = (v56, v55);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v8, splat(if v7 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v34);
			v21 = v36;
			break 'b3;
		}
	}
	return v21;
}

/// `rr_next`, called.
pub(super) unsafe fn i8c86028cf92b0239(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i8afac8cd5ada5826(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i27a3046ee74f8e88(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn i8d27404abdfdd9aa(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v34: R<2>;
	let mut v45: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v164: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v166: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v167: R<2>;
	let mut v121: bool;
	let mut v134: u32;
	let mut v192: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v198: bool;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v132: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v315: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v283: R<2>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v27 = ceq_r(a5, splat(4294967295u32 as u32));
		v28 = and_r(v4, v27);
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v29, 0u32, splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v45 = any(&v36);
					if v45 {
						v53 = add64(a0, splat64(176u64 as u64));
						v54 = lda_u64(v53, v36);
						v58 = lda_u32(add64(v54, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
						v59 = bsl_r(v36, v58, v38);
						v60 = clt_r(splat(v37 as u32), v59);
						v63 = and_r(v60, clt_r(v39, splat(2u32 as u32)));
						v64 = and_r(v36, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add64(a0, splat64(184u64 as u64));
								v69 = lda_u64(v68, v64);
								v70 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v64, v69, a2, splat(v37 as u32));
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v64, v72);
								v74 = any(&v73);
								if v74 {
									v77 = lda_u64(v53, v73);
									v82 = bsl_r(v73, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v37))) as u32)), v40);
									v85 = lda_u32(add64(v77, cat_w(v82, R([vdupq_n_u32(0); 2]))), v73);
									v87 = bsl_r(v73, cne_r(v85, splat(1u32 as u32)), v71);
									(v90, v91) = (v87, v82);
									break 'b14;
								} else {
									(v90, v91) = (v71, v40);
									break 'b14;
								}
							}
							'b22: {
								v92 = v90;
								v93 = and_r(v64, v92);
								v94 = bic_r(v64, v93);
								v95 = bic_r(v94, v28);
								v96 = any(&v95);
								if v96 {
									'b26: {
										v99 = ceq_r(v39, splat(0u32 as u32));
										v100 = and_r(v95, v99);
										v101 = bic_r(v95, v99);
										v102 = any(&v100);
										if v102 {
											v113 = bsl_r(v100, v70, v41);
											v114 = lda_u64(v68, v100);
											v115 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v114, a2, a3, a4, splat(v37 as u32));
											v116 = bsl_w(v100, v115, v42);
											(v119, v120) = (v113, v116);
											break 'b26;
										} else {
											(v119, v120) = (v41, v42);
											break 'b26;
										}
									}
									'b35: {
										v121 = any(&v101);
										if v121 {
											v123 = bsl_r(v101, v70, v43);
											v124 = lda_u64(v68, v101);
											v125 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v101, a0, v124, a2, a3, a4, splat(v37 as u32));
											v126 = bsl_w(v101, v125, v44);
											(v129, v130) = (v123, v126);
											break 'b35;
										} else {
											(v129, v130) = (v43, v44);
											break 'b35;
										}
									}
									v132 = bsl_r(v95, add_r(v39, splat(1u32 as u32)), v39);
									(v105, v106, v107, v108, v109) = (v132, v119, v120, v129, v130);
									break 'b22;
								} else {
									(v105, v106, v107, v108, v109) = (v39, v41, v42, v43, v44);
									break 'b22;
								}
							}
							v110 = bic_r(v64, v28);
							v111 = any(&v110);
							if v111 {
								v134 = v37.wrapping_add(1u32);
								(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v110, v134, v59, v105, v91, v106, v107, v108, v109);
								continue 'l3;
							} else {
								(v47, v48, v49, v50, v51) = (v105, v106, v108, v107, v109);
								break 'b9;
							}
						} else {
							(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
							break 'b9;
						}
					} else {
						(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
						break 'b9;
					}
				}
				if v30 {
					v137 = fla((cx.fp as u64).wrapping_add(10752), 352);
					v138 = fla((cx.fp as u64).wrapping_add(22016), 352);
					ie54d516a7579ceed(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, a0, a5);
					v140 = fla((cx.fp as u64).wrapping_add(52736), 352);
					cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v29, 352);
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v29, 352);
					v143 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words2(iota(0)); stj_u32(v29, v47, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v145 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v146 = cat_w(v48, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v29, orr_r(v146, shl64(cat_w(v49, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words2(iota(0)); stj_u64(v29, v50, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words2(iota(0)); stj_u64(v29, v51, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v155 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, v137);
					(v158, v159, v160, v161, v162, v163) = (v29, v155, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v164 = any(&v158);
							if v164 {
								v170 = cne_r(v159, splat(4294967295u32 as u32));
								v171 = and_r(v158, v170);
								v172 = any(&v171);
								if v172 {
									'b34: {
										v176 = cge_r(v159, v160);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v28);
										v180 = any(&v179);
										if v180 {
											(v192, v193, v194, v195, v196, v197) = (v179, 0u32, v161, splat(if true { u32::MAX } else { 0 }), v162, v163);
											'l33: loop {
												'b42: {
													v198 = any(&v192);
													if v198 {
														v208 = add64(a0, splat64(176u64 as u64));
														v209 = lda_u64(v208, v192);
														v213 = lda_u32(add64(v209, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v192);
														v214 = bsl_r(v192, v213, v194);
														v217 = and_r(clt_r(splat(v193 as u32), v214), v195);
														v218 = and_r(v192, v217);
														v219 = any(&v218);
														if v219 {
															'b45: {
																v226 = bsl_r(v218, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v193))) as u32)), v196);
																v227 = lda_u64(v208, v218);
																v230 = lda_u32(add64(v227, cat_w(v226, R([vdupq_n_u32(0); 2]))), v218);
																v232 = ceq_r(v230, splat(3u32 as u32));
																v233 = and_r(v218, v232);
																v234 = bic_r(v218, v232);
																v235 = any(&v233);
																if v235 {
																	v238 = add64(a0, splat64(184u64 as u64));
																	v239 = lda_u64(v238, v233);
																	v240 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v239, a2, a5, v159, splat(v193 as u32));
																	v241 = lda_u64(v238, v233);
																	v242 = lda_u64(v208, v233);
																	v246 = lda_u32(add64(v242, cat_w(add_r(v226, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v233);
																	v249 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v241, a2, a5, v159, and_r(R(core::array::from_fn(|r| vshlq_u32(v246.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v251 = bsl_r(v233, eq64(v240, v249), v195);
																	v254 = v251;
																	break 'b45;
																} else {
																	v254 = v195;
																	break 'b45;
																}
															}
															'b50: {
																v255 = any(&v234);
																if v255 {
																	'b51: {
																		v257 = ceq_r(v230, splat(4u32 as u32));
																		v260 = orr_r(v257, ceq_r(v230, splat(5u32 as u32)));
																		v261 = and_r(v234, v260);
																		v262 = bic_r(v234, v260);
																		v263 = any(&v261);
																		if v263 {
																			v272 = lda_u64(add64(a0, splat64(184u64 as u64)), v261);
																			v273 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v261, a0, v272, a2, a5, v159, splat(v193 as u32));
																			v274 = lda_u64(v208, v261);
																			v278 = lda_u32(add64(v274, cat_w(add_r(v226, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v261);
																			v279 = cat_w(v278, R([vdupq_n_u32(0); 2]));
																			v283 = lda_u32(add64(v274, cat_w(add_r(v226, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v261);
																			v288 = bsl_w(v261, orr_r(v279, shl64(cat_w(v283, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v197);
																			v290 = bsl_r(v261, eq64(v273, v288), v254);
																			(v293, v294) = (v290, v288);
																			break 'b51;
																		} else {
																			(v293, v294) = (v254, v197);
																			break 'b51;
																		}
																	}
																	v295 = any(&v262);
																	if v295 {
																		v298 = ceq_r(v230, splat(1u32 as u32));
																		v299 = and_r(v262, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v304, a2, a5, v159, splat(v193 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = if182c867ab4ab335(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v306, a2, a3, a4, splat(v193 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v293);
																			(v266, v267) = (v309, v294);
																			break 'b50;
																		} else {
																			(v266, v267) = (v293, v294);
																			break 'b50;
																		}
																	} else {
																		(v266, v267) = (v293, v294);
																		break 'b50;
																	}
																} else {
																	(v266, v267) = (v254, v197);
																	break 'b50;
																}
															}
															v268 = bic_r(v218, v28);
															v269 = any(&v268);
															if v269 {
																v312 = v193.wrapping_add(1u32);
																(v192, v193, v194, v195, v196, v197) = (v268, v312, v214, v266, v226, v267);
																continue 'l33;
															} else {
																(v200, v201, v202, v203) = (v266, v214, v226, v267);
																break 'b42;
															}
														} else {
															(v200, v201, v202, v203) = (v195, v214, v196, v197);
															break 'b42;
														}
													} else {
														(v200, v201, v202, v203) = (v195, v194, v196, v197);
														break 'b42;
													}
												}
												v204 = v200;
												v205 = and_r(v179, v204);
												v206 = bsl_r(v205, v159, v160);
												(v185, v186, v187, v188) = (v206, v201, v202, v203);
												break 'b34;
											}
										} else {
											(v185, v186, v187, v188) = (v160, v161, v162, v163);
											break 'b34;
										}
									}
									v189 = bic_r(v171, v28);
									v190 = any(&v189);
									if v190 {
										v315 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v189, v137);
										(v158, v159, v160, v161, v162, v163) = (v189, v315, v185, v186, v187, v188);
										continue 'l15;
									} else {
										v166 = v185;
										break 'b25;
									}
								} else {
									v166 = v160;
									break 'b25;
								}
							} else {
								v166 = v160;
								break 'b25;
							}
						}
						v167 = bsl_r(v29, v166, splat(4294967295u32 as u32));
						v34 = v167;
						break 'b4;
					}
				} else {
					v34 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v34 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_xpasses_items_n`, called.
pub(super) unsafe fn i8dc98094199b5866(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v49: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v77: u32;
	'b3: {
		v3 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v19 = (((v13.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(20736);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v30 = (((v24.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v49 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v46 = (((v30.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v46 < v44)) {
					v53 = v44;
					break 'b6;
				} else {
					v53 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v54 = (cx.fp as u64).wrapping_add(25088);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				v56 = (cx.fp as u64).wrapping_add(54784);
				core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54 as u64)) as *const u32).read_unaligned();
				v59 = (cx.fp as u64).wrapping_add(32000);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v12);
				core::ptr::copy((v56 as u64) as *const u8, (v59 as u64) as *mut u8, 216);
				v63 = (((v59.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v64 = v58.wrapping_add(v63);
				core::ptr::copy((v20 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v66 = (((v33 as u64)) as *const u64).read_unaligned();
				v68 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v69 = v64.wrapping_mul(v68);
				v71 = (((v30.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v71 < v69)) {
					v76 = v69;
					break 'b9;
				} else {
					v76 = 0u32;
					break 'b9;
				}
			}
			v77 = v53.wrapping_add(v76);
			v49 = v77;
			break 'b3;
		}
	}
	return v49;
}

/// `packed_get`, called.
pub(super) unsafe fn i8dfd50f46527bf65(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: i64;
	let mut v25: i64;
	let mut v17: u64;
	let mut v18: i64;
	let mut v20: i64;
	let mut v22: u32;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	let mut v35: i64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: i64;
	'b3: {
		v5 = k;
		v10 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i8fe8bc346a647765(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i34db420003ca9aa4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i8fe8bc346a647765(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v17, a1);
			v20 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = v20.wrapping_add(v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = v30.wrapping_add(((v18 & (((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))))));
				v38 = (v20.wrapping_add(v18.wrapping_shr(v31 as u32)) as u64);
				v40 = v38.wrapping_shl(((v22 as u64)) as u32);
				v43 = (((v40 | ((v35 as u64)))) as i64);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wv_cell`, called.
pub(super) unsafe fn i8dfe5c023adfc9dd(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v10: i64;
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v66: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v91: bool;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: i64;
	let mut v106: R<4>;
	let mut v113: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: i64;
	let mut v136: bool;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v149: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v186: R<2>;
	let mut v188: R<4>;
	'b3: {
		v2 = k;
		v10 = 0i64;
		v11 = R([vdupq_n_u32(0); 2]);
		if ((a5 == 0u32)) {
			v37 = splat64(a2 as u64);
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v40 = lda_u64(add64(a1, splat64(16u64 as u64)), v2);
					if ((a5 == 1u32)) {
						v47 = 320u32;
						break 'b10;
					} else {
						v47 = 324u32;
						break 'b10;
					}
				}
				v50 = lda_u32(add64(v40, splat64(((v47 as u64)) as u64)), v2);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
				v37 = v51;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v56 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, splat(a4 as u32));
							v59 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v56, splat(65535u32 as u32))));
							v62 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v59), 1);
							v63 = cat_w(v62, R([vdupq_n_u32(0); 2]));
							v37 = v63;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v66 = (a3 == 0u32);
					if v66 {
						if ((a5 == 3u32)) {
							v71 = add64(a1, splat64(8u64 as u64));
							v72 = lda_u64(v71, v2);
							v73 = add64(a1, splat64(32u64 as u64));
							v74 = lda_u64(v71, v2);
							v75 = if310f83d29a7f56d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v72, v73, v74, splat(a4 as u32));
							v76 = cat_w(v75, R([vdupq_n_u32(0); 2]));
							v37 = v76;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v66 {
						if ((a5 == 4u32)) {
							v83 = add64(a1, splat64(8u64 as u64));
							v84 = lda_u64(v83, v2);
							v85 = add64(a1, splat64(32u64 as u64));
							v86 = lda_u64(v83, v2);
							v87 = ie5b0d1edacba68d5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v84, v85, v86, splat(a4 as u32));
							v88 = cat_w(v87, R([vdupq_n_u32(0); 2]));
							v37 = v88;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v91 = (a3 == 2u32);
						if v91 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						v100 = i1a6edf5be8331a26(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a1, a4);
						v102 = ceq_r(v100, splat(4294967295u32 as u32));
						v103 = bic_r(v2, v102);
						v104 = ((-1i64 as i32) as i64);
						v106 = bsl_w(v103, cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(v104 as u64));
						v37 = v106;
						break 'b3;
					} else {
						break 'b31;
					}
				}
				'b36: {
					if v91 {
						if ((a5 == 2u32)) {
							v113 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, splat(a4 as u32));
							v119 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v113, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
							v122 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v119), 1);
							v123 = cat_w(v122, R([vdupq_n_u32(0); 2]));
							v37 = v123;
							break 'b3;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				'b41: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							v131 = i1a6edf5be8331a26(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a1, a4);
							v133 = ceq_r(v131, splat(4294967295u32 as u32));
							v134 = bic_r(v2, v133);
							v135 = ((-1i64 as i32) as i64);
							v136 = any(&v134);
							if v136 {
								v141 = ida8c927eede28497(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v134, a1, v131, a4);
								v142 = bsl_w(v134, v141, splat64(v135 as u64));
								v37 = v142;
								break 'b3;
							} else {
								v37 = splat64(v135 as u64);
								break 'b3;
							}
						} else {
							break 'b41;
						}
					} else {
						break 'b41;
					}
				}
				'b48: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v149 = lda_u64(add64(a1, splat64(16u64 as u64)), v2);
							v154 = lda_u32(add64(v149, splat64(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)) as u64)), v2);
							v155 = cat_w(v154, R([vdupq_n_u32(0); 2]));
							v37 = v155;
							break 'b3;
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				'b53: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v163 = fla((cx.fp as u64).wrapping_add(1536), 8);
							{ let i = words2(iota(0)); stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v165 = i881b38c30b8f8a04(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a1, splat(a4 as u32), v163);
							v166 = v165;
							v167 = and_r(v2, v166);
							v168 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
							v169 = bic_r(v2, v167);
							v170 = any(&v169);
							if v170 {
								v179 = lda_u64(add64(a1, splat64(16u64 as u64)), v169);
								v186 = lda_u32(add64(v179, splat64((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64)) as u64)), v169);
								v188 = bsl_w(v169, cat_w(v186, R([vdupq_n_u32(0); 2])), v168);
								(v173, v174) = (v188, v11);
								break 'b53;
							} else {
								(v173, v174) = (v168, v169);
								break 'b53;
							}
						} else {
							(v173, v174) = (splat64(v10 as u64), v2);
							break 'b53;
						}
					} else {
						(v173, v174) = (splat64(v10 as u64), v2);
						break 'b53;
					}
				}
				v176 = bsl_w(v174, splat64(((a4 as i64)) as u64), v173);
				v37 = v176;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `i128_max`, called.
pub(super) unsafe fn i8e93ee3f396af2a4(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v0: R<2>;
	let mut v5: R<4>;
	let mut v6: R<4>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	v0 = k;
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a1, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = lda_u64(a1, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v7, v23);
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words2(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

