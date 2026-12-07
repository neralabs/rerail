//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `runs_index`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i227c97949e61718d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v154: R<2>;
	let mut v162: R<2>;
	let mut v163: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v164: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v213: R<2>;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v133: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v251: bool;
	let mut v217: R<4>;
	let mut v219: R<4>;
	let mut v222: R<4>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v194: R<4>;
	let mut v196: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v328: R<4>;
	let mut v330: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v347: R<2>;
	let mut v209: u32;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v301: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v321: R<2>;
	let mut v325: u32;
	v16 = k;
	v20 = R([vdupq_n_u32(0); 2]);
	v38 = (l64(a0)[first(&v16) & 7] as u64);
	v40 = eq64(a0, splat64(v38 as u64));
	v41 = bic_r(v16, v40);
	v42 = any(&v41);
	if v42 {
		v44 = i7736d4d6179851bc(cx, fp.wrapping_add(5120), v16, a0, a1);
		v46 = lda_u64(add64(a0, splat64(616u64 as u64)), v16);
		v48 = add64(a0, v46);
		v50 = lda_u32(add64(a0, splat64(632u64 as u64)), v16);
		v52 = and_r((lo::<2, 4>(v44)), v50);
		v54 = add64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
		(v58, v59, v60, v61, v62, v63) = (v16, splat64(0u64 as u64), v52, splat(if false { u32::MAX } else { 0 }), v20, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v64 = any(&v58);
				if v64 {
					v79 = lt64(v59, v54);
					v80 = and_r(v58, v79);
					v81 = any(&v80);
					if v81 {
						'b13: {
							v86 = add64(v48, mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v87 = { let mut b = bits(&v80); let mut o = [0; 8]; if b != 0 { let a = l64(v86);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v89 = ceq_r(v87, splat(0u32 as u32));
							v90 = and_r(v80, v89);
							v91 = any(&v90);
							if v91 {
								v95 = { let mut b = bits(&v90); let mut o = [0; 8]; if b != 0 { let a = l64(v86); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
								v96 = bsl_r(v90, v95, v87);
								v98 = ceq_r(v96, splat(0u32 as u32));
								v99 = and_r(v90, v98);
								v100 = bsl_r(v99, splat(if true { u32::MAX } else { 0 }), v61);
								v101 = orr_r(v62, v99);
								v102 = bic_r(v90, v101);
								v103 = ceq_r(v96, splat(4294967295u32 as u32));
								v106 = and_r(v103, clt_r(v63, splat(64u32 as u32)));
								v107 = and_r(v102, v106);
								v109 = bsl_r(v107, add_r(v63, splat(1u32 as u32)), v63);
								(v112, v113, v114, v115, v116) = (v101, v107, v96, v109, v100);
								break 'b13;
							} else {
								(v112, v113, v114, v115, v116) = (v62, v20, v87, v63, v61);
								break 'b13;
							}
						}
						'b24: {
							v117 = bic_r(v80, v112);
							v118 = bic_r(v117, v113);
							v119 = any(&v118);
							if v119 {
								'b29: {
									v121 = cne_r(v114, splat(0u32 as u32));
									v123 = and_r(v121, cne_r(v114, splat(4294967295u32 as u32)));
									v124 = v123;
									v125 = and_r(v118, v124);
									v126 = any(&v125);
									if v126 {
										v136 = i6c72dd03ad78d2f6(cx, fp.wrapping_add(5120), v125, a0, sub_r(v114, splat(1u32 as u32)), a1);
										v137 = bsl_r(v125, v136, v123);
										v140 = v137;
										break 'b29;
									} else {
										v140 = v123;
										break 'b29;
									}
								}
								v141 = v140;
								v142 = and_r(v118, v141);
								v143 = orr_r(v112, v142);
								v144 = bic_r(v118, v143);
								v145 = bic_r(v144, v113);
								v148 = bsl_r(v145, and_r(add_r(v60, splat(1u32 as u32)), v50), v60);
								v150 = bsl_w(v145, add64(v59, splat64(1u64 as u64)), v59);
								v151 = bsl_r(v145, splat(0u32 as u32), v115);
								(v129, v130, v131, v132) = (v143, v150, v148, v151);
								break 'b24;
							} else {
								(v129, v130, v131, v132) = (v112, v59, v60, v115);
								break 'b24;
							}
						}
						v133 = bic_r(v80, v129);
						(v58, v59, v60, v61, v62, v63) = (v133, v130, v131, v116, v129, v132);
						continue 'l3;
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v67 = lda_u64(add64(a0, splat64(608u64 as u64)), v16);
				v69 = mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
				sta_u32_o(add64(a0, add64(v67, v69)), v16, v60);
				v74 = v61;
				v75 = and_r(v16, v74);
				v76 = any(&v75);
				if v76 {
					v154 = lda_u32(add64(a0, splat64(344u64 as u64)), v75);
					(v162, v163) = (v75, 0u32);
					'l14: loop {
						v164 = any(&v162);
						if v164 {
							v167 = clt_r(splat(v163 as u32), v154);
							v168 = and_r(v162, v167);
							v169 = any(&v168);
							if v169 {
								'b36: {
									v176 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v163)) as u64)) as u64)), v168);
									v178 = eq64(v176, splat64(0u64 as u64));
									v179 = and_r(v168, v178);
									v180 = bic_r(v168, v179);
									v181 = any(&v180);
									if v181 {
										v185 = add64(a0, v176);
										v186 = i155d2e55ed3cadb3(cx, fp.wrapping_add(5120), v180, a0, a1, splat(v163 as u32));
										v194 = add64(v185, mul64(cat_w(and_r((lo::<2, 4>(shr64(mul64(v186, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v50), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v196 = { let mut b = bits(&v180); let mut o = [0; 8]; if b != 0 { let a = l64(v194); let xs = words2(add_r(a1, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										sta_u32(add64(a0, add64(mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), v54)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v69)), v180, v196);
										break 'b36;
									} else {
										break 'b36;
									}
								}
								if v169 {
									v209 = v163.wrapping_add(1u32);
									(v162, v163) = (v168, v209);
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
			'b28: {
				v158 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v159 = and_r(v16, v158);
				v160 = any(&v159);
				if v160 {
					v213 = lda_u32(add64(a0, splat64(344u64 as u64)), v159);
					(v249, v250) = (v159, 0u32);
					'l27: loop {
						v251 = any(&v249);
						if v251 {
							v254 = clt_r(splat(v250 as u32), v213);
							v255 = and_r(v249, v254);
							v256 = any(&v255);
							if v256 {
								'b44: {
									v259 = i155d2e55ed3cadb3(cx, fp.wrapping_add(5120), v255, a0, a1, splat(v250 as u32));
									v260 = v259;
									v264 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v250) as u64)) as u64)), v255);
									v266 = ceq_r(v264, splat(1u32 as u32));
									v267 = v260;
									v269 = eor_r(v267, splat64(9223372036854775808u64 as u64));
									v270 = v266;
									v271 = bic_r(v255, v270);
									v272 = lo::<2, 4>(v269);
									v276 = bsl_r(v271, eor_r(((lo::<2, 4>(v267))), splat(2147483648u32 as u32)), v272);
									v279 = bsl_r(v271, splat(0u32 as u32), (lo::<2, 4>(shr64(v269, (32u64 as u32) % 64))));
									v280 = add64(a0, splat64(776u64 as u64));
									v283 = add64(v280, splat64(((16u32.wrapping_mul(v250) as u64)) as u64));
									v284 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v283);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v286 = clt_r(v276, v284);
									v287 = and_r(v255, v286);
									v288 = any(&v287);
									if v288 {
										{ let mut b = bits(&v287); if b != 0 { let a = l64(v283); let xs = words2(v276);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
										break 'b44;
									} else {
										break 'b44;
									}
								}
								'b47: {
									v294 = add64(v283, splat64(4u64 as u64));
									v295 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v294);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v297 = cgt_r(v276, v295);
									v298 = and_r(v255, v297);
									v299 = any(&v298);
									if v299 {
										{ let mut b = bits(&v298); if b != 0 { let a = l64(v294); let xs = words2(v276);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b47;
									} else {
										break 'b47;
									}
								}
								'b50: {
									v304 = add64(v283, splat64(8u64 as u64));
									v305 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v304);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v307 = clt_r(v279, v305);
									v308 = and_r(v255, v307);
									v309 = any(&v308);
									if v309 {
										{ let mut b = bits(&v308); if b != 0 { let a = l64(v304); let xs = words2(v279);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed); } } }
										break 'b50;
									} else {
										break 'b50;
									}
								}
								'b53: {
									v314 = add64(v283, splat64(12u64 as u64));
									v315 = { let mut b = bits(&v255); let mut o = [0; 8]; if b != 0 { let a = l64(v314);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v317 = cgt_r(v279, v315);
									v318 = and_r(v255, v317);
									v319 = any(&v318);
									if v319 {
										{ let mut b = bits(&v318); if b != 0 { let a = l64(v314); let xs = words2(v279);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b53;
									} else {
										break 'b53;
									}
								}
								if v256 {
									v325 = v250.wrapping_add(1u32);
									(v249, v250) = (v255, v325);
									continue 'l27;
								} else {
									break 'b28;
								}
							} else {
								break 'b28;
							}
						} else {
							break 'b28;
						}
					}
				} else {
					break 'b28;
				}
			}
			'b39: {
				v217 = lda_u64(add64(a0, splat64(624u64 as u64)), v16);
				v219 = add64(a0, v217);
				v222 = add64(v219, mul64(cat_w(v60, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v224 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = l64(v222); let xs = words2(a2);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v227 = v224;
				v228 = ceq_r(v227, splat((0i64 as i32) as u32));
				v231 = and_r(v228, cne_r(a2, splat((0i64 as i32) as u32)));
				v232 = bic_r(v16, v231);
				v233 = bsl_r(v232, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v234 = cne_r(v227, splat((0i64 as i32) as u32));
				v238 = and_r(v234, ceq_r(add_r(v227, a2), splat((0i64 as i32) as u32)));
				v239 = bic_r(v16, v238);
				v243 = sub_r(v233, bsl_r(v239, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v245 = cne_r(v243, splat((0i64 as i32) as u32));
				v246 = and_r(v16, v245);
				v247 = any(&v246);
				if v247 {
					v328 = add64(a0, splat64(644u64 as u64));
					{ let mut b = bits(&v246); if b != 0 { let a = l64(v328); let xs = words2(v243);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b39;
				} else {
					break 'b39;
				}
			}
			v334 = mul64(v44, sx64(a2));
			v335 = add64(a0, splat64(636u64 as u64));
			v336 = lo::<2, 4>(v334);
			v337 = { let mut b = bits(&v16); let mut o = [0; 8]; if b != 0 { let a = l64(v335); let xs = words2(v336);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v340 = clt_r(add_r(v337, v336), v337);
			v341 = bic_r(v16, v340);
			v342 = bsl_r(v341, splat(0u32 as u32), splat(1u32 as u32));
			v343 = add64(a0, splat64(640u64 as u64));
			{ let mut b = bits(&v16); if b != 0 { let a = l64(v343); let xs = words2(add_r((lo::<2, 4>(shr64(v334, (32u64 as u32) % 64))), v342));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
			return ;
		}
	} else {
		i7b7ecf4721ce8422(cx, fp.wrapping_add(0), v16, v38, a1, a2);
		return ;
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22934a7a2fd3e65d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v22: u32;
	let mut v38: u32;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v14 = i027e24201ff6a4ea(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i9c5f41e028bc8e44(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i8747128a2f59777c(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
			v27 = (v26 as u32);
			v28 = v17.wrapping_sub(v22);
			v33 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v36 = v22.wrapping_add(v28.wrapping_mul(v33)).wrapping_add(v27);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `merge_pscan_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22c5a94ab9c359ae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i3e5a1de908f58da4(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v34 = 0u32;
			break 'b3;
		} else {
			v34 = 1u32;
			break 'b3;
		}
	}
	return v34;
}

/// `runs_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i22e3f1dab6bcb690(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v29: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
	v15 = add_r(splat(376u32 as u32), a2);
	v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
	v21 = cne_r(v18, splat(0u32 as u32));
	v22 = and_r(v0, v21);
	v23 = bic_r(v0, v21);
	v24 = cat_w(a1, R([vdupq_n_u32(0); 2]));
	v29 = lda_u64_o(add64(splat64(a0 as u64), add64(v14, mul64(splat64(8u64 as u64), v24))), v22);
	v34 = lda_u32_o(add64(splat64(a0 as u64), add64(v14, mul64(splat64(4u64 as u64), v24))), v23);
	return bsl_w(v23, sx64(v34), v29);
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2309f87bdb62513c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v14: R<2>;
	let mut v59: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v125: R<2>;
	let mut v122: u32;
	let mut v123: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: u32;
	let mut v138: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v142: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v139: R<2>;
	let mut v160: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v186: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v408: u64;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v412: u64;
	let mut v413: u32;
	let mut v414: i64;
	let mut v418: i64;
	let mut v416: i64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v437: u64;
	let mut v205: u64;
	let mut v209: R<2>;
	let mut v420: u64;
	let mut v422: R<2>;
	let mut v425: u64;
	let mut v428: u64;
	let mut v225: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v222: u32;
	let mut v226: R<4>;
	let mut v228: u64;
	let mut v435: u64;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v234: R<4>;
	let mut v436: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v440: u64;
	let mut v302: u32;
	let mut v244: u32;
	let mut v252: u32;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v254: u64;
	let mut v439: u64;
	let mut v255: R<4>;
	let mut v257: R<4>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: R<4>;
	let mut v443: u64;
	let mut v306: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v270: u32;
	let mut v278: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v280: u64;
	let mut v442: u64;
	let mut v281: R<4>;
	let mut v283: R<4>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v324: R<4>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<4>;
	let mut v332: R<2>;
	let mut v334: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<4>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v370: R<4>;
	let mut v371: R<4>;
	let mut v372: R<2>;
	let mut v377: R<2>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v386: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v292: u32;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v400: u32;
	v14 = k;
	v59 = 0u32;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (fp as u64).wrapping_add(8704);
	v73 = (fp as u64).wrapping_add(44544);
	i9c8e94a77e689ade(cx, fp.wrapping_add(27648), v14, v72.wrapping_sub(v73));
	v76 = fla((fp as u64).wrapping_add(8704), 176);
	v77 = (l64(v76)[first(&v14) & 7] as u64);
	core::ptr::copy((v77 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v79 = ia215259217eebe44(cx, fp.wrapping_add(27648), v14, a29);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = i6506bd37c82c5674(cx, fp.wrapping_add(27648), v14, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v70) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v99 = a29.wrapping_sub(v83);
			v101 = ceq_r(a30, splat(0u32 as u32));
			v102 = and_r(v14, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v105 = a27.wrapping_add(0u64);
					v110 = (((v97.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v111 = (v99 >= v110);
					if v111 {
						v125 = splat(if v111 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v122 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v123 = (v122 != 0u32);
							if v123 {
								v138 = splat(if v123 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v134 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v136 = bsl_r(v102, splat(if ((v134 != 0u32)) { u32::MAX } else { 0 }), splat(if v123 { u32::MAX } else { 0 }));
								v138 = v136;
								break 'b13;
							}
						}
						v139 = bsl_r(v102, v138, splat(if v111 { u32::MAX } else { 0 }));
						v125 = v139;
						break 'b8;
					}
				}
				v126 = v125;
				v127 = bic_r(v102, v126);
				v129 = (words2(bsl_r(v127, splat(0u32 as u32), splat(1u32 as u32)))[first(&v102) & 7] as u32);
				(((v105 as u64)) as *mut u32).write_unaligned(v129);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v116 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v117 = (v116 != 0u32);
		if v117 {
			return ;
		} else {
			'b16: {
				v142 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v90 as u64) as *const u8, (v142 as u64) as *mut u8, 24);
				v145 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v14, v72, v145);
				v148 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = if4d177b29973b08b(cx, fp.wrapping_add(27648), v14, v72, v148);
				v150 = (((v142 as u64)) as *const u64).read_unaligned();
				v151 = (v150 as u32);
				v153 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v155 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v153 < v155)) {
					v160 = v153;
					break 'b16;
				} else {
					v160 = v155;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v160)) {
					(v163, v164, v165, v166) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v167 = add_r(splat(v163 as u32), a30);
							v168 = clt_r(v167, splat(v160 as u32));
							v169 = v168;
							v170 = and_r(v14, v169);
							v171 = any(&v170);
							if v171 {
								v186 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v192 = lda_u32(add64(splat64(v146 as u64), add64(splat64(v186 as u64), mul64(splat64(4u64 as u64), cat_w(v167, R([vdupq_n_u32(0); 2]))))), v170);
								v194 = bsl_r(v170, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v192.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v168);
								v197 = v194;
								break 'b25;
							} else {
								v197 = v168;
								break 'b25;
							}
						}
						'b33: {
							v198 = v197;
							v199 = and_r(v14, v198);
							v200 = any(&v199);
							if v200 {
								'b35: {
									v202 = (fp as u64).wrapping_add(21004);
									v203 = (((v202 as u64)) as *const u32).read_unaligned();
									v204 = fla((fp as u64).wrapping_add(24064), 4);
									v437 = (fp as u64).wrapping_add(24064);
									v205 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v225 = 0u32;
										'l34: loop {
											v226 = fla((fp as u64).wrapping_add(34560), 4);
											v228 = ((v225 as u64)).wrapping_mul(8u64);
											v435 = v228.wrapping_shl(5u64 as u32);
											v229 = add64(v226, splat64(v435 as u64));
											v231 = i8b65cfe230d817dd(cx, fp.wrapping_add(36352), v199, v146, v167, v203.wrapping_add(v225));
											{ let v: R<4> = v231; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v435 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v200 {
												v244 = v225.wrapping_add(1u32);
												if v200 {
													if ((v244 < 4u32)) {
														v225 = v244;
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
								'b46: {
									v234 = fla((fp as u64).wrapping_add(34560), 4);
									v436 = (fp as u64).wrapping_add(34560);
									v235 = i418183ffeb9171e6(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v437);
									v236 = bsl_r(v199, v235, splat(if false { u32::MAX } else { 0 }));
									v237 = (fp as u64).wrapping_add(21008);
									v238 = (((v237 as u64)) as *const u32).read_unaligned();
									v239 = fla((fp as u64).wrapping_add(24576), 4);
									v440 = (fp as u64).wrapping_add(24576);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v252 = 0u32;
										'l45: loop {
											v254 = ((v252 as u64)).wrapping_mul(8u64);
											v439 = v254.wrapping_shl(5u64 as u32);
											v255 = add64(v234, splat64(v439 as u64));
											v257 = i8b65cfe230d817dd(cx, fp.wrapping_add(36352), v199, v146, v167, v238.wrapping_add(v252));
											{ let v: R<4> = v257; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v439 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v200 {
												v270 = v252.wrapping_add(1u32);
												if v200 {
													if ((v270 < 4u32)) {
														v252 = v270;
														continue 'l45;
													} else {
														break 'b46;
													}
												} else {
													break 'b46;
												}
											} else {
												break 'b46;
											}
										}
									} else {
										break 'b46;
									}
								}
								'b59: {
									v260 = i418183ffeb9171e6(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v440);
									v262 = bsl_r(v199, and_r(v260, v236), splat(if false { u32::MAX } else { 0 }));
									v263 = (fp as u64).wrapping_add(21012);
									v264 = (((v263 as u64)) as *const u32).read_unaligned();
									v265 = fla((fp as u64).wrapping_add(25088), 4);
									v443 = (fp as u64).wrapping_add(25088);
									core::ptr::copy((v72 as u64) as *const u8, (v205 as u64) as *mut u8, 176);
									if v200 {
										v278 = 0u32;
										'l58: loop {
											v280 = ((v278 as u64)).wrapping_mul(8u64);
											v442 = v280.wrapping_shl(5u64 as u32);
											v281 = add64(v234, splat64(v442 as u64));
											v283 = i8b65cfe230d817dd(cx, fp.wrapping_add(36352), v199, v146, v167, v264.wrapping_add(v278));
											{ let v: R<4> = v283; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v199, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(34560).wrapping_add((v442 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											if v200 {
												v292 = v278.wrapping_add(1u32);
												if v200 {
													if ((v292 < 4u32)) {
														v278 = v292;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v286 = i418183ffeb9171e6(cx, fp.wrapping_add(36352), v199, splat64(v205 as u64), splat(v151 as u32), v436, v443);
								v288 = bsl_r(v199, and_r(v286, v262), splat(if false { u32::MAX } else { 0 }));
								v209 = v288;
								break 'b33;
							} else {
								v209 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v210 = v209;
							v211 = bic_r(v14, v210);
							v212 = bsl_r(v211, splat(0u32 as u32), splat(1u32 as u32));
							v213 = (fp as u64).wrapping_add(26112);
							v214 = (fp as u64).wrapping_add(30720);
							i3781a9c4516f6cdc(cx, fp.wrapping_add(27648), v14, v212, a30, a31, a27, v213.wrapping_sub(v214));
							v219 = and_r(v197, ceq_r(v209, R([vdupq_n_u32(0); 2])));
							v220 = bic_r(v14, v219);
							v222 = ib34fede5257da79d(cx, fp.wrapping_add(27648), v14, bsl_r(v220, splat(4294967295u32 as u32), v167), a30, a31, a27);
							if ((v222 < v164)) {
								v302 = v222;
								break 'b42;
							} else {
								v302 = v164;
								break 'b42;
							}
						}
						'b55: {
							v303 = and_r(v14, v210);
							v304 = any(&v303);
							if v304 {
								v306 = fla((fp as u64).wrapping_add(25344), 4);
								v307 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(25344)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v308 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v307.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
								v311 = v308;
								break 'b55;
							} else {
								v311 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v313 = i461b9ce87551112e(cx, fp.wrapping_add(27648), v14, bsl_r(v211, splat(0u32 as u32), v311), a30, a31, a27);
							v314 = v165.wrapping_add(v313);
							if v304 {
								v316 = fla((fp as u64).wrapping_add(26112), 8);
								v317 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v319 = mul_r(splat(8u32 as u32), add_r(v166, v317));
								v322 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(0u32 as u32))));
								v324 = add64(splat64(v149 as u64), cat_w(v322, R([vdupq_n_u32(0); 2])));
								v325 = (fp as u64).wrapping_add(21000);
								v326 = (((v325 as u64)) as *const u32).read_unaligned();
								v327 = i8b65cfe230d817dd(cx, fp.wrapping_add(27648), v303, v146, v167, v326);
								{ let i = words2(v322); stj_u64(v303, v327, |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v332 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(1u32 as u32))));
								v334 = add64(splat64(v149 as u64), cat_w(v332, R([vdupq_n_u32(0); 2])));
								v335 = fla((fp as u64).wrapping_add(24064), 4);
								v336 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24064)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v332); stj_u64(v303, cat_w(v336, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v341 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(2u32 as u32))));
								v343 = add64(splat64(v149 as u64), cat_w(v341, R([vdupq_n_u32(0); 2])));
								v344 = fla((fp as u64).wrapping_add(24576), 4);
								v345 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24576)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v341); stj_u64(v303, cat_w(v345, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v350 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(3u32 as u32))));
								v352 = add64(splat64(v149 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
								v353 = fla((fp as u64).wrapping_add(25088), 4);
								v354 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(25088)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v350); stj_u64(v303, cat_w(v354, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v359 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(4u32 as u32))));
								v361 = add64(splat64(v149 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
								v362 = fla((fp as u64).wrapping_add(24192), 4);
								v363 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v359); stj_u64(v303, cat_w(v363, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v368 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(5u32 as u32))));
								v370 = add64(splat64(v149 as u64), cat_w(v368, R([vdupq_n_u32(0); 2])));
								v371 = fla((fp as u64).wrapping_add(24320), 4);
								v372 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v368); stj_u64(v303, cat_w(v372, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v377 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(6u32 as u32))));
								v379 = add64(splat64(v149 as u64), cat_w(v377, R([vdupq_n_u32(0); 2])));
								v380 = fla((fp as u64).wrapping_add(24704), 4);
								v381 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24704)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v377); stj_u64(v303, cat_w(v381, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v386 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v319, splat(7u32 as u32))));
								v388 = add64(splat64(v149 as u64), cat_w(v386, R([vdupq_n_u32(0); 2])));
								v389 = fla((fp as u64).wrapping_add(24832), 4);
								v390 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(24832)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let i = words2(v386); stj_u64(v303, cat_w(v390, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v395 = fla((fp as u64).wrapping_add(26116), 8);
						v396 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v397 = add_r(v166, v396);
						v398 = any(&v14);
						if v398 {
							v400 = v163.wrapping_add(a31);
							if v398 {
								if ((v400 < v160)) {
									(v163, v164, v165, v166) = (v400, v302, v314, v397);
									continue 'l19;
								} else {
									(v173, v174, v175) = (v302, v397, v314);
									break 'b20;
								}
							} else {
								(v173, v174, v175) = (v302, v397, v314);
								break 'b20;
							}
						} else {
							(v173, v174, v175) = (v302, v397, v314);
							break 'b20;
						}
					}
				} else {
					(v173, v174, v175) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v178 = cne_r(a30, splat(0u32 as u32));
			v179 = and_r(v14, v178);
			v180 = bic_r(v14, v179);
			v181 = any(&v180);
			if v181 {
				'b30: {
					v408 = v149.wrapping_add(336u64);
					if ((v173 != 4294967295u32)) {
						v412 = (fp as u64).wrapping_add(21000);
						v413 = (((v412 as u64)) as *const u32).read_unaligned();
						v414 = ia8bade4ff0fb73ad(cx, fp.wrapping_add(27648), v180, v146, v173, v413);
						v418 = v414;
						break 'b30;
					} else {
						v416 = (9223372036854775808u64 as i64);
						v418 = v416;
						break 'b30;
					}
				}
				(((v408 as u64)) as *mut i64).write_unaligned(v418);
				v420 = v149.wrapping_add(320u64);
				v422 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v174));
				(((v420 as u64)) as *mut u64).write_unaligned((l64(cat_w(v422, R([vdupq_n_u32(0); 2])))[last(&v180)] as u64));
				v425 = v149.wrapping_add(328u64);
				(((v425 as u64)) as *mut u64).write_unaligned((l64(cat_w(v174, R([vdupq_n_u32(0); 2])))[last(&v180)] as u64));
				v428 = v149.wrapping_add(344u64);
				(((v428 as u64)) as *mut u64).write_unaligned(((v175 as u64)));
				(((v98.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words2(v422)[last(&v180)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_terms_from`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i230de73d656ef0a5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(568u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `wv_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i233289217b2c50a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = ceq_r(a1, splat(2u32 as u32));
		v15 = and_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i9fc75b5a315f360d(cx, fp.wrapping_add(1536), v15, a0, a2, a3);
			(v21, v22) = (v15, v18);
			break 'b3;
		} else {
			(v21, v22) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v23 = bic_r(v0, v21);
		v24 = any(&v23);
		if v24 {
			'b9: {
				v27 = ceq_r(a1, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v34 = add_r(a3, splat(1u32 as u32));
					v37 = lda_u32_o(add64(add64(a0, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v39 = clt_r(v34, v37);
					v40 = bic_r(v28, v39);
					v42 = bsl_r(v28, bsl_r(v40, splat(4294967295u32 as u32), v34), v22);
					v43 = orr_r(v21, v28);
					(v46, v47) = (v43, v42);
					break 'b9;
				} else {
					(v46, v47) = (v21, v22);
					break 'b9;
				}
			}
			v48 = bic_r(v23, v46);
			v49 = bsl_r(v48, splat(4294967295u32 as u32), v47);
			v32 = v49;
			break 'b8;
		} else {
			v32 = v22;
			break 'b8;
		}
	}
	return v32;
}

/// `ch_lkey`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i237f5b98bf0de40f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v10 = cne_r(a4, splat(4294967295u32 as u32));
		v13 = and_r(v10, splat(if ((a5 < 64u32)) { u32::MAX } else { 0 }));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = 4u32.wrapping_mul(a5);
		v17 = add_r(a4, splat(v16 as u32));
		v20 = ldg_u32_o(base_on(&v14, 0u64.wrapping_add((a3 as u64))), ix_on(v14, v17), 1);
		v21 = any(&v15);
		if v21 {
			v23 = i59825c7f0e92974f(cx, fp.wrapping_add(10240), v15, a0, a1, a2, a5);
			v24 = bsl_r(v15, v23, v20);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	return v27;
}

/// `wv_wclaim`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i238b0cc08202b7d8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u64) -> u32 {
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v57: u32;
	let mut v37: bool;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v59: u32;
	let mut v62: u32;
	let mut v64: bool;
	let mut v67: bool;
	'b3: {
		v1 = k;
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a8).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v32.wrapping_shr(28u32 as u32) != 6u32)) {
			v57 = 4294967295u32;
			break 'b3;
		} else {
			v37 = i6ecacfc1ea93c695(cx, fp.wrapping_add(11264), v1, a1, a4, a6, a8, a9, a10, a11);
			if ((!v37)) {
				v57 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v41 = (((v24 as u64)) as *const u32).read_unaligned();
					v48 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v41.wrapping_mul(a8).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v49 = if309c8e2ef9f6961(cx, fp.wrapping_add(11264), v1, a1, v48, a9);
					v51 = (((a11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v53 = (((a11.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v54 = i0bb6aeffc6414fa5(cx, fp.wrapping_add(11264), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v49, v51, v53, a9, a10);
					v55 = (v54 != 4294967295u32);
					if v55 {
						v59 = id9a3bc5719d558ca(cx, fp.wrapping_add(11264), v1, a7, v54, 0u32);
						v62 = (((a7.wrapping_add(((v59 as u64))) as u64)) as *const u32).read_unaligned();
						v64 = (v62 == a8.wrapping_add(1u32));
						v67 = v64;
						break 'b8;
					} else {
						v67 = v55;
						break 'b8;
					}
				}
				if v67 {
					v57 = v54;
					break 'b3;
				} else {
					v57 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v57;
}

/// `wv_level`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23932d86237eff5e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v30: i64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<4>;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v339: u32;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v223: R<2>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v265: R<2>;
	let mut v270: R<2>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v279: R<4>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v289: R<4>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v311: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<4>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v333: R<2>;
	let mut v335: R<4>;
	let mut v336: R<4>;
	'b3: {
		v5 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v30 = 0i64;
		v31 = add64(a4, splat64(324u64 as u64));
		v32 = lda_u32(v31, v5);
		v39 = lda_u32_o(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v32, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
		v41 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v5);
		v46 = lda_u32_o(add64(a1, cat_w(add_r(v41, mul_r(splat(4u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v5);
		v50 = lda_u32_o(add64(a1, cat_w(add_r(v46, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v5);
		v51 = fla((fp as u64).wrapping_add(38912), 296);
		v52 = (l64(a0)[first(&v5) & 7] as u64);
		v54 = eq64(a0, splat64(v52 as u64));
		v55 = bic_r(v5, v54);
		v56 = (l64(a1)[first(&v5) & 7] as u64);
		v58 = eq64(a1, splat64(v56 as u64));
		v59 = bic_r(v5, v58);
		v60 = orr_r(v55, v59);
		v61 = (l64(a2)[first(&v5) & 7] as u64);
		v63 = eq64(a2, splat64(v61 as u64));
		v64 = bic_r(v5, v63);
		v65 = orr_r(v60, v64);
		v66 = (l64(a4)[first(&v5) & 7] as u64);
		v68 = eq64(a4, splat64(v66 as u64));
		v69 = bic_r(v5, v68);
		v70 = orr_r(v65, v69);
		v71 = (l64(a3)[first(&v5) & 7] as u64);
		v73 = eq64(a3, splat64(v71 as u64));
		v74 = bic_r(v5, v73);
		v75 = orr_r(v70, v74);
		v76 = any(&v75);
		if v76 {
			v78 = (fp as u64).wrapping_add(38912);
			v79 = (fp as u64).wrapping_add(77824);
			i9f4e127c9ee965e6(cx, fp.wrapping_add(58368), v5, a0, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v78.wrapping_sub(v79));
			break 'b3;
		} else {
			v83 = (fp as u64).wrapping_add(38912);
			v84 = (fp as u64).wrapping_add(77824);
			i3f10dcbdca618601(cx, fp.wrapping_add(58368), v5, v52, v56, v61, v66, v71, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v83.wrapping_sub(v84));
			break 'b3;
		}
	}
	v88 = fla((fp as u64).wrapping_add(8960), 296);
	cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(38912), &v5, 296);
	(v91, v92, v93, v94, v95) = (v5, 0u32, v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l4: loop {
		'b9: {
			v96 = any(&v91);
			if v96 {
				v102 = clt_r(splat(v92 as u32), v50);
				v103 = and_r(v91, v102);
				v104 = any(&v103);
				if v104 {
					'b14: {
						v107 = ia3072332fb79b6bf(cx, fp.wrapping_add(30720), v103, a1, v39, splat(v92 as u32));
						v109 = add64(a1, cat_w(v107, R([vdupq_n_u32(0); 2])));
						v110 = lda_u32(v109, v103);
						v111 = ceq_r(v110, splat(6u32 as u32));
						v114 = orr_r(v111, ceq_r(v110, splat(8u32 as u32)));
						v115 = and_r(v103, v114);
						v116 = orr_r(v93, v115);
						v117 = bic_r(v103, v116);
						v118 = any(&v117);
						if v118 {
							'b15: {
								v123 = add64(a1, cat_w(add_r(v107, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
								v124 = lda_u32(v123, v117);
								v125 = ceq_r(v124, splat(4294967295u32 as u32));
								v126 = v125;
								v127 = bic_r(v117, v126);
								v128 = any(&v127);
								if v128 {
									v137 = lda_u32(add64(a1, cat_w(add_r(v107, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v127);
									v140 = bsl_r(v127, cne_r(and_r(v137, splat(255u32 as u32)), splat(255u32 as u32)), v125);
									v143 = v140;
									break 'b15;
								} else {
									v143 = v125;
									break 'b15;
								}
							}
							'b20: {
								v144 = v143;
								v145 = bic_r(v117, v144);
								v146 = any(&v145);
								if v146 {
									v148 = lda_u32(v109, v145);
									v150 = bsl_r(v145, ceq_r(v148, splat(7u32 as u32)), v143);
									v153 = v150;
									break 'b20;
								} else {
									v153 = v143;
									break 'b20;
								}
							}
							v154 = v153;
							v155 = and_r(v117, v154);
							v156 = bic_r(v117, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v162 = lda_u32(add64(a1, cat_w(add_r(v107, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v156);
									v163 = i7baeab61bf5819cd(cx, fp.wrapping_add(30720), v156, a2, v162);
									v164 = ceq_r(v163, splat(4294967295u32 as u32));
									v165 = v164;
									v166 = bic_r(v156, v165);
									v167 = any(&v166);
									if v167 {
										v176 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v166);
										v178 = bsl_r(v166, ceq_r(v176, splat(4294967295u32 as u32)), v164);
										v181 = v178;
										break 'b25;
									} else {
										v181 = v164;
										break 'b25;
									}
								}
								'b28: {
									v182 = v181;
									v183 = bic_r(v156, v182);
									v184 = any(&v183);
									if v184 {
										v192 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v183);
										v194 = lda_u32(add64(a2, splat64(324u64 as u64)), v183);
										v200 = lda_u32(add64(a2, cat_w(add_r(add_r(v194, mul_r(splat(128u32 as u32), v192)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v183);
										v203 = bsl_r(v183, ceq_r(cne_r(v200, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v181);
										v206 = v203;
										break 'b28;
									} else {
										v206 = v181;
										break 'b28;
									}
								}
								v207 = v206;
								v208 = and_r(v156, v207);
								v209 = orr_r(v155, v208);
								v210 = bic_r(v156, v116);
								v211 = bic_r(v210, v209);
								v212 = any(&v211);
								if v212 {
									'b33: {
										v214 = lda_u32(v123, v211);
										v215 = add_r(splat(4u32 as u32), v214);
										v216 = lda_u32(v31, v211);
										v223 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v216, a5), v215))), R([vdupq_n_u32(0); 2]))), v211);
										v226 = add64(a1, cat_w(add_r(v107, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
										v227 = lda_u32(v226, v211);
										v231 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v227.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
										v232 = and_r(v211, v231);
										v233 = bic_r(v211, v231);
										v234 = any(&v232);
										if v234 {
											v237 = i5ca7bb0157efcb52(cx, fp.wrapping_add(30720), v232, a2, a3, v163);
											v240 = v237;
											break 'b33;
										} else {
											v240 = splat(v18 as u32);
											break 'b33;
										}
									}
									'b36: {
										v241 = bsl_r(v233, splat(4294967295u32 as u32), v240);
										v242 = ceq_r(v241, splat(4294967295u32 as u32));
										v245 = and_r(v242, cne_r(and_r(v223, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v246 = v245;
										v247 = and_r(v211, v246);
										v248 = any(&v247);
										if v248 {
											v250 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(30720), v247, a2, a3, v163);
											v252 = bsl_r(v247, cne_r(v250, splat(4294967295u32 as u32)), v245);
											v255 = v252;
											break 'b36;
										} else {
											v255 = v245;
											break 'b36;
										}
									}
									'b39: {
										v256 = v255;
										v257 = and_r(v211, v256);
										v258 = bic_r(v211, v256);
										v259 = any(&v257);
										if v259 {
											v261 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(30720), v257, a2, a3, v163);
											v262 = i63d4ed76c17fa5d3(cx, fp.wrapping_add(30720), v257, a2, a3, v163);
											v263 = lda_u64(a3, v257);
											v265 = lda_u32(add64(a3, splat64(32u64 as u64)), v257);
											v270 = lda_u32(add64(v263, mul64(cat_w(add_r(v265, v262), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v257);
											v271 = if7c502eb9662b5bd(cx, fp.wrapping_add(38912), v257, a0, v270);
											v273 = lda_u32(add64(v271, splat64(344u64 as u64)), v257);
											v275 = i1c2fea6ac2671c8c(cx, fp.wrapping_add(30720), v257, a0, a3, v261, v223, sub_r(v273, splat(1u32 as u32)));
											v276 = bsl_w(v257, v275, v94);
											v279 = v276;
											break 'b39;
										} else {
											v279 = v94;
											break 'b39;
										}
									}
									'b44: {
										v280 = any(&v258);
										if v280 {
											'b45: {
												v283 = cne_r(v241, splat(4294967295u32 as u32));
												v284 = and_r(v258, v283);
												v285 = bic_r(v258, v283);
												v286 = any(&v284);
												if v286 {
													v295 = lda_u64(a3, v284);
													v297 = lda_u32(add64(a3, splat64(32u64 as u64)), v284);
													v302 = lda_u32(add64(v295, mul64(cat_w(add_r(v297, v241), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v284);
													v303 = if7c502eb9662b5bd(cx, fp.wrapping_add(38912), v284, a0, v302);
													v305 = lda_u32(add64(v303, splat64(344u64 as u64)), v284);
													v307 = i155d2e55ed3cadb3(cx, fp.wrapping_add(30720), v284, v303, v223, sub_r(v305, splat(1u32 as u32)));
													v308 = bsl_w(v284, v307, v279);
													v311 = v308;
													break 'b45;
												} else {
													v311 = v279;
													break 'b45;
												}
											}
											v312 = any(&v285);
											if v312 {
												v314 = lda_u32(v226, v285);
												v316 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v314.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
												v317 = lda_u32(v31, v285);
												v324 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v317, a5), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v285);
												v326 = iad6eb7ed1515659a(cx, fp.wrapping_add(30720), v285, v88, a5, v163, v316, v324);
												v333 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v163), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v285);
												v335 = ieb52b72c7efd60e1(cx, fp.wrapping_add(30720), v285, a0, v326, v223, sub_r(v333, splat(1u32 as u32)));
												v336 = bsl_w(v285, v335, v311);
												v289 = v336;
												break 'b44;
											} else {
												v289 = v311;
												break 'b44;
											}
										} else {
											v289 = v279;
											break 'b44;
										}
									}
									v291 = lt64s(v95, v289);
									v292 = and_r(v211, v291);
									v293 = bsl_w(v292, v289, v95);
									(v131, v132) = (v289, v293);
									break 'b14;
								} else {
									(v131, v132) = (v94, v95);
									break 'b14;
								}
							} else {
								(v131, v132) = (v94, v95);
								break 'b14;
							}
						} else {
							(v131, v132) = (v94, v95);
							break 'b14;
						}
					}
					if v118 {
						v339 = v92.wrapping_add(1u32);
						(v91, v92, v93, v94, v95) = (v117, v339, v116, v131, v132);
						continue 'l4;
					} else {
						v98 = v132;
						break 'b9;
					}
				} else {
					v98 = v95;
					break 'b9;
				}
			} else {
				v98 = v95;
				break 'b9;
			}
		}
		return add64(v98, splat64((1i64 as i64) as u64));
	}
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i23eba748aa92acef(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i0ddc0a3c55fb1b84(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i240df7de5a951b33(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i3a39f0243cecf892(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i2412beebae999766(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v289: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i4c5e9a09f27d836d(cx, fp.wrapping_add(38912), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i84e02c29d92323da(cx, fp.wrapping_add(38912), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(12288), 384);
					v141 = fla((fp as u64).wrapping_add(24576), 384);
					v142 = (fp as u64).wrapping_add(24576);
					v143 = (fp as u64).wrapping_add(57344);
					i0fe57e9ecf0dca34(cx, fp.wrapping_add(38912), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v32, 384);
					v147 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12568), 384);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v159 = i94256fa14f289fee(cx, fp.wrapping_add(38912), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i16e5fbe44cdb2816(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = ie0ba4d27e637fb0c(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i16e5fbe44cdb2816(cx, fp.wrapping_add(38912), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i16e5fbe44cdb2816(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i84e02c29d92323da(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = i94256fa14f289fee(cx, fp.wrapping_add(38912), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i241d2e47bd23dfdf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v15: u32;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v36: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v154: i64;
	let mut v155: i64;
	let mut v156: i64;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v238: u64;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v255: u32;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v275: R<2>;
	let mut v273: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v32 = id2ce00dfd1cf4401(cx, fp.wrapping_add(4096), v1, a0, a2);
		if v32 {
			v34 = if50a652ae92c4d70(cx, fp.wrapping_add(4096), v1, a0, a1, a2, a3);
			v40 = v34;
			break 'b3;
		} else {
			'b6: {
				v36 = i497bae83f47c73af(cx, fp.wrapping_add(5120), v1, a0, a2);
				if ((((v36 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v45, v46, v47) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v45, v46, v47) = (v1, v6, v15);
					break 'b6;
				}
			}
			v48 = any(&v45);
			if v48 {
				v50 = a0.wrapping_add(8u64);
				v51 = (((v50 as u64)) as *const u64).read_unaligned();
				v52 = a0.wrapping_add(40u64);
				v53 = (((v50 as u64)) as *const u64).read_unaligned();
				v54 = i80016630e87012a0(cx, fp.wrapping_add(5120), v45, v51, v52, v53, splat(a2 as u32));
				(v57, v58, v59, v60) = (v45, v54, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v61 = any(&v57);
						if v61 {
							v72 = cne_r(v58, splat(4294967295u32 as u32));
							v73 = and_r(v57, v72);
							v74 = any(&v73);
							if v74 {
								v77 = ica2b692c3d245730(cx, fp.wrapping_add(5120), v73, a0, v58);
								v82 = ceq_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v77, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(26u32 as u32));
								v83 = and_r(v73, v82);
								v85 = ceq_r(v59, splat(0u32 as u32));
								v86 = bic_r(v83, v85);
								v88 = bsl_r(v83, bsl_r(v86, v60, v58), v60);
								v90 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
								v91 = bic_r(v73, v46);
								v92 = any(&v91);
								if v92 {
									v95 = i013528d7b241bf4d(cx, fp.wrapping_add(4096), v91, a0, a2, v58);
									(v57, v58, v59, v60) = (v91, v95, v90, v88);
									continue 'l9;
								} else {
									(v63, v64) = (v90, v88);
									break 'b14;
								}
							} else {
								(v63, v64) = (v59, v60);
								break 'b14;
							}
						} else {
							(v63, v64) = (v59, v60);
							break 'b14;
						}
					}
					'b19: {
						v65 = bic_r(v45, v46);
						v67 = cne_r(v63, splat(1u32 as u32));
						v68 = and_r(v65, v67);
						v69 = any(&v68);
						if v69 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v99 = bsl_r(v68, splat(5u32 as u32), splat(v47 as u32));
							v100 = orr_r(v46, v68);
							(v103, v104) = (v100, v99);
							break 'b19;
						} else {
							(v103, v104) = (v46, splat(v47 as u32));
							break 'b19;
						}
					}
					v105 = bic_r(v65, v103);
					v106 = any(&v105);
					if v106 {
						'b24: {
							v108 = i08fdd13c864a36a7(cx, fp.wrapping_add(4096), v105, a0, v64, 29u32);
							v110 = cne_r(v108, splat(4294967295u32 as u32));
							v111 = and_r(v105, v110);
							v112 = any(&v111);
							if v112 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(v64)[last(&v111)] as u32));
								v116 = bsl_r(v111, splat(6u32 as u32), v104);
								v117 = orr_r(v103, v111);
								(v120, v121) = (v117, v116);
								break 'b24;
							} else {
								(v120, v121) = (v103, v104);
								break 'b24;
							}
						}
						v122 = bic_r(v105, v120);
						v123 = any(&v122);
						if v123 {
							'b29: {
								v125 = i61a87dcbded86f79(cx, fp.wrapping_add(4096), v122, a0, a2, 28u32);
								v127 = cne_r(v125, splat(4294967295u32 as u32));
								v128 = and_r(v122, v127);
								v129 = any(&v128);
								if v129 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v133 = bsl_r(v128, splat(7u32 as u32), v121);
									v134 = orr_r(v120, v128);
									(v137, v138) = (v134, v133);
									break 'b29;
								} else {
									(v137, v138) = (v120, v121);
									break 'b29;
								}
							}
							v139 = bic_r(v122, v137);
							v140 = any(&v139);
							if v140 {
								v142 = (fp as u64).wrapping_add(1792);
								v143 = i3418e53e129b6304(cx, fp.wrapping_add(4096), v139, a0, v64, v142, a3);
								v145 = cne_r(v143, splat(4294967295u32 as u32));
								v146 = and_r(v139, v145);
								v147 = bsl_r(v146, v143, v138);
								v148 = orr_r(v137, v146);
								v149 = bic_r(v139, v148);
								v150 = any(&v149);
								if v150 {
									'b36: {
										v154 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
										v155 = (a2 as i64);
										v156 = (((v142 as u64)) as *const i64).read_unaligned();
										i24605fd51cb7f234(cx, fp.wrapping_add(4096), v149, a1, 0u32, splat64(v154 as u64), splat64(v155 as u64), splat64(v156 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v158 = i08fdd13c864a36a7(cx, fp.wrapping_add(4096), v149, a0, v64, 30u32);
										v160 = cne_r(v158, splat(4294967295u32 as u32));
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = if2eb993f86645369(cx, fp.wrapping_add(4096), v161, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v158, a3);
											v167 = cne_r(v165, splat(4294967295u32 as u32));
											v168 = and_r(v161, v167);
											v169 = bsl_r(v168, v165, v147);
											v170 = orr_r(v148, v168);
											(v173, v174) = (v170, v169);
											break 'b36;
										} else {
											(v173, v174) = (v148, v147);
											break 'b36;
										}
									}
									v175 = bic_r(v149, v173);
									v176 = any(&v175);
									if v176 {
										v178 = i61a87dcbded86f79(cx, fp.wrapping_add(4096), v175, a0, a2, 27u32);
										v180 = ceq_r(v178, splat(4294967295u32 as u32));
										v181 = and_r(v175, v180);
										v182 = bsl_r(v181, splat(4294967295u32 as u32), v174);
										v183 = orr_r(v173, v181);
										v184 = bic_r(v175, v183);
										v185 = any(&v184);
										if v185 {
											'b43: {
												v188 = ica2b692c3d245730(cx, fp.wrapping_add(5120), v184, a0, v178);
												v191 = cne_r(and_r(v188, splat(65535u32 as u32)), splat(23u32 as u32));
												v192 = and_r(v184, v191);
												v193 = any(&v192);
												if v193 {
													(((a3 as u64)) as *mut u32).write_unaligned((words2(v178)[last(&v192)] as u32));
													v197 = bsl_r(v192, splat(8u32 as u32), v182);
													v198 = orr_r(v183, v192);
													(v201, v202) = (v198, v197);
													break 'b43;
												} else {
													(v201, v202) = (v183, v182);
													break 'b43;
												}
											}
											v203 = bic_r(v184, v201);
											v204 = any(&v203);
											if v204 {
												v206 = (((v50 as u64)) as *const u64).read_unaligned();
												v207 = (((v50 as u64)) as *const u64).read_unaligned();
												v208 = i80016630e87012a0(cx, fp.wrapping_add(5120), v203, v206, v52, v207, v178);
												(v211, v212, v213, v214, v215) = (v203, v208, v201, splat((0i64 as i32) as u32), v202);
												'l46: loop {
													'b51: {
														v216 = any(&v211);
														if v216 {
															v224 = cne_r(v212, splat(4294967295u32 as u32));
															v225 = and_r(v211, v224);
															v226 = any(&v225);
															if v226 {
																'b56: {
																	v229 = i5c3e171c94664ca5(cx, fp.wrapping_add(4096), v225, a0, v212);
																	v231 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
																	v232 = and_r(v225, v231);
																	v233 = bic_r(v225, v232);
																	v234 = bic_r(v233, v213);
																	v235 = any(&v234);
																	if v235 {
																		v238 = (fp as u64).wrapping_add(3072);
																		v239 = i312083bacff3e7fb(cx, fp.wrapping_add(4096), v234, a0, a1, splat(a2 as u32), v214, splat((-1i64 as i32) as u32), v212, v238, a3);
																		v241 = cne_r(v239, splat(4294967295u32 as u32));
																		v242 = and_r(v234, v241);
																		v243 = bsl_r(v242, v239, v215);
																		v244 = orr_r(v213, v242);
																		v245 = bic_r(v234, v244);
																		v246 = any(&v245);
																		if v246 {
																			'b61: {
																				v255 = (((v238 as u64)) as *const u32).read_unaligned();
																				if ((v255 != 4294967295u32)) {
																					v259 = (((v238 as u64)) as *const u32).read_unaligned();
																					v260 = i377b2b4068e6d662(cx, fp.wrapping_add(4096), v245, a0, a1, splat(a2 as u32), v214, splat(v259 as u32), a3);
																					v262 = cne_r(v260, splat(4294967295u32 as u32));
																					v263 = and_r(v245, v262);
																					v264 = bsl_r(v263, v260, v243);
																					v265 = orr_r(v244, v263);
																					v266 = bic_r(v245, v265);
																					(v269, v270, v271) = (v266, v265, v264);
																					break 'b61;
																				} else {
																					(v269, v270, v271) = (v245, v244, v243);
																					break 'b61;
																				}
																			}
																			v273 = bsl_r(v269, add_r(v214, splat((1i64 as i32) as u32)), v214);
																			(v249, v250, v251) = (v270, v273, v271);
																			break 'b56;
																		} else {
																			(v249, v250, v251) = (v244, v214, v243);
																			break 'b56;
																		}
																	} else {
																		(v249, v250, v251) = (v213, v214, v215);
																		break 'b56;
																	}
																}
																v252 = bic_r(v225, v249);
																v253 = any(&v252);
																if v253 {
																	v275 = i3c1f9146381a6ed2(cx, fp.wrapping_add(4096), v252, a0, v178, v212);
																	(v211, v212, v213, v214, v215) = (v252, v275, v249, v250, v251);
																	continue 'l46;
																} else {
																	(v218, v219) = (v249, v251);
																	break 'b51;
																}
															} else {
																(v218, v219) = (v213, v215);
																break 'b51;
															}
														} else {
															(v218, v219) = (v213, v215);
															break 'b51;
														}
													}
													v220 = bic_r(v203, v218);
													v221 = bsl_r(v220, splat(4294967295u32 as u32), v219);
													v40 = v221;
													break 'b3;
												}
											} else {
												v40 = v202;
												break 'b3;
											}
										} else {
											v40 = v182;
											break 'b3;
										}
									} else {
										v40 = v174;
										break 'b3;
									}
								} else {
									v40 = v147;
									break 'b3;
								}
							} else {
								v40 = v138;
								break 'b3;
							}
						} else {
							v40 = v121;
							break 'b3;
						}
					} else {
						v40 = v104;
						break 'b3;
					}
				}
			} else {
				v40 = splat(v47 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `k0_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24605fd51cb7f234(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v26: bool;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v76: u64;
	let mut v77: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: i32;
	let mut v99: u64;
	let mut v107: u32;
	'b5: {
		v1 = k;
		v26 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v26 {
			v28 = a0.wrapping_add(36u64);
			v29 = (a1 as u64);
			v30 = v29.wrapping_mul(4u64);
			v31 = v28.wrapping_add(v30);
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			if ((v32 != 4294967295u32)) {
				'b8: {
					v36 = (fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 36);
					(((v36 as u64)) as *mut u32).write_unaligned(3u32);
					v39 = (fp as u64).wrapping_add(3332);
					(((v39 as u64)) as *mut u32).write_unaligned(6u32);
					v41 = (fp as u64).wrapping_add(3336);
					(((v41 as u64)) as *mut u32).write_unaligned(6u32);
					v43 = (fp as u64).wrapping_add(3340);
					(((v43 as u64)) as *mut u32).write_unaligned(3u32);
					v45 = (fp as u64).wrapping_add(3344);
					(((v45 as u64)) as *mut u32).write_unaligned(3u32);
					v47 = (fp as u64).wrapping_add(3348);
					(((v47 as u64)) as *mut u32).write_unaligned(3u32);
					v49 = (fp as u64).wrapping_add(3352);
					(((v49 as u64)) as *mut u32).write_unaligned(2u32);
					v51 = (fp as u64).wrapping_add(3356);
					(((v51 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (fp as u64).wrapping_add(3360);
					(((v53 as u64)) as *mut u32).write_unaligned(6u32);
					v56 = (((v36.wrapping_add(v30) as u64)) as *const u32).read_unaligned();
					v57 = a0.wrapping_add(72u64);
					v59 = v57.wrapping_add(v29.wrapping_mul(8u64));
					v60 = (((v59 as u64)) as *const u64).read_unaligned();
					v61 = (((v31 as u64)) as *const u32).read_unaligned();
					i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v60, v61, 0u32, a2);
					v63 = (((v59 as u64)) as *const u64).read_unaligned();
					v64 = (((v31 as u64)) as *const u32).read_unaligned();
					i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v63, v64, 1u32, a3);
					if ((v56 > 2u32)) {
						v76 = (((v59 as u64)) as *const u64).read_unaligned();
						v77 = (((v31 as u64)) as *const u32).read_unaligned();
						i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v76, v77, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v56 > 3u32)) {
						v83 = (((v59 as u64)) as *const u64).read_unaligned();
						v84 = (((v31 as u64)) as *const u32).read_unaligned();
						i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v83, v84, 3u32, a5);
						v86 = (((v59 as u64)) as *const u64).read_unaligned();
						v87 = (((v31 as u64)) as *const u32).read_unaligned();
						i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v86, v87, 4u32, a6);
						v89 = (((v59 as u64)) as *const u64).read_unaligned();
						v90 = (((v31 as u64)) as *const u32).read_unaligned();
						i8703f94b54b861f8(cx, fp.wrapping_add(3072), v1, v89, v90, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v94 = (((v59 as u64)) as *const u64).read_unaligned();
				v95 = (((v31 as u64)) as *const u32).read_unaligned();
				v97 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v99 = (((v94.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v94.wrapping_add(((v99.wrapping_add(4u64.wrapping_mul(((v95 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned(v97);
				i30183cab8105f84d(cx, fp.wrapping_add(4608), v1, v94, v95, v97);
				v107 = (((v31 as u64)) as *const u32).read_unaligned();
				(((v31 as u64)) as *mut u32).write_unaligned(v107.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v71 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v72 = (((v71 as u64)) as *const u32).read_unaligned();
	(((v71 as u64)) as *mut u32).write_unaligned(v72.wrapping_add(1u32));
	return ;
}

/// `wv_adder`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24ae4739b9d50461(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = i15e3c223888abed2(cx, fp.wrapping_add(2048), v37, a0, a1, v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i24b0fde3297d8513(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(184u64 as u64));
			v22 = lda_u32(v21, v0);
			v24 = ceq_r(v22, splat(4294967295u32 as u32));
			v25 = and_r(v0, v24);
			v26 = bic_r(v0, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((fp as u64).wrapping_add(8192), 384);
					v34 = lda_u32(v21, v26);
					v35 = fla((fp as u64).wrapping_add(20480), 384);
					v36 = (l64(a0)[first(&v26) & 7] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words2(v34)[first(&v26) & 7] as u32);
						v44 = (fp as u64).wrapping_add(20480);
						v45 = (fp as u64).wrapping_add(65536);
						i7924c5dd9e25e76a(cx, fp.wrapping_add(33792), v26, a0, v43, 0u32, a1, 1u32, a2, v44.wrapping_sub(v45));
						break 'b8;
					} else {
						v49 = (words2(v34)[first(&v26) & 7] as u32);
						v50 = (fp as u64).wrapping_add(20480);
						v51 = (fp as u64).wrapping_add(65536);
						i199bd405137da707(cx, fp.wrapping_add(33792), v26, v36, v49, 0u32, a1, 1u32, a2, v50.wrapping_sub(v51));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v26, 384);
				v56 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v26, v33);
				(v58, v59, v60, v61) = (v26, v56, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v62 = any(&v58);
						if v62 {
							v70 = cne_r(v59, splat(4294967295u32 as u32));
							v71 = and_r(v58, v70);
							v72 = any(&v71);
							if v72 {
								'b17: {
									v75 = lda_u32(v21, v71);
									v76 = ieb52b72c7efd60e1(cx, fp.wrapping_add(33792), v71, a0, v75, v59, splat(2u32 as u32));
									v77 = eq64(v76, a3);
									v78 = v77;
									v79 = and_r(v71, v78);
									v80 = any(&v79);
									if v80 {
										v83 = lda_u32(v21, v79);
										v84 = ieb52b72c7efd60e1(cx, fp.wrapping_add(33792), v79, a0, v83, v59, splat(3u32 as u32));
										v86 = bsl_r(v79, eq64(v84, a4), v77);
										v89 = v86;
										break 'b17;
									} else {
										v89 = v77;
										break 'b17;
									}
								}
								'b20: {
									v90 = v89;
									v91 = and_r(v71, v90);
									v92 = any(&v91);
									if v92 {
										v94 = lda_u32(v21, v91);
										v95 = ieb52b72c7efd60e1(cx, fp.wrapping_add(33792), v91, a0, v94, v59, splat(4u32 as u32));
										v97 = bsl_r(v91, eq64(v95, a5), v89);
										v100 = v97;
										break 'b20;
									} else {
										v100 = v89;
										break 'b20;
									}
								}
								'b23: {
									v101 = v100;
									v102 = and_r(v71, v101);
									v103 = any(&v102);
									if v103 {
										v105 = lda_u32(v21, v102);
										v106 = ieb52b72c7efd60e1(cx, fp.wrapping_add(33792), v102, a0, v105, v59, splat(5u32 as u32));
										v108 = bsl_r(v102, (lo::<2, 4>(v106)), v60);
										v109 = orr_r(v61, v102);
										(v112, v113) = (v109, v108);
										break 'b23;
									} else {
										(v112, v113) = (v61, v60);
										break 'b23;
									}
								}
								v114 = bic_r(v71, v112);
								v115 = any(&v114);
								if v115 {
									v117 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v114, v33);
									(v58, v59, v60, v61) = (v114, v117, v113, v112);
									continue 'l9;
								} else {
									(v64, v65) = (v112, v113);
									break 'b14;
								}
							} else {
								(v64, v65) = (v61, v60);
								break 'b14;
							}
						} else {
							(v64, v65) = (v61, v60);
							break 'b14;
						}
					}
					v66 = bic_r(v26, v64);
					v67 = bsl_r(v66, splat(4294967295u32 as u32), v65);
					v31 = v67;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i5988e2cd0ce8dbfb(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

