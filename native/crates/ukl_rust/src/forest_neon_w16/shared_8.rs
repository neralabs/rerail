//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w16::*;
use super::shared::*;

/// `clearBucketsBatchKernel`'s chunk of every lane.
pub(super) unsafe fn i990542909db7c1c6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v0: R<4>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v35: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v49: u32;
	let mut v63: u32;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v91: u32;
	let mut v98: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v111: R<4>;
	let mut v112: bool;
	let mut v353: u64;
	let mut v357: u32;
	let mut v241: u32;
	let mut v242: u64;
	let mut v246: u64;
	let mut v248: u64;
	let mut v250: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v257: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v121: u32;
	let mut v266: u32;
	let mut v127: u32;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v270: u16;
	let mut v271: u32;
	let mut v272: bool;
	let mut v152: u32;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v156: u16;
	let mut v157: u32;
	let mut v158: bool;
	let mut v283: R<4>;
	let mut v284: bool;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v288: u64;
	let mut v169: R<4>;
	let mut v170: bool;
	let mut v295: u64;
	let mut v298: u64;
	let mut v299: u32;
	let mut v174: u64;
	let mut v306: u64;
	let mut v181: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v276: u32;
	let mut v309: u32;
	let mut v192: u64;
	let mut v312: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v326: u32;
	let mut v321: R<4>;
	let mut v322: bool;
	let mut v162: u32;
	let mut v195: u32;
	let mut v328: R<4>;
	let mut v330: R<4>;
	let mut v331: bool;
	let mut v198: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v212: u32;
	let mut v207: R<4>;
	let mut v208: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v217: bool;
	let mut v339: u32;
	let mut v225: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 4]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v26 = (((v1 as u64)) as *const u32).read_unaligned();
		v28 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v30 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v33 = (v10 != 0);
		if v33 {
			v35 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v39 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v35 >= v39)) {
				return;
			} else {
				v44 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v49 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v44 >= v49)) {
					return;
				} else {
					v53 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v58 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v53 >= v58)) {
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
	'b12: {
		v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v64 = iota(cx.lid0);
		v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v33 {
			v71 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v72 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v73 = v71.wrapping_mul(v72);
			v77 = v73;
			break 'b12;
		} else {
			v75 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v77 = v75;
			break 'b12;
		}
	}
	v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v78 >= v26)) {
		return;
	} else {
		v82 = (v78 as u64);
		v83 = v82.wrapping_mul(28u64);
		v84 = v3.wrapping_add(v83);
		v86 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v86 != 0u32)) {
			return;
		} else {
			v91 = (((v84.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v91 == 0u32)) {
				return;
			} else {
				if ((v63 >= v32)) {
					return;
				} else {
					'b23: {
						v98 = (v65 == 0u32);
						if v98 {
							v100 = (v63 == 0u32);
							v103 = v100;
							break 'b23;
						} else {
							v103 = v98;
							break 'b23;
						}
					}
					'b26: {
						if v103 {
							v105 = ceq_r(v64, splat(0u32 as u32));
							v108 = v105;
							break 'b26;
						} else {
							v108 = splat(if v103 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					v109 = v108;
					v110 = any(&v109);
					v111 = bic_r(v0, v109);
					v112 = any(&v111);
					if v112 {
						'b33: {
							if v110 {
								(((v9.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v121 = (((v5.wrapping_add(v82.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							return;
						} else {
							v127 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v128 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v128 as u64) as *mut u8, 0, 8);
							(((v128 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v132 = (fp as u64).wrapping_add(13316);
							(((v132 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v134 = (fp as u64).wrapping_add(13320);
							(((v134 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v136 = v78.wrapping_mul(v30);
							v140 = v6.wrapping_add((((v136.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v141 = (v136 as u64);
							v143 = v7.wrapping_add(v141.wrapping_mul(12u64));
							v147 = v8.wrapping_add((((v136.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v149 = v4.wrapping_add(v141.wrapping_mul(2u64));
							if ((v65 < v121)) {
								v152 = v65;
								'l43: loop {
									'b49: {
										v156 = (((v149.wrapping_add((((v152 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v157 = (v156 as u32);
										v158 = (v63 == 0u32);
										if v158 {
											v165 = ceq_r(v64, splat(0u32 as u32));
											v168 = v165;
											break 'b49;
										} else {
											v168 = splat(if v158 { u32::MAX } else { 0 });
											break 'b49;
										}
									}
									'b55: {
										v169 = v168;
										v170 = any(&v169);
										if v170 {
											v174 = v143.wrapping_add((((v156 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v128 as u64) as *const u8, (v174 as u64) as *mut u8, 12);
											break 'b55;
										} else {
											break 'b55;
										}
									}
									'b65: {
										v181 = v147.wrapping_add((((v157.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v184 = v181.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v185 = (((v184 as u64)) as *const u32).read_unaligned();
										if ((v185 == 0u32)) {
											break 'b65;
										} else {
											'b74: {
												v192 = v140.wrapping_add((((v157.wrapping_mul(v127) as u64)).wrapping_mul(12u64)));
												if ((v185 != 0u32)) {
													v195 = v185;
													'l73: loop {
														v198 = (((v195 & 0u32.wrapping_sub(v195))).leading_zeros() as u32);
														v199 = 31u32.wrapping_sub(v198);
														v201 = (v195 & v195.wrapping_sub(1u32));
														v204 = v63.wrapping_mul(32u32).wrapping_add(v199).wrapping_mul(32u32);
														v212 = 0u32;
														'l77: loop {
															'b85: {
																v214 = add_r(splat(v204.wrapping_add(v212) as u32), v64);
																v216 = clt_r(v214, splat(v127 as u32));
																v217 = any(&v216);
																if v217 {
																	cpy(at(0u64.wrapping_add((v192 as u64)), v214, 12), [(v128 as u64); 16], &v216, 12);
																	break 'b85;
																} else {
																	break 'b85;
																}
															}
															v225 = v212.wrapping_add(16u32);
															if ((v225 < 32u32)) {
																v212 = v225;
																continue 'l77;
															} else {
																if ((v201 != 0u32)) {
																	v195 = v201;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															}
														}
													}
												} else {
													break 'b74;
												}
											}
											v207 = ceq_r(v64, splat(0u32 as u32));
											v208 = any(&v207);
											if v208 {
												(((v184 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b65;
											} else {
												break 'b65;
											}
										}
									}
									v162 = v152.wrapping_add(v77);
									if ((v162 < v121)) {
										v152 = v162;
										continue 'l43;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					} else {
						v353 = v82.wrapping_mul(4u64);
						(((v9.wrapping_add(v353) as u64)) as *mut u32).write_unaligned(0u32);
						v357 = (((v5.wrapping_add(v353) as u64)) as *const u32).read_unaligned();
						if ((v357 == 0u32)) {
							return;
						} else {
							v241 = (((v2.wrapping_add(v83).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v242 = (fp as u64).wrapping_add(13312);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 12);
							core::ptr::write_bytes((v242 as u64) as *mut u8, 0, 8);
							(((v242 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v246 = (fp as u64).wrapping_add(13316);
							(((v246 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v248 = (fp as u64).wrapping_add(13320);
							(((v248 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v250 = v78.wrapping_mul(v30);
							v254 = v6.wrapping_add((((v250.wrapping_mul(v28) as u64)).wrapping_mul(12u64)));
							v255 = (v250 as u64);
							v257 = v7.wrapping_add(v255.wrapping_mul(12u64));
							v261 = v8.wrapping_add((((v250.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
							v263 = v4.wrapping_add(v255.wrapping_mul(2u64));
							if ((v65 < v357)) {
								v266 = v65;
								'l38: loop {
									'b44: {
										v270 = (((v263.wrapping_add((((v266 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
										v271 = (v270 as u32);
										v272 = (v63 == 0u32);
										if v272 {
											v279 = ceq_r(v64, splat(0u32 as u32));
											v282 = v279;
											break 'b44;
										} else {
											v282 = splat(if v272 { u32::MAX } else { 0 });
											break 'b44;
										}
									}
									'b50: {
										v283 = v282;
										v284 = any(&v283);
										if v284 {
											v288 = v257.wrapping_add((((v270 as u64)).wrapping_mul(12u64)));
											core::ptr::copy((v242 as u64) as *const u8, (v288 as u64) as *mut u8, 12);
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b56: {
										v295 = v261.wrapping_add((((v271.wrapping_mul(v32) as u64)).wrapping_mul(4u64)));
										v298 = v295.wrapping_add((((v63 as u64)).wrapping_mul(4u64)));
										v299 = (((v298 as u64)) as *const u32).read_unaligned();
										if ((v299 == 0u32)) {
											break 'b56;
										} else {
											'b64: {
												v306 = v254.wrapping_add((((v271.wrapping_mul(v241) as u64)).wrapping_mul(12u64)));
												if ((v299 != 0u32)) {
													v309 = v299;
													'l63: loop {
														v312 = (((v309 & 0u32.wrapping_sub(v309))).leading_zeros() as u32);
														v313 = 31u32.wrapping_sub(v312);
														v315 = (v309 & v309.wrapping_sub(1u32));
														v318 = v63.wrapping_mul(32u32).wrapping_add(v313).wrapping_mul(32u32);
														v326 = 0u32;
														'l68: loop {
															'b80: {
																v328 = add_r(splat(v318.wrapping_add(v326) as u32), v64);
																v330 = clt_r(v328, splat(v241 as u32));
																v331 = any(&v330);
																if v331 {
																	cpy(at(0u64.wrapping_add((v306 as u64)), v328, 12), [(v242 as u64); 16], &v330, 12);
																	break 'b80;
																} else {
																	break 'b80;
																}
															}
															v339 = v326.wrapping_add(16u32);
															if ((v339 < 32u32)) {
																v326 = v339;
																continue 'l68;
															} else {
																if ((v315 != 0u32)) {
																	v309 = v315;
																	continue 'l63;
																} else {
																	break 'b64;
																}
															}
														}
													}
												} else {
													break 'b64;
												}
											}
											v321 = ceq_r(v64, splat(0u32 as u32));
											v322 = any(&v321);
											if v322 {
												(((v298 as u64)) as *mut u32).write_unaligned(0u32);
												break 'b56;
											} else {
												break 'b56;
											}
										}
									}
									v276 = v266.wrapping_add(v77);
									if ((v276 < v357)) {
										v266 = v276;
										continue 'l38;
									} else {
										return;
									}
								}
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn i9a8a323ceb6ce8f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a0_4: uint32x4_t, a0_5: uint32x4_t, a0_6: uint32x4_t, a0_7: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1, k_2, k_3]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3, a0_4, a0_5, a0_6, a0_7]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<4>;
	let mut v11: u16;
	let mut v12: u64;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v79: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v97: R<4>;
	'b5: {
		v1 = k;
		v11 = 0u16;
		v12 = (l64(a0)[first(&v1) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v19 = mul_r(a1, a2);
				v20 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v19.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
				v22 = and_r(and_r(v19, splat(31)), splat(0xffff));
				v23 = a1;
				v28 = { let (_a, _b) = (v23, and_r(sub_r(splat((32i64 as i32) as u32), v22), splat(0xffff))); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
				v29 = and_r(v28, splat(0xffff));
				v32 = and_r(sub_r(v23, v29), splat(0xffff));
				v35 = ceq_r(v32, splat((0i64 as i32) as u32));
				v36 = and_r(v1, v35);
				v37 = bic_r(v1, v35);
				v38 = any(&v36);
				if v38 {
					v47 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v36);
					v48 = v29;
					v50 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v47.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
					v52 = cge_r(v48, splat(32u32 as u32));
					v53 = bic_r(v36, v52);
					v58 = and_r(and_r(v50, bsl_r(v53, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v48.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
					v61 = v58;
					break 'b6;
				} else {
					v61 = splat(v11 as u32);
					break 'b6;
				}
			}
			v62 = any(&v37);
			if v62 {
				v67 = lda_u32(add64(a0, mul64(cat_w(v20, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v37);
				v68 = v29;
				v70 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
				v72 = cge_r(v68, splat(32u32 as u32));
				v73 = bic_r(v37, v72);
				v79 = and_r(and_r(v70, bsl_r(v73, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
				v84 = lda_u32(add64(a0, mul64(cat_w(add_r(v20, splat(1u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v37);
				v85 = v32;
				v86 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v84.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
				v88 = cge_r(v85, splat(32u32 as u32));
				v89 = bic_r(v37, v88);
				v97 = bsl_r(v37, and_r(orr_r(v79, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v86, bsl_r(v89, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v85.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v68.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v61);
				v42 = v97;
				break 'b5;
			} else {
				v42 = v61;
				break 'b5;
			}
		} else {
			v40 = idf4586624a147342(cx, fp.wrapping_add(0), v1[0], v1[1], v1[2], v1[3], v12, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3]);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `rootWeightsBatchKernel`'s chunk of some lanes: its next region.
pub(super) unsafe fn i9ca68b1ecc70ea91(cx: Cx, k: R<4>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ie67f5f71cb42a8cd(cx, k, st),
		1 => i8319a3b93c9eb26c(cx, k, st),
		_ => 4294967295,
	}
}

/// `extract16BitRange32`, called.
#[inline]
pub(super) unsafe extern "C" fn i9dba7304ac74db9f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, k_2: uint32x4_t, k_3: uint32x4_t, a0: u64, a1: u16, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1, k_2, k_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<4>;
	let mut v11: u16;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v17: i32;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v48: R<4>;
	let mut v51: R<4>;
	let mut v52: bool;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	'b3: {
		v1 = k;
		v11 = 0u16;
		v13 = mul_r(splat(((a1 as u32)) as u32), a2);
		v14 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v13.0[r], vdupq_n_s32(-5)); r += 1; } R(_o) };
		v16 = and_r(and_r(v13, splat(31)), splat(0xffff));
		v17 = (a1 as i32);
		v22 = { let (_a, _b) = (splat(v17 as u32), and_r(sub_r(splat((32i64 as i32) as u32), v16), splat(0xffff))); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
		v23 = and_r(v22, splat(0xffff));
		v26 = and_r(sub_r(splat(v17 as u32), v23), splat(0xffff));
		v29 = ceq_r(v26, splat((0i64 as i32) as u32));
		v30 = and_r(v1, v29);
		v31 = bic_r(v1, v29);
		v32 = any(&v30);
		if v32 {
			v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v14), 4);
			v38 = v23;
			v40 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v37.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v42 = cge_r(v38, splat(32u32 as u32));
			v43 = bic_r(v30, v42);
			v48 = and_r(and_r(v40, bsl_r(v43, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v38.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v11 as u32);
			break 'b3;
		}
	}
	'b6: {
		v52 = any(&v31);
		if v52 {
			v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v14), 4);
			v58 = v23;
			v60 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v16.0[r], vdupq_n_u32(31))))); r += 1; } R(_o) };
			v62 = cge_r(v58, splat(32u32 as u32));
			v63 = bic_r(v31, v62);
			v69 = and_r(and_r(v60, bsl_r(v63, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))), splat(0xffff));
			v70 = add_r(v14, splat(1u32 as u32));
			v74 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v31, v70), 4);
			v75 = v26;
			v76 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))); r += 1; } R(_o) };
			v78 = cge_r(v75, splat(32u32 as u32));
			v79 = bic_r(v31, v78);
			v87 = bsl_r(v31, and_r(orr_r(v69, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v76, bsl_r(v79, sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v75.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(4294967295u32 as u32))).0[r], vreinterpretq_s32_u32(vandq_u32(v58.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), splat(0xffff)), v51);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v51;
			break 'b6;
		}
	}
	return v90;
}

/// `bestSplitAndAssignBatchKernel`'s chunk of every lane.
pub(super) unsafe fn iaa27a87c10f9a000(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v8: R<4>;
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
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v106: u32;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v96: u32;
	let mut v101: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v122: u32;
	let mut v128: R<4>;
	let mut v129: bool;
	let mut v132: bool;
	let mut v145: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v146: u16;
	let mut v147: u32;
	let mut v152: R<4>;
	let mut v153: bool;
	let mut v156: u16;
	let mut v158: u16;
	let mut v159: u32;
	let mut v163: u64;
	let mut v164: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: bool;
	let mut v191: u32;
	let mut v194: u64;
	let mut v195: i32;
	let mut v196: bool;
	let mut v203: R<4>;
	let mut v206: R<8>;
	let mut v209: R<8>;
	let mut v216: u64;
	let mut v219: u16;
	let mut v220: R<4>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v224: u32;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v225: i32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v232: bool;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v569: u32;
	let mut v258: R<4>;
	let mut v256: R<4>;
	let mut v575: u32;
	let mut v259: f32;
	let mut v260: i16;
	let mut v261: R<8>;
	let mut v265: R<8>;
	let mut v267: R<8>;
	let mut v269: R<8>;
	let mut v273: R<8>;
	let mut v275: R<8>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: bool;
	let mut v530: R<4>;
	let mut v531: u32;
	let mut v532: u32;
	let mut v533: u32;
	let mut v537: R<4>;
	let mut v524: u32;
	let mut v577: u32;
	let mut v580: u32;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<4>;
	let mut v287: R<4>;
	let mut v540: R<4>;
	let mut v541: R<4>;
	let mut v542: bool;
	let mut v526: u16;
	let mut v587: u32;
	let mut v585: u32;
	let mut v581: u32;
	let mut v318: u32;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v548: R<8>;
	let mut v551: u32;
	let mut v552: R<4>;
	let mut v545: u32;
	let mut v588: u32;
	let mut v590: bool;
	let mut v289: u32;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v359: bool;
	let mut v559: bool;
	let mut v598: bool;
	let mut v593: u32;
	let mut v595: u32;
	let mut v596: bool;
	let mut v296: R<8>;
	let mut v299: R<8>;
	let mut v301: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: bool;
	let mut v363: R<4>;
	let mut v366: R<4>;
	let mut v599: bool;
	let mut v324: u32;
	let mut v342: R<8>;
	let mut v346: R<8>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v372: R<4>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: bool;
	let mut v381: R<4>;
	let mut v611: u64;
	let mut v402: R<4>;
	let mut v383: R<4>;
	let mut v384: u32;
	let mut v385: R<4>;
	let mut v386: R<4>;
	let mut v454: R<8>;
	let mut v468: R<8>;
	let mut v471: R<8>;
	let mut v474: R<4>;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v489: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v494: R<4>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v622: u32;
	let mut v392: u32;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: bool;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v424: R<4>;
	let mut v427: R<8>;
	let mut v428: R<4>;
	let mut v431: R<8>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: bool;
	let mut v625: i16;
	let mut v626: u32;
	let mut v627: u32;
	let mut v643: u32;
	let mut v644: u32;
	let mut v409: u32;
	let mut v434: u32;
	let mut v513: R<4>;
	let mut v514: R<4>;
	let mut v515: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v521: R<4>;
	let mut v629: i32;
	let mut v634: R<4>;
	let mut v635: R<8>;
	let mut v637: R<8>;
	let mut v638: R<4>;
	let mut v640: R<4>;
	let mut v641: bool;
	let mut v645: R<4>;
	let mut v866: R<4>;
	let mut v867: R<4>;
	let mut v922: u64;
	let mut v436: u64;
	let mut v437: R<8>;
	let mut v439: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v654: R<4>;
	let mut v655: R<4>;
	let mut v868: bool;
	let mut v928: u32;
	let mut v926: u32;
	let mut v444: u32;
	let mut v668: R<4>;
	let mut v669: R<4>;
	let mut v670: R<4>;
	let mut v671: R<4>;
	let mut v672: bool;
	let mut v675: R<8>;
	let mut v677: R<4>;
	let mut v678: R<8>;
	let mut v681: R<8>;
	let mut v685: R<4>;
	let mut v686: R<4>;
	let mut v687: R<4>;
	let mut v688: R<4>;
	let mut v689: R<4>;
	let mut v690: R<4>;
	let mut v691: R<4>;
	let mut v692: R<8>;
	let mut v693: R<4>;
	let mut v695: R<4>;
	let mut v696: R<4>;
	let mut v697: R<4>;
	let mut v698: R<4>;
	let mut v699: R<4>;
	let mut v700: R<4>;
	let mut v701: R<4>;
	let mut v702: R<8>;
	let mut v703: R<4>;
	let mut v708: R<4>;
	let mut v709: R<4>;
	let mut v710: R<4>;
	let mut v711: R<4>;
	let mut v712: bool;
	let mut v656: u32;
	let mut v658: R<4>;
	let mut v659: u32;
	let mut v660: u32;
	let mut v661: u32;
	let mut v665: R<4>;
	let mut v666: bool;
	let mut v874: R<4>;
	let mut v875: R<4>;
	let mut v876: bool;
	let mut v748: u32;
	let mut v749: R<4>;
	let mut v751: R<4>;
	let mut v752: R<4>;
	let mut v753: R<4>;
	let mut v755: R<8>;
	let mut v757: R<4>;
	let mut v758: R<4>;
	let mut v761: R<4>;
	let mut v762: R<8>;
	let mut v763: R<4>;
	let mut v767: R<4>;
	let mut v769: R<4>;
	let mut v770: R<4>;
	let mut v771: R<4>;
	let mut v772: bool;
	let mut v882: R<4>;
	let mut v883: R<8>;
	let mut v871: u32;
	let mut v894: R<4>;
	let mut v895: R<4>;
	let mut v939: R<4>;
	let mut v941: R<4>;
	let mut v943: R<4>;
	let mut v945: R<4>;
	let mut v720: R<4>;
	let mut v721: R<4>;
	let mut v722: R<4>;
	let mut v729: bool;
	let mut v785: R<8>;
	let mut v775: u32;
	let mut v776: u32;
	let mut v779: i16;
	let mut v891: R<4>;
	let mut v896: bool;
	let mut v732: R<4>;
	let mut v734: R<4>;
	let mut v735: R<8>;
	let mut v736: R<4>;
	let mut v737: R<8>;
	let mut v738: R<4>;
	let mut v739: R<4>;
	let mut v741: R<4>;
	let mut v742: R<4>;
	let mut v743: R<4>;
	let mut v745: R<4>;
	let mut v794: bool;
	let mut v899: R<4>;
	let mut v900: R<4>;
	let mut v901: bool;
	let mut v797: R<8>;
	let mut v904: R<4>;
	let mut v803: R<4>;
	let mut v804: R<4>;
	let mut v805: R<4>;
	let mut v806: bool;
	let mut v911: R<4>;
	let mut v809: R<8>;
	let mut v814: bool;
	let mut v822: R<4>;
	let mut v825: R<8>;
	let mut v826: R<4>;
	let mut v828: R<4>;
	let mut v829: R<4>;
	let mut v830: u32;
	let mut v831: R<4>;
	let mut v834: R<4>;
	let mut v839: R<8>;
	let mut v840: R<4>;
	let mut v843: R<8>;
	let mut v848: R<8>;
	let mut v850: R<4>;
	let mut v853: R<8>;
	let mut v854: R<4>;
	let mut v858: R<4>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 4]);
		v9 = (*cx.argv.add(0) as u64);
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u32).read_unaligned();
		v38 = R([vdupq_n_u32(0); 4]);
		v39 = (cx.tg as u64).wrapping_add(32);
		v61 = (((v9 as u64)) as *const u32).read_unaligned();
		v63 = (((v9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v9.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v9.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v71 = (((v9.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v73 = (((v9.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v75 = (((v9.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v30 != 0)) {
			v78 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v82 = (((v30.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v78 >= v82)) {
				return;
			} else {
				v87 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v92 = (((v30.wrapping_add((((v31.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v87 >= v92)) {
					return;
				} else {
					v96 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v101 = (((v30.wrapping_add((((v31.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v96 >= v101)) {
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
	v106 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v107 = iota(cx.lid0);
	v108 = and_r(v107, splat(0xffff));
	if ((v106 >= v61)) {
		return;
	} else {
		'b16: {
			v112 = (v106 as u64);
			v113 = v112.wrapping_mul(28u64);
			v114 = v10.wrapping_add(v113);
			v115 = v13.wrapping_add(v113);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v118 = (((v116 as u16)) as u32);
			if ((v118 != 0u32)) {
				v122 = (((v115.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v122 != 0u32)) {
					v128 = ceq_r(v108, splat(0u32 as u32));
					v129 = any(&v128);
					if v129 {
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b21: {
			v132 = (v118 == 0u32);
			if v132 {
				v145 = 1u32;
				break 'b21;
			} else {
				v141 = (((v115.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v141 as u16)) as u32);
				v145 = v143;
				break 'b21;
			}
		}
		v146 = (v145 as u16);
		v147 = (v146 as u32);
		if ((v147 == 0u32)) {
			v152 = ceq_r(v108, splat(0u32 as u32));
			v153 = any(&v152);
			if v153 {
				(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
				return;
			} else {
				return;
			}
		} else {
			'b30: {
				v156 = (((v114.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
				v158 = (((v114.wrapping_add(10u64) as u64)) as *const u16).read_unaligned();
				v159 = v106.wrapping_mul(v71);
				v163 = v14.wrapping_add((((v159.wrapping_mul(v67) as u64)).wrapping_mul(32u64)));
				v164 = (v159 as u64);
				v166 = v16.wrapping_add(v164.wrapping_mul(4u64));
				v168 = v21.wrapping_add(v164.wrapping_mul(8u64));
				v169 = v22.wrapping_add(v164);
				v173 = v23.wrapping_add((((v106.wrapping_mul(256u32) as u64)).wrapping_mul(2u64)));
				v174 = v164.wrapping_mul(2u64);
				v175 = v24.wrapping_add(v174);
				v176 = v25.wrapping_add(v174);
				v177 = v108;
				v179 = ceq_r(v177, splat(0u32 as u32));
				v180 = any(&v179);
				if v180 {
					'b31: {
						if v132 {
							(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(0u32);
							break 'b31;
						} else {
							break 'b31;
						}
					}
					v203 = { let b = bits(&v179); let x = (v147 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(0u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					(((v39.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned((words4(v203)[last(&v179)] as u32));
					v206 = fla((fp as u64).wrapping_add(27648), 8);
					zrob((fp as u64).wrapping_add(27648), &v179, 8);
					{ let i = words4(iota(0)); stj_u32(v179, v203, |j| (((fp as u64).wrapping_add(27648)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v209 = fla((fp as u64).wrapping_add(27652), 8);
					{ let i = words4(iota(0)); stj_u32(v179, splat(v147 as u32), |j| (((fp as u64).wrapping_add(27652)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v216 = v20.wrapping_add((((v63.wrapping_add(v106).wrapping_mul(v65).wrapping_add(v118) as u64)).wrapping_mul(8u64)));
					{ let f = at((fp as u64).wrapping_add(27648), iota(0), 8); core::ptr::copy(f[first(&v179) & 15] as *const u8, (v216 as u64) as *mut u8, 8); }
					break 'b30;
				} else {
					break 'b30;
				}
			}
			'b35: {
				v191 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v194 = v17.wrapping_add((((v191 as u64)).wrapping_mul(40u64)));
				v195 = (v146 as i32);
				v196 = ((0i64 as i32) < v195);
				if v196 {
					(v219, v220, v221, v222, v223, v224) = (0u16, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), 0u32);
					'l34: loop {
						'b42: {
							v225 = (v219 as i32);
							v228 = and_r(add_r(splat(v225 as u32), v108), splat(0xffff));
							v229 = v228;
							v231 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v229.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])); r += 1; } R(_o) });
							v232 = any(&v231);
							if v232 {
								'b45: {
									if v132 {
										v258 = splat(1u32 as u32);
										break 'b45;
									} else {
										v256 = ld_u32((0u64.wrapping_add((v166 as u64))) as *const u8, ix_on(v231, v228), 4);
										v258 = v256;
										break 'b45;
									}
								}
								'b61: {
									v259 = f32::from_bits(2139095040u32 as u32);
									v260 = ((-1i64 as i32) as i16);
									v261 = fla((fp as u64).wrapping_add(31232), 12);
									zrob((fp as u64).wrapping_add(31232), &v231, 12);
									zro(at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 8);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v265 = fla((fp as u64).wrapping_add(31236), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31236)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v267 = fla((fp as u64).wrapping_add(31240), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31240)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v269 = fla((fp as u64).wrapping_add(31744), 12);
									zrob((fp as u64).wrapping_add(31744), &v231, 12);
									zro(at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 8);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31744)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v273 = fla((fp as u64).wrapping_add(31748), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31748)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v275 = fla((fp as u64).wrapping_add(31752), 12);
									{ let i = words4(iota(0)); stj_u32(v231, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(31752)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
									v278 = cne_r(v258, splat(0u32 as u32));
									v279 = and_r(v231, v278);
									v280 = any(&v279);
									if v280 {
										'b70: {
											if v280 {
												v318 = (v156 as u32);
												if ((0u32 < v318)) {
													(v289, v290, v291) = (0u32, splat(v259.to_bits()), splat((-1i64 as i32) as u32));
													'l76: loop {
														v296 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
														v299 = add64(v296, splat64((((v289 as u64)).wrapping_mul(32u64)) as u64));
														v301 = lda_i16(add64(v299, splat64(6u64 as u64)), v279);
														v304 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v301.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
														v305 = and_r(v279, v304);
														v306 = bic_r(v279, v305);
														v307 = lda_u32(v299, v306);
														v309 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfcmpltq_f32_bits(v307.0[r], v290.0[r]); r += 1; } R(_o) });
														v310 = and_r(v306, v309);
														v311 = bsl_r(v310, v307, v290);
														v313 = bsl_r(v310, splat(((v289 as i32)) as u32), v291);
														if v280 {
															v324 = v289.wrapping_add(1u32);
															if v280 {
																if ((v324 < v318)) {
																	(v289, v290, v291) = (v324, v311, v313);
																	continue 'l76;
																} else {
																	(v315, v316) = (v313, v311);
																	break 'b70;
																}
															} else {
																(v315, v316) = (v313, v311);
																break 'b70;
															}
														} else {
															(v315, v316) = (v313, v311);
															break 'b70;
														}
													}
												} else {
													(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
													break 'b70;
												}
											} else {
												(v315, v316) = (splat((-1i64 as i32) as u32), splat(v259.to_bits()));
												break 'b70;
											}
										}
										if v280 {
											v333 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v315.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v334 = and_r(v279, v333);
											v335 = any(&v334);
											if v335 {
												v342 = add64(splat64(v163 as u64), mul64(sx64(mul_r(v229, splat(((v156 as i32)) as u32))), splat64(32u64 as u64)));
												v346 = add64(v342, mul64(cat_w(v315, R([vdupq_n_u32(0); 4])), splat64(32u64 as u64)));
												v348 = lda_i16(add64(v346, splat64(4u64 as u64)), v334);
												v349 = bsl_r(v334, v348, splat(v260 as i32 as u32));
												v351 = lda_i16(add64(v346, splat64(6u64 as u64)), v334);
												v352 = bsl_r(v334, v351, splat(v260 as i32 as u32));
												cpy(at((fp as u64).wrapping_add(31232), iota(0), 12), l64(add64(v346, splat64(8u64 as u64))), &v334, 12);
												cpy(at((fp as u64).wrapping_add(31744), iota(0), 12), l64(add64(v346, splat64(20u64 as u64))), &v334, 12);
												(v284, v285, v286, v287) = (v315, v349, v316, v352);
												break 'b61;
											} else {
												(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
												break 'b61;
											}
										} else {
											(v284, v285, v286, v287) = (v315, splat(v260 as i32 as u32), v316, splat(v260 as i32 as u32));
											break 'b61;
										}
									} else {
										(v284, v285, v286, v287) = (splat((-1i64 as i32) as u32), splat(v260 as i32 as u32), splat(v259.to_bits()), splat(v260 as i32 as u32));
										break 'b61;
									}
								}
								if v232 {
									'b88: {
										v359 = (v75 != 0u32);
										if v359 {
											v363 = bsl_r(v231, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v284.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v359 { u32::MAX } else { 0 }));
											v366 = v363;
											break 'b88;
										} else {
											v366 = splat(if v359 { u32::MAX } else { 0 });
											break 'b88;
										}
									}
									'b103: {
										v367 = v366;
										v368 = and_r(v231, v367);
										v372 = lda_u32(add64(splat64(v12 as u64), mul64(sx64(v285), splat64(4u64 as u64))), v368);
										v375 = and_r(v366, ceq_r(v372, splat(2u32 as u32)));
										v376 = and_r(v231, v375);
										v377 = any(&v376);
										if v377 {
											'b107: {
												if v377 {
													if ((0u32 < v69)) {
														(v383, v384, v385, v386) = (v376, 0u32, splat(0u32 as u32), v38);
														'l112: loop {
															v392 = (((base_on(&v383, (v11.wrapping_add((((v106.wrapping_mul(v69).wrapping_add(v384) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v395 = ceq_r(splat(v392 as u32), v284);
															v396 = and_r(v383, v395);
															v397 = bsl_r(v396, splat(v384 as u32), v385);
															v398 = orr_r(v386, v396);
															v399 = bic_r(v383, v398);
															v400 = any(&v399);
															if v400 {
																v409 = v384.wrapping_add(1u32);
																if v400 {
																	if ((v409 < v69)) {
																		(v383, v384, v385, v386) = (v399, v409, v397, v398);
																		continue 'l112;
																	} else {
																		v402 = v397;
																		break 'b107;
																	}
																} else {
																	v402 = v397;
																	break 'b107;
																}
															} else {
																v402 = v397;
																break 'b107;
															}
														}
													} else {
														v402 = splat(0u32 as u32);
														break 'b107;
													}
												} else {
													v402 = splat(0u32 as u32);
													break 'b107;
												}
											}
											if v377 {
												v418 = { let b = bits(&v376); let x = 1u32; let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v28.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
												v419 = bsl_r(v376, v418, splat(4294967295u32 as u32));
												v424 = mul_r(add_r(mul_r(add_r(splat(v159 as u32), v228), splat(v69 as u32)), v402), splat(16u32 as u32));
												v427 = add64(splat64(v15 as u64), mul64(cat_w(v424, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v428 = mul_r(v419, splat(16u32 as u32));
												v431 = add64(splat64(v18 as u64), mul64(cat_w(v428, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												if v377 {
													v434 = 0u32;
													'l132: loop {
														v436 = ((v434 as u64)).wrapping_mul(4u64);
														v437 = add64(v431, splat64(v436 as u64));
														v439 = ld_u32((0u64.wrapping_add((v15 as u64)).wrapping_add((v436 as u64))) as *const u8, ix_on(v376, v424), 4);
														{ let i = words4(v428); stj_u32(v376, v439, |j| ((0u64.wrapping_add((v18 as u64)).wrapping_add((v436 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														if v377 {
															v444 = v434.wrapping_add(1u32);
															if v377 {
																if ((v444 < 16u32)) {
																	v434 = v444;
																	continue 'l132;
																} else {
																	v381 = v419;
																	break 'b103;
																}
															} else {
																v381 = v419;
																break 'b103;
															}
														} else {
															v381 = v419;
															break 'b103;
														}
													}
												} else {
													v381 = v419;
													break 'b103;
												}
											} else {
												v381 = splat(4294967295u32 as u32);
												break 'b103;
											}
										} else {
											v381 = splat(4294967295u32 as u32);
											break 'b103;
										}
									}
									if v232 {
										v454 = add64(splat64(v194 as u64), mul64(cat_w(v228, R([vdupq_n_u32(0); 4])), splat64(40u64 as u64)));
										{ let i = words4(v228); stj_u32(v231, v286, |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u16(v231, v285, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u16(v231, v287, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(6u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v228, 40), at((fp as u64).wrapping_add(31232), iota(0), 12), &v231, 12);
										cpy(at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v228, 40), at((fp as u64).wrapping_add(31744), iota(0), 12), &v231, 12);
										{ let i = words4(v228); stj_u32(v231, v258, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										{ let i = words4(v228); stj_u32(v231, v381, |j| ((0u64.wrapping_add((v194 as u64)).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
										v468 = fla((fp as u64).wrapping_add(34048), 4);
										zrob((fp as u64).wrapping_add(34048), &v231, 4);
										{ let i = words4(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34048)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v471 = fla((fp as u64).wrapping_add(34050), 4);
										{ let i = words4(iota(0)); stj_u16(v231, splat(v260 as i32 as u32), |j| (((fp as u64).wrapping_add(34050)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v474 = add_r(splat(v191 as u32), v228);
										cpy(at(0u64.wrapping_add((v19 as u64)), v474, 4), at((fp as u64).wrapping_add(34048), iota(0), 4), &v231, 4);
										v480 = ceq_r(v285, splat((-1i64 as i32) as u32));
										v481 = v480;
										v482 = bic_r(v231, v481);
										v483 = ld_u32(((fp as u64).wrapping_add(31232)) as *const u8, iota(0), 12);
										v484 = ceq_r(v483, splat((0i64 as i32) as u32));
										v485 = v484;
										v486 = bic_r(v482, v485);
										v487 = ld_u32(((fp as u64).wrapping_add(31236)) as *const u8, iota(0), 12);
										v489 = orr_r(v484, ceq_r(v487, splat((0i64 as i32) as u32)));
										v490 = v489;
										v491 = and_r(v482, v490);
										v492 = ld_u32(((fp as u64).wrapping_add(31744)) as *const u8, iota(0), 12);
										v493 = ceq_r(v492, splat((0i64 as i32) as u32));
										v494 = v493;
										v495 = bic_r(v491, v494);
										v496 = ld_u32(((fp as u64).wrapping_add(31748)) as *const u8, iota(0), 12);
										v500 = orr_r(v480, and_r(v489, orr_r(v493, ceq_r(v496, splat((0i64 as i32) as u32)))));
										v501 = bsl_r(v231, v500, splat(if false { u32::MAX } else { 0 }));
										if ((v225 == (0i64 as i32))) {
											v505 = bsl_r(v231, v258, v220);
											v506 = bsl_r(v231, v500, v221);
											v508 = ceq_r(v501, R([vdupq_n_u32(0); 4]));
											v509 = and_r(v231, v508);
											v510 = any(&v509);
											if v510 {
												v513 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v514 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v515 = { let (_a, _b) = (v513, v514); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
												v517 = bsl_r(v509, v515, v222);
												v518 = ld_u32(((fp as u64).wrapping_add(31240)) as *const u8, iota(0), 12);
												v519 = ld_u32(((fp as u64).wrapping_add(31752)) as *const u8, iota(0), 12);
												v521 = bsl_r(v509, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v518.0[r]), vreinterpretq_s32_u32(v519.0[r])); r += 1; } R(_o) }), v223);
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v517, v521);
												break 'b42;
											} else {
												(v245, v246, v247, v248, v249) = (v501, v505, v506, v222, v223);
												break 'b42;
											}
										} else {
											(v245, v246, v247, v248, v249) = (v501, v220, v221, v222, v223);
											break 'b42;
										}
									} else {
										(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
										break 'b42;
									}
								} else {
									(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
									break 'b42;
								}
							} else {
								(v245, v246, v247, v248, v249) = (splat(if false { u32::MAX } else { 0 }), v220, v221, v222, v223);
								break 'b42;
							}
						}
						'b55: {
							if ((v73 != 0u32)) {
								'b64: {
									v530 = v245;
									v531 = bits(&v530) as u32;
									v532 = (v531.count_ones() as u32);
									v533 = bits(&v530) as u32;
									v537 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v533 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
									if v232 {
										'b73: {
											v540 = and_r(v231, v530);
											v541 = bic_r(v231, v530);
											v542 = any(&v540);
											if v542 {
												v548 = add64(splat64(v169 as u64), cat_w(v228, R([vdupq_n_u32(0); 4])));
												{ let i = words4(v228); stj_u8(v540, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v551 = v224.wrapping_add(0u32);
												v552 = add_r(splat(v551 as u32), v537);
												{ let i = words4(v552); stj_u16(v540, v228, |j| ((0u64.wrapping_add((v29 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v559 = any(&v541);
										if v559 {
											{ let i = words4(v228); stj_u8(v541, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b64;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								}
								v545 = v224.wrapping_add(v532);
								v524 = v545;
								break 'b55;
							} else {
								v524 = v224;
								break 'b55;
							}
						}
						v526 = (v225.wrapping_add((16i64 as i32)) as u16);
						if ((((v526 as i32)) < v195)) {
							(v219, v220, v221, v222, v223, v224) = (v526, v246, v247, v248, v249, v524);
							continue 'l34;
						} else {
							(v234, v235, v236, v237, v238) = (v524, v247, v246, v248, v249);
							break 'b35;
						}
					}
				} else {
					(v234, v235, v236, v237, v238) = (0u32, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
					break 'b35;
				}
			}
			if ((v73 == 0u32)) {
				return;
			} else {
				'b48: {
					v569 = v147.wrapping_sub(v234);
					if ((v569 == 0u32)) {
						v575 = 0u32;
						break 'b48;
					} else {
						'b58: {
							if ((v569 > v234)) {
								v577 = v569.wrapping_sub(v234);
								v580 = v577;
								break 'b58;
							} else {
								v580 = 0u32;
								break 'b58;
							}
						}
						v581 = v147.wrapping_add(v580);
						v575 = v581;
						break 'b48;
					}
				}
				'b67: {
					if v132 {
						v587 = 0u32;
						break 'b67;
					} else {
						v585 = (((v115.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v587 = v585;
						break 'b67;
					}
				}
				'b83: {
					v588 = v587.wrapping_add(v147);
					v590 = (v575 > ((v158 as u32)));
					if v590 {
						v598 = v590;
						break 'b83;
					} else {
						v593 = v588.wrapping_add(v575);
						v595 = (((v114.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v596 = (v593 > v595);
						v598 = v596;
						break 'b83;
					}
				}
				v599 = v598;
				if v599 {
					if v180 {
						(((v115.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						return;
					} else {
						return;
					}
				} else {
					'b104: {
						if v180 {
							v611 = v173.wrapping_add(0u64);
							(((v173.wrapping_add(510u64) as u64)) as *mut u16).write_unaligned(0u16);
							(((v611 as u64)) as *mut u16).write_unaligned(0u16);
							break 'b104;
						} else {
							break 'b104;
						}
					}
					'b119: {
						if ((v569 > 0u32)) {
							'b127: {
								if v196 {
									(v625, v626, v627) = ((0i64 as i16), 0u32, 0u32);
									'l126: loop {
										'b144: {
											v629 = (((v625 as u16)) as i32);
											v634 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(and_r(add_r(splat(v629 as u32), v108), splat(0xffff)).0[r])))); r += 1; } R(_o) }), splat(0xffff));
											v635 = cat_w(v634, R([vdupq_n_u32(0); 4]));
											v637 = add64(splat64(v168 as u64), mul64(v635, splat64(8u64 as u64)));
											v638 = v634;
											v640 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v638.0[r]), vreinterpretq_s32_u32(splat(v195 as u32).0[r])); r += 1; } R(_o) });
											v641 = any(&v640);
											if v641 {
												if ((v629 == (0i64 as i32))) {
													'b163: {
														v668 = bsl_r(v640, v235, splat(if true { u32::MAX } else { 0 }));
														v669 = v668;
														v670 = and_r(v640, v669);
														v671 = bic_r(v640, v669);
														v672 = any(&v670);
														if v672 {
															{ let i = words4(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words4(v634); stj_u32(v670, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b163;
														} else {
															break 'b163;
														}
													}
													v720 = bsl_r(v671, v236, splat((0i64 as i32) as u32));
													v721 = bsl_r(v671, v237, splat(0u32 as u32));
													v722 = bsl_r(v671, v238, splat(if false { u32::MAX } else { 0 }));
													(v652, v653, v654, v655) = (v721, v668, v722, v720);
													break 'b144;
												} else {
													'b164: {
														v675 = add64(splat64(v194 as u64), mul64(v635, splat64(40u64 as u64)));
														v677 = ld_i16((0u64.wrapping_add((v194 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v640, v634), 40);
														v678 = fla((fp as u64).wrapping_add(33024), 12);
														cpy(at((fp as u64).wrapping_add(33024), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(8u64), v634, 40), &v640, 12);
														v681 = fla((fp as u64).wrapping_add(33536), 12);
														cpy(at((fp as u64).wrapping_add(33536), iota(0), 12), at(0u64.wrapping_add((v194 as u64)).wrapping_add(20u64), v634, 40), &v640, 12);
														v685 = ceq_r(v677, splat((-1i64 as i32) as u32));
														v686 = v685;
														v687 = bic_r(v640, v686);
														v688 = ld_u32(((fp as u64).wrapping_add(33024)) as *const u8, iota(0), 12);
														v689 = ceq_r(v688, splat((0i64 as i32) as u32));
														v690 = v689;
														v691 = bic_r(v687, v690);
														v692 = fla((fp as u64).wrapping_add(33028), 12);
														v693 = ld_u32(((fp as u64).wrapping_add(33028)) as *const u8, iota(0), 12);
														v695 = orr_r(v689, ceq_r(v693, splat((0i64 as i32) as u32)));
														v696 = v695;
														v697 = and_r(v687, v696);
														v698 = ld_u32(((fp as u64).wrapping_add(33536)) as *const u8, iota(0), 12);
														v699 = ceq_r(v698, splat((0i64 as i32) as u32));
														v700 = v699;
														v701 = bic_r(v697, v700);
														v702 = fla((fp as u64).wrapping_add(33540), 12);
														v703 = ld_u32(((fp as u64).wrapping_add(33540)) as *const u8, iota(0), 12);
														v708 = bsl_r(v640, orr_r(v685, and_r(v695, orr_r(v699, ceq_r(v703, splat((0i64 as i32) as u32))))), splat(if true { u32::MAX } else { 0 }));
														v709 = v708;
														v710 = and_r(v640, v709);
														v711 = bic_r(v640, v709);
														v712 = any(&v710);
														if v712 {
															{ let i = words4(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															{ let i = words4(v634); stj_u32(v710, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															break 'b164;
														} else {
															break 'b164;
														}
													}
													v729 = any(&v711);
													if v729 {
														v732 = ld_u32((0u64.wrapping_add((v194 as u64)).wrapping_add(32u64)) as *const u8, ix_on(v711, v634), 40);
														v734 = bsl_r(v711, v732, splat((0i64 as i32) as u32));
														v735 = fla((fp as u64).wrapping_add(33032), 12);
														v736 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v737 = fla((fp as u64).wrapping_add(33544), 12);
														v738 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v739 = { let (_a, _b) = (v736, v738); { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vbslq_u32(vcltq_s32(vreinterpretq_s32_u32(_a.0[r]), vreinterpretq_s32_u32(_b.0[r])), _a.0[r], _b.0[r]); r += 1; } R(_o) } };
														v741 = bsl_r(v711, v739, splat(0u32 as u32));
														v742 = ld_u32(((fp as u64).wrapping_add(33032)) as *const u8, iota(0), 12);
														v743 = ld_u32(((fp as u64).wrapping_add(33544)) as *const u8, iota(0), 12);
														v745 = bsl_r(v711, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v742.0[r]), vreinterpretq_s32_u32(v743.0[r])); r += 1; } R(_o) }), splat(if false { u32::MAX } else { 0 }));
														(v652, v653, v654, v655) = (v741, v708, v745, v734);
														break 'b144;
													} else {
														(v652, v653, v654, v655) = (splat(0u32 as u32), v708, splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
														break 'b144;
													}
												}
											} else {
												(v652, v653, v654, v655) = (splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat((0i64 as i32) as u32));
												break 'b144;
											}
										}
										'b167: {
											v656 = { let mut _a = v652.0[0]; for _r in 1..4 { _a = vaddq_u32(_a, v652.0[_r]); } vaddvq_u32(_a) };
											v658 = ceq_r(v653, R([vdupq_n_u32(0); 4]));
											v659 = bits(&v658) as u32;
											v660 = (v659.count_ones() as u32);
											v661 = bits(&v658) as u32;
											v665 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vpopcntq_u32(and_r(splat(v661 as u32), sub_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v177.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))).0[r]); r += 1; } R(_o) };
											v666 = any(&v658);
											if v666 {
												'b173: {
													v748 = v626.wrapping_add(0u32);
													v749 = add_r(splat(v748 as u32), v665);
													v751 = clt_r(v749, splat(v234 as u32));
													v752 = and_r(v658, v751);
													v753 = bic_r(v658, v751);
													v755 = mul64(cat_w(v749, R([vdupq_n_u32(0); 4])), splat64(2u64 as u64));
													v757 = ld_u16(base_on(&v752, 0u64.wrapping_add((v29 as u64))), ix_on(v752, v749), 2);
													v758 = v757;
													v761 = bsl_r(v753, add_r(splat(v147 as u32), sub_r(v749, splat(v234 as u32))), v758);
													v762 = add64(splat64(v175 as u64), v755);
													v763 = and_r(v761, splat(0xffff));
													{ let i = words4(v749); stj_u16(v658, v763, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													{ let i = words4(v749); stj_u16(v658, v634, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
													v767 = add_r(splat(1u32 as u32), v749);
													v769 = clt_r(v767, splat(255u32 as u32));
													v770 = and_r(v658, v769);
													v771 = bic_r(v658, v769);
													v772 = any(&v770);
													if v772 {
														v785 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 4])));
														{ let i = words4(v761); stj_u8(v770, and_r(v767, splat(0xff)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														{ let i = words4(v767); stj_u16(v770, v763, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
														break 'b173;
													} else {
														break 'b173;
													}
												}
												'b182: {
													v794 = any(&v771);
													if v794 {
														v797 = add64(splat64(v169 as u64), cat_w(v761, R([vdupq_n_u32(0); 4])));
														{ let i = words4(v761); stj_u8(v771, splat((((255i64 as i32) as u8)) as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b182;
													} else {
														break 'b182;
													}
												}
												'b187: {
													v803 = ceq_r(v654, R([vdupq_n_u32(0); 4]));
													v804 = and_r(v658, v803);
													v805 = bic_r(v658, v803);
													v806 = any(&v804);
													if v806 {
														{ let i = words4(v634); stj_u32(v804, v638, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v809 = add64(v637, splat64(4u64 as u64));
														{ let i = words4(v634); stj_u32(v804, v761, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b187;
													} else {
														break 'b187;
													}
												}
												'b190: {
													v814 = any(&v805);
													if v814 {
														{ let i = words4(v634); stj_u32(v805, v761, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														{ let i = words4(v634); stj_u32(v805, v638, |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b190;
													} else {
														break 'b190;
													}
												}
												v822 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												v825 = add64(splat64(v166 as u64), mul64(sx64(v822), splat64(4u64 as u64)));
												v826 = v655;
												v828 = ceq_r(v826, splat(0u32 as u32));
												v829 = bic_r(v658, v828);
												v830 = ((-1i64 as i32) as u32);
												v831 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vclzq_u32(v826.0[r]); r += 1; } R(_o) };
												v834 = bsl_r(v829, sub_r(splat(31u32 as u32), v831), splat(v830 as u32));
												sta_u32(v825, v658, add_r(v826, (({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat((1i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v839 = add64(v637, splat64(4u64 as u64));
												v840 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												v843 = add64(splat64(v166 as u64), mul64(sx64(v840), splat64(4u64 as u64)));
												sta_u32(v843, v658, add_r(v826, (({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(splat((2i64 as i32) as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v834.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }))));
												v848 = fla((fp as u64).wrapping_add(35584), 4);
												zrob((fp as u64).wrapping_add(35584), &v658, 4);
												v850 = ld_u32((0u64.wrapping_add((v168 as u64))) as *const u8, ix_on(v658, v634), 8);
												{ let i = words4(iota(0)); stj_u16(v658, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v850.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v853 = fla((fp as u64).wrapping_add(35586), 4);
												v854 = ld_u32((0u64.wrapping_add((v168 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v658, v634), 8);
												{ let i = words4(iota(0)); stj_u16(v658, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v854.0[r])))); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(35586)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v858 = add_r(splat(v191 as u32), v634);
												cpy(at(0u64.wrapping_add((v19 as u64)), v858, 4), at((fp as u64).wrapping_add(35584), iota(0), 4), &v658, 4);
												break 'b167;
											} else {
												break 'b167;
											}
										}
										v775 = v627.wrapping_add(v656);
										v776 = v626.wrapping_add(v660);
										v779 = (((v629.wrapping_add((16i64 as i32)) as u16)) as i16);
										if ((((((v779 as u16)) as i32)) < v195)) {
											(v625, v626, v627) = (v779, v776, v775);
											continue 'l126;
										} else {
											(v643, v644) = (v776, v775);
											break 'b127;
										}
									}
								} else {
									(v643, v644) = (0u32, 0u32);
									break 'b127;
								}
							}
							v645 = add_r(splat(v643 as u32), v177);
							(v866, v867) = (v8, v645);
							'l135: loop {
								'b158: {
									v868 = any(&v866);
									if v868 {
										v874 = clt_r(v867, splat(v234 as u32));
										v875 = and_r(v866, v874);
										v876 = any(&v875);
										if v876 {
											v882 = ld_u16((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v875, v867), 2);
											v883 = cat_w(v882, R([vdupq_n_u32(0); 4]));
											{ let i = words4(v882); stj_u8(v875, splat(0u8 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											{ let i = words4(v882); stj_u32(v875, splat(0u32 as u32), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v876 {
												v891 = add_r(v867, splat(16u32 as u32));
												(v866, v867) = (v875, v891);
												continue 'l135;
											} else {
												break 'b158;
											}
										} else {
											break 'b158;
										}
									} else {
										break 'b158;
									}
								}
								v871 = 255u32.min(v575.checked_div(2u32).unwrap_or(0));
								(v894, v895) = (v8, v645);
								'l170: loop {
									v896 = any(&v894);
									if v896 {
										v899 = clt_r(v895, splat(v871 as u32));
										v900 = and_r(v894, v899);
										v901 = any(&v900);
										if v901 {
											v904 = add_r(v895, splat(1u32 as u32));
											{ let i = words4(v904); stj_u16(v900, splat(0u16 as u32), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
											if v901 {
												v911 = add_r(v895, splat(16u32 as u32));
												(v894, v895) = (v900, v911);
												continue 'l170;
											} else {
												v622 = v644;
												break 'b119;
											}
										} else {
											v622 = v644;
											break 'b119;
										}
									} else {
										v622 = v644;
										break 'b119;
									}
								}
							}
						} else {
							v622 = 0u32;
							break 'b119;
						}
					}
					if v180 {
						'b147: {
							(((v115.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v147);
							(((v115.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v575);
							(((v115.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v622);
							(((v115.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v191);
							v922 = v115.wrapping_add(12u64);
							if v132 {
								v928 = 0u32;
								break 'b147;
							} else {
								v926 = (((v922 as u64)) as *const u32).read_unaligned();
								v928 = v926;
								break 'b147;
							}
						}
						(((v922 as u64)) as *mut u32).write_unaligned(v928.wrapping_add(v147));
						(((v115 as u64)) as *mut u32).write_unaligned(v118.wrapping_add(1u32));
						(((v26.wrapping_add(v112.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(v569);
						if ((v575 > 0u32)) {
							{ let b = bits(&v179); let xs = words4(splat(1u32 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r | x; } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(0u64) as u64) as *mut u32).fetch_or(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v575 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(4u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v147 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(8u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							{ let b = bits(&v179); let xs = words4(splat(v569 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v27.wrapping_add(12u64) as u64) as *mut u32).fetch_max(t, Relaxed) }; }
							return;
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `predictForestKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
pub(super) unsafe fn ib85685d97c6438f2(cx: Cx, st: *mut u8) -> u32 {
	let (fp, cx) = (cx.fp, &cx);
	let mut v13: R<4>;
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
	let mut v26: u32;
	let mut v33: R<4>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v99: u32;
	let mut v100: R<4>;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v105: u32;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v111: u32;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v119: bool;
	let mut v89: u32;
	let mut v94: u32;
	let mut v121: bool;
	let mut v122: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v623: R<4>;
	let mut v398: bool;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v176: R<4>;
	let mut v401: R<4>;
	let mut v402: R<4>;
	let mut v403: bool;
	let mut v407: R<8>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v413: R<4>;
	let mut v414: u32;
	let mut v415: R<4>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v416: bool;
	let mut v430: bool;
	let mut v418: R<4>;
	let mut v196: u64;
	let mut v198: u32;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v204: R<4>;
	let mut v435: R<4>;
	let mut v438: R<4>;
	let mut v419: R<4>;
	let mut v421: R<4>;
	let mut v422: R<4>;
	let mut v423: f32;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: bool;
	let mut v439: R<4>;
	let mut v440: R<4>;
	let mut v441: bool;
	let mut v597: R<4>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v604: R<4>;
	let mut v605: R<4>;
	let mut v606: R<4>;
	let mut v607: R<4>;
	let mut v611: R<4>;
	let mut v612: R<4>;
	let mut v613: R<4>;
	let mut v616: R<4>;
	let mut v617: R<4>;
	let mut v210: u64;
	let mut v212: u32;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v218: R<4>;
	let mut v445: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<4>;
	let mut v459: R<4>;
	let mut v463: R<4>;
	let mut v468: R<4>;
	let mut v473: R<4>;
	let mut v478: R<4>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v619: R<4>;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v232: R<4>;
	let mut v486: R<4>;
	let mut v487: R<4>;
	let mut v488: R<4>;
	let mut v490: R<4>;
	let mut v491: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v500: R<4>;
	let mut v501: bool;
	let mut v503: R<4>;
	let mut v507: R<4>;
	let mut v512: R<4>;
	let mut v517: R<4>;
	let mut v522: R<4>;
	let mut v527: R<4>;
	let mut v532: R<4>;
	let mut v537: R<4>;
	let mut v542: R<4>;
	let mut v546: R<4>;
	let mut v551: R<8>;
	let mut v555: R<4>;
	let mut v556: R<4>;
	let mut v561: R<8>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: R<4>;
	let mut v566: R<4>;
	let mut v571: R<4>;
	let mut v577: R<4>;
	let mut v580: R<4>;
	let mut v238: u64;
	let mut v240: u32;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v583: R<4>;
	let mut v587: R<4>;
	let mut v590: R<4>;
	let mut v592: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v260: R<4>;
	let mut v262: R<4>;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v277: u64;
	let mut v279: u32;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v285: R<4>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v299: R<4>;
	let mut v305: u64;
	let mut v307: u32;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v319: u64;
	let mut v321: u32;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v327: R<4>;
	let mut v333: u64;
	let mut v335: u32;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v341: R<4>;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: R<4>;
	let mut v352: R<4>;
	let mut v355: R<4>;
	let mut v361: u64;
	let mut v363: u32;
	let mut v365: R<4>;
	let mut v366: R<4>;
	let mut v369: R<4>;
	let mut v375: u64;
	let mut v377: u32;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v383: R<4>;
	let mut v385: R<4>;
	let mut v387: R<4>;
	let mut v389: R<4>;
	let mut v391: R<4>;
	'b5: {
		v13 = R([vdupq_n_u32(u32::MAX); 4]);
		v14 = (*cx.argv.add(0) as u64);
		v15 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(12) as *const u32).read_unaligned();
		v33 = R([vdupq_n_u32(0); 4]);
		v58 = (((v14 as u64)) as *const u32).read_unaligned();
		v60 = (((v14.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v14.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0)) {
			v71 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v75 = (((v25.wrapping_add((((v26 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v71 >= v75)) {
				return 4294967295;
			} else {
				v80 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v85 = (((v25.wrapping_add((((v26.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v80 >= v85)) {
					return 4294967295;
				} else {
					v89 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v94 = (((v25.wrapping_add((((v26.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v89 >= v94)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b14: {
		v99 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
		v100 = iota(cx.lid0);
		v101 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
		v102 = and_r(v100, splat(0xffff));
		v105 = ((((v101 as u16)) as u32)).checked_div(v66).unwrap_or(0);
		v106 = v102;
		v107 = { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v108 = { let w0 = words4(v106); let w1 = words4(splat(v105 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v110 = add_r(splat(v99.wrapping_mul(v105) as u32), v107);
		v111 = v58.checked_div(v60).unwrap_or(0);
		v112 = { let w0 = words4(v110); let w1 = words4(splat(v111 as u32)); regs4({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) };
		v114 = sub_r(v110, mul_r(v112, splat(v111 as u32)));
		v116 = add_r(mul_r(v114, splat(v60 as u32)), v112);
		v117 = clt_r(v110, splat(v58 as u32));
		v118 = v117;
		v119 = any(&v118);
		if v119 {
			'b17: {
				v121 = (v62 <= 8u32);
				v122 = (v62 <= 16u32);
				if v122 {
					'b20: {
						if ((0u32 < v62)) {
							v154 = v15.wrapping_add((((0u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v156 = (((v16.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v158 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v154, ((v156 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v159 = v158;
							v162 = v159;
							break 'b20;
						} else {
							v162 = splat(0u32 as u32);
							break 'b20;
						}
					}
					'b27: {
						if ((1u32 < v62)) {
							v168 = v15.wrapping_add((((1u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v170 = (((v16.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v172 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v168, ((v170 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v173 = v172;
							v176 = v173;
							break 'b27;
						} else {
							v176 = splat(0u32 as u32);
							break 'b27;
						}
					}
					'b33: {
						if ((2u32 < v62)) {
							v182 = v15.wrapping_add((((2u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v184 = (((v16.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v186 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v182, ((v184 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v187 = v186;
							v190 = v187;
							break 'b33;
						} else {
							v190 = splat(0u32 as u32);
							break 'b33;
						}
					}
					'b41: {
						if ((3u32 < v62)) {
							v196 = v15.wrapping_add((((3u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v198 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v200 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v196, ((v198 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v201 = v200;
							v204 = v201;
							break 'b41;
						} else {
							v204 = splat(0u32 as u32);
							break 'b41;
						}
					}
					'b50: {
						if ((4u32 < v62)) {
							v210 = v15.wrapping_add((((4u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v212 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v214 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v210, ((v212 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v215 = v214;
							v218 = v215;
							break 'b50;
						} else {
							v218 = splat(0u32 as u32);
							break 'b50;
						}
					}
					'b60: {
						if ((5u32 < v62)) {
							v224 = v15.wrapping_add((((5u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v226 = (((v16.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v228 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v224, ((v226 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v229 = v228;
							v232 = v229;
							break 'b60;
						} else {
							v232 = splat(0u32 as u32);
							break 'b60;
						}
					}
					'b66: {
						if ((6u32 < v62)) {
							v238 = v15.wrapping_add((((6u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v240 = (((v16.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v242 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v238, ((v240 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v243 = v242;
							v246 = v243;
							break 'b66;
						} else {
							v246 = splat(0u32 as u32);
							break 'b66;
						}
					}
					'b71: {
						if ((7u32 < v62)) {
							v252 = v15.wrapping_add((((7u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
							v254 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v256 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v252, ((v254 as u16)), v114[0], v114[1], v114[2], v114[3]);
							v257 = v256;
							v260 = v257;
							break 'b71;
						} else {
							v260 = splat(0u32 as u32);
							break 'b71;
						}
					}
					v262 = orr_r(v162, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v176.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v264 = orr_r(v190, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v204.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v266 = orr_r(v218, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v232.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v268 = orr_r(v246, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v260.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					if ((!v121)) {
						'b76: {
							if ((8u32 < v62)) {
								v277 = v15.wrapping_add((((8u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v279 = (((v16.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v281 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v277, ((v279 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v282 = v281;
								v285 = v282;
								break 'b76;
							} else {
								v285 = splat(0u32 as u32);
								break 'b76;
							}
						}
						'b79: {
							if ((9u32 < v62)) {
								v291 = v15.wrapping_add((((9u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v293 = (((v16.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v295 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v291, ((v293 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v296 = v295;
								v299 = v296;
								break 'b79;
							} else {
								v299 = splat(0u32 as u32);
								break 'b79;
							}
						}
						'b82: {
							if ((10u32 < v62)) {
								v305 = v15.wrapping_add((((10u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v307 = (((v16.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v309 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v305, ((v307 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v310 = v309;
								v313 = v310;
								break 'b82;
							} else {
								v313 = splat(0u32 as u32);
								break 'b82;
							}
						}
						'b85: {
							if ((11u32 < v62)) {
								v319 = v15.wrapping_add((((11u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v321 = (((v16.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v323 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v319, ((v321 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v324 = v323;
								v327 = v324;
								break 'b85;
							} else {
								v327 = splat(0u32 as u32);
								break 'b85;
							}
						}
						'b88: {
							if ((12u32 < v62)) {
								v333 = v15.wrapping_add((((12u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v335 = (((v16.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v337 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v333, ((v335 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v338 = v337;
								v341 = v338;
								break 'b88;
							} else {
								v341 = splat(0u32 as u32);
								break 'b88;
							}
						}
						'b91: {
							if ((13u32 < v62)) {
								v347 = v15.wrapping_add((((13u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v349 = (((v16.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
								v351 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v347, ((v349 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v352 = v351;
								v355 = v352;
								break 'b91;
							} else {
								v355 = splat(0u32 as u32);
								break 'b91;
							}
						}
						'b94: {
							if ((14u32 < v62)) {
								v361 = v15.wrapping_add((((14u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v363 = (((v16.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								v365 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v361, ((v363 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v366 = v365;
								v369 = v366;
								break 'b94;
							} else {
								v369 = splat(0u32 as u32);
								break 'b94;
							}
						}
						'b97: {
							if ((15u32 < v62)) {
								v375 = v15.wrapping_add((((15u32.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
								v377 = (((v16.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v379 = i9dba7304ac74db9f(cx, fp.wrapping_add(24576), v118[0], v118[1], v118[2], v118[3], v375, ((v377 as u16)), v114[0], v114[1], v114[2], v114[3]);
								v380 = v379;
								v383 = v380;
								break 'b97;
							} else {
								v383 = splat(0u32 as u32);
								break 'b97;
							}
						}
						v385 = orr_r(v285, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v299.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v387 = orr_r(v313, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v327.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v389 = orr_r(v341, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v355.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						v391 = orr_r(v369, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v383.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, v385, v387, v389, v391);
						break 'b17;
					} else {
						(v132, v133, v134, v135, v136, v137, v138, v139) = (v262, v264, v266, v268, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v132, v133, v134, v135, v136, v137, v138, v139) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					break 'b17;
				}
			}
			v140 = add_r(v112, splat(1u32 as u32));
			v144 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v140), 4);
			v148 = ld_u32((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v118, v112), 4);
			v149 = add_r(v148, v108);
			(v393, v394, v395, v396, v397) = (v118, v149, v33, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			'l21: loop {
				v398 = any(&v393);
				if v398 {
					v401 = clt_r(v394, v144);
					v402 = and_r(v393, v401);
					v403 = any(&v402);
					if v403 {
						v407 = mul64(cat_w(v394, R([vdupq_n_u32(0); 4])), splat64(4u64 as u64));
						v409 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v402, v394), 4);
						v410 = v409;
						(v413, v414, v415) = (v402, 0u32, v410);
						'l32: loop {
							'b40: {
								v416 = any(&v413);
								if v416 {
									'b42: {
										v430 = (v414 < v64);
										if v430 {
											v435 = bsl_r(v413, ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v415.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(if v430 { u32::MAX } else { 0 }));
											v438 = v435;
											break 'b42;
										} else {
											v438 = splat(if v430 { u32::MAX } else { 0 });
											break 'b42;
										}
									}
									v439 = v438;
									v440 = and_r(v413, v439);
									v441 = any(&v440);
									if v441 {
										'b57: {
											v445 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v415.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											v449 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v445), 4);
											v450 = add_r(v445, splat(1u32 as u32));
											v454 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v450), 4);
											v455 = and_r(v449, splat(65535u32 as u32));
											v456 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((24u32 as u32) % 32) as i32))); r += 1; } R(_o) };
											if v121 {
												v459 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
												v463 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(0u32 as u32)), splat(1))), v132);
												v468 = orr_r(v463, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(1u32 as u32)), splat(1))), v133));
												v473 = orr_r(v468, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(2u32 as u32)), splat(1))), v134));
												v478 = orr_r(v473, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v459, splat(3u32 as u32)), splat(1))), v135));
												v482 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v478.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
												v485 = v482;
												break 'b57;
											} else {
												if v122 {
													v503 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v455.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) };
													v507 = and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(0u32 as u32)), splat(1))), v132);
													v512 = orr_r(v507, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(1u32 as u32)), splat(1))), v133));
													v517 = orr_r(v512, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(2u32 as u32)), splat(1))), v134));
													v522 = orr_r(v517, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(3u32 as u32)), splat(1))), v135));
													v527 = orr_r(v522, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(4u32 as u32)), splat(1))), v136));
													v532 = orr_r(v527, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(5u32 as u32)), splat(1))), v137));
													v537 = orr_r(v532, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(6u32 as u32)), splat(1))), v138));
													v542 = orr_r(v537, and_r(sub_r(R([vdupq_n_u32(0); 4]), and_r(ceq_r(v503, splat(7u32 as u32)), splat(1))), v139));
													v546 = and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v542.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(and_r(v455, splat(1u32 as u32)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(65535u32 as u32));
													v485 = v546;
													break 'b57;
												} else {
													v551 = add64(splat64(v15 as u64), mul64(cat_w(mul_r(v455, splat(v68 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
													v555 = { let c0: R<4> = and_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v449.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(0xffff)); i9a8a323ceb6ce8f7(cx, fp.wrapping_add(24576), v440[0], v440[1], v440[2], v440[3], v551[0], v551[1], v551[2], v551[3], v551[4], v551[5], v551[6], v551[7], c0[0], c0[1], c0[2], c0[3], v114[0], v114[1], v114[2], v114[3]) };
													v556 = v555;
													v485 = v556;
													break 'b57;
												}
											}
										}
										'b65: {
											v486 = ceq_r(v456, splat(1u32 as u32));
											v487 = clt_r(v485, v454);
											v488 = and_r(v486, splat(1));
											v490 = and_r(v488, and_r(v487, splat(1)));
											v491 = ceq_r(v456, splat(0u32 as u32));
											v492 = ceq_r(v485, v454);
											v493 = and_r(v491, splat(1));
											v497 = cne_r(orr_r(v490, and_r(v493, and_r(v492, splat(1)))), R([vdupq_n_u32(0); 4]));
											v499 = ceq_r(v456, splat(2u32 as u32));
											v500 = and_r(v440, v499);
											v501 = any(&v500);
											if v501 {
												v561 = add64(splat64(v18 as u64), mul64(cat_w(mul_r(v454, splat(16u32 as u32)), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64)));
												v563 = and_r(v485, splat(0xffff));
												v564 = clt_r(v563, splat(512u32 as u32));
												v565 = v564;
												v566 = and_r(v500, v565);
												v571 = lda_u32(add64(v561, mul64(cat_w(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v563.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 4])), splat64(4u64 as u64))), v566);
												v577 = bsl_r(v500, and_r(v564, cne_r(and_r(({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vshlq_u32(v571.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v563, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32))), v497);
												v580 = v577;
												break 'b65;
											} else {
												v580 = v497;
												break 'b65;
											}
										}
										v583 = add_r(v445, sub_r(splat(3u32 as u32), and_r(v580, splat(1))));
										v587 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v440, v583), 4);
										v590 = bsl_r(v440, v587, v415);
										if v441 {
											v592 = v414.wrapping_add(1u32);
											(v413, v414, v415) = (v440, v592, v590);
											continue 'l32;
										} else {
											v418 = v590;
											break 'b40;
										}
									} else {
										v418 = v415;
										break 'b40;
									}
								} else {
									v418 = v415;
									break 'b40;
								}
							}
							'b49: {
								v419 = v418;
								v421 = ({ let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v419.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
								v422 = and_r(v402, v421);
								v423 = f32::from_bits(2143289344u32 as u32);
								v424 = bsl_r(v422, splat(v423.to_bits()), v396);
								v425 = bsl_r(v422, splat(v423.to_bits()), v397);
								v426 = orr_r(v395, v422);
								v427 = bic_r(v402, v426);
								v428 = any(&v427);
								if v428 {
									v597 = sub_r(R([vdupq_n_u32(0); 4]), add_r(v419, splat((1i64 as i32) as u32)));
									v599 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v427, v394), 4);
									v600 = mul_r(splat(2u32 as u32), v597);
									v604 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v427, v600), 4);
									v605 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v599.0[r], v604.0[r], v425.0[r]); r += 1; } R(_o) };
									v606 = bsl_r(v427, v605, v425);
									v607 = add_r(v600, splat(1u32 as u32));
									v611 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v427, v607), 4);
									v612 = { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = vfmaq_f32_bits(v599.0[r], v611.0[r], v424.0[r]); r += 1; } R(_o) };
									v613 = bsl_r(v427, v612, v424);
									(v616, v617) = (v613, v606);
									break 'b49;
								} else {
									(v616, v617) = (v424, v425);
									break 'b49;
								}
							}
							if v428 {
								v619 = add_r(v394, splat(v66 as u32));
								(v393, v394, v395, v396, v397) = (v427, v619, v426, v616, v617);
								continue 'l21;
							} else {
								(v125, v126) = (v617, v616);
								break 'b14;
							}
						}
					} else {
						(v125, v126) = (v397, v396);
						break 'b14;
					}
				} else {
					(v125, v126) = (v397, v396);
					break 'b14;
				}
			}
		} else {
			(v125, v126) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
			break 'b14;
		}
	}
	'b22: {
		if ((v66 != 1u32)) {
			v623 = mul_r(splat((2i64 as i32) as u32), v102);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(v623), splat64(4u64 as u64))), v125);
			staf_u32(add64(splat64(v24 as u64), mul64(sx64(add_r(v623, splat((1i64 as i32) as u32))), splat64(4u64 as u64))), v126);
			break 'b22;
		} else {
			break 'b22;
		}
	}
	(st.add(576) as *mut u32).write_unaligned(v66);
	(st.add(592) as *mut u32).write_unaligned(v105);
	(st.add(608) as *mut R<4>).write_unaligned(v107);
	(st.add(672) as *mut R<4>).write_unaligned(v108);
	(st.add(736) as *mut R<4>).write_unaligned(v116);
	(st.add(800) as *mut R<4>).write_unaligned(v117);
	(st.add(864) as *mut R<4>).write_unaligned(v118);
	(st.add(928) as *mut bool).write_unaligned(v119);
	(st.add(944) as *mut R<4>).write_unaligned(v125);
	(st.add(1008) as *mut R<4>).write_unaligned(v126);
	return 1;
}

