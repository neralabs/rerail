//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_index`, called.
pub(super) unsafe extern "C" fn i9cc9a44185b7eecc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: i32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v18: R<2>;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v121: bool;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v131: u64;
	let mut v189: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<4>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v170: R<4>;
	let mut v225: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v322: u64;
	let mut v324: R<2>;
	let mut v177: u32;
	let mut v232: R<4>;
	let mut v233: R<4>;
	let mut v237: u8;
	let mut v239: bool;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: u64;
	let mut v341: R<2>;
	let mut v251: R<2>;
	let mut v258: R<2>;
	let mut v256: R<2>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v281: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v289: R<2>;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v300: R<2>;
	let mut v303: u64;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v311: R<2>;
	let mut v314: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = ifc01423834167d0b(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1[0], a1[1]);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<2, 4>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v67 = bsl_r(v62, v66, v59);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v62, v69);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v53);
				v72 = orr_r(v54, v70);
				v73 = bic_r(v62, v72);
				v75 = ceq_r(v67, splat(4294967295u32 as u32));
				v76 = and_r(v73, v75);
				(v79, v80, v81, v82) = (v72, v76, v67, v71);
				break 'b4;
			} else {
				(v79, v80, v81, v82) = (v54, v23, v59, v53);
				break 'b4;
			}
		}
		'b7: {
			v83 = bic_r(v50, v79);
			v84 = bic_r(v83, v80);
			v85 = any(&v84);
			if v85 {
				v88 = { let c0: R<2> = sub_r(v81, splat(1u32 as u32)); i68d7264aa26c5a66(cx, fp.wrapping_add(4608), v84[0], v84[1], a0, c0[0], c0[1], a1[0], a1[1]) };
				v89 = v88;
				v90 = and_r(v84, v89);
				v91 = orr_r(v79, v90);
				v92 = bic_r(v84, v91);
				v93 = bic_r(v92, v80);
				v96 = bsl_r(v93, and_r(add_r(v51, splat(1u32 as u32)), splat(v46 as u32)), v51);
				(v99, v100) = (v91, v96);
				break 'b7;
			} else {
				(v99, v100) = (v79, v51);
				break 'b7;
			}
		}
		v101 = bic_r(v50, v99);
		v102 = any(&v101);
		if v102 {
			(v50, v51, v52, v53, v54) = (v101, v100, v59, v82, v99);
			continue 'l1;
		} else {
			'b14: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 2]));
				stg_u32_o((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))) as *mut u8, v107, 1, v18, v100);
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v115 {
						if ((0u32 < v118)) {
							(v123, v124, v125, v126) = (0u32, splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
							'l19: loop {
								'b27: {
									v131 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v123)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v131 == 0u64)) {
										(v139, v140, v141) = (v124, v125, v126);
										break 'b27;
									} else {
										if v115 {
											v145 = (v131 as u64);
											v146 = a0.wrapping_add(v145);
											v147 = ie1691c7da75cbff1(cx, fp.wrapping_add(4608), v114[0], v114[1], a0, a1[0], a1[1], v123);
											v155 = bsl_r(v114, and_r((lo::<2, 4>(shr64(mul64(v147, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v124);
											v158 = add64(splat64(v146 as u64), mul64(cat_w(v155, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v160 = { let a = at(0u64.wrapping_add((v146 as u64)), v155, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v114); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v161 = bsl_r(v114, v160, v125);
											v162 = (v145 as u64);
											v170 = bsl_w(v114, splat64(v162.wrapping_add(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64) as u64), v126);
											sta_u32(add64(splat64(a0 as u64), add64(v170, v108)), v114, v161);
											(v139, v140, v141) = (v155, v161, v170);
											break 'b27;
										} else {
											(v139, v140, v141) = (v124, v125, v126);
											break 'b27;
										}
									}
								}
								if v115 {
									v177 = v123.wrapping_add(1u32);
									if v115 {
										if ((v177 < v118)) {
											(v123, v124, v125, v126) = (v177, v139, v140, v141);
											continue 'l19;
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
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v121 = any(&v18);
			if v121 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v189)) {
								(v225, v226, v227, v228, v229, v230, v231) = (0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
								'l36: loop {
									'b44: {
										v232 = ie1691c7da75cbff1(cx, fp.wrapping_add(4608), v18[0], v18[1], a0, a1[0], a1[1], v225);
										v233 = v232;
										v237 = (((a0.wrapping_add(((376u32.wrapping_add(v225) as u64))) as u64)) as *const u8).read_unaligned();
										v239 = (((v237 as u32)) == 1u32);
										v240 = v233;
										v242 = eor_r(v240, splat64(9223372036854775808u64 as u64));
										if v239 {
											v251 = bsl_r(v18, (lo::<2, 4>(v242)), v226);
											v258 = v251;
											break 'b44;
										} else {
											v256 = bsl_r(v18, eor_r(((lo::<2, 4>(v240))), splat(2147483648u32 as u32)), v226);
											v258 = v256;
											break 'b44;
										}
									}
									'b47: {
										if v239 {
											v262 = bsl_r(v18, (lo::<2, 4>(shr64(v242, (32u64 as u32) % 64))), v227);
											v266 = v262;
											break 'b47;
										} else {
											v264 = bsl_r(v18, splat(0u32 as u32), v227);
											v266 = v264;
											break 'b47;
										}
									}
									'b50: {
										v267 = a0.wrapping_add(776u64);
										v270 = v267.wrapping_add(((16u32.wrapping_mul(v225) as u64)));
										v271 = { let a = [(v270 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v272 = bsl_r(v18, v271, v228);
										v274 = clt_r(v258, v272);
										v275 = and_r(v18, v274);
										v276 = any(&v275);
										if v276 {
											{ let b = bits(&v275); let xs = words2(v258); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v281 = v270.wrapping_add(4u64);
										v282 = { let a = [(v281 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v283 = bsl_r(v18, v282, v229);
										v285 = cgt_r(v258, v283);
										v286 = and_r(v18, v285);
										v287 = any(&v286);
										if v287 {
											{ let b = bits(&v286); let xs = words2(v258); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v292 = v270.wrapping_add(8u64);
										v293 = { let a = [(v292 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v294 = bsl_r(v18, v293, v230);
										v296 = clt_r(v266, v294);
										v297 = and_r(v18, v296);
										v298 = any(&v297);
										if v298 {
											{ let b = bits(&v297); let xs = words2(v266); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v292 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v303 = v270.wrapping_add(12u64);
										v304 = { let a = [(v303 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v305 = bsl_r(v18, v304, v231);
										v307 = cgt_r(v266, v305);
										v308 = and_r(v18, v307);
										v309 = any(&v308);
										if v309 {
											{ let b = bits(&v308); let xs = words2(v266); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v303 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v121 {
										v314 = v225.wrapping_add(1u32);
										if v121 {
											if ((v314 < v189)) {
												(v225, v226, v227, v228, v229, v230, v231) = (v314, v258, v266, v272, v283, v294, v305);
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v193 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v195 = a0.wrapping_add(((v193 as u64)));
					v198 = add64(splat64(v195 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v200 = { let a = at(0u64.wrapping_add((v195 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v203 = v200;
					v204 = ceq_r(v203, splat((0i64 as i32) as u32));
					v207 = and_r(v204, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v208 = bic_r(v18, v207);
					v209 = bsl_r(v208, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v210 = cne_r(v203, splat((0i64 as i32) as u32));
					v214 = and_r(v210, ceq_r(add_r(v203, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v215 = bic_r(v18, v214);
					v219 = sub_r(v209, bsl_r(v215, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v221 = cne_r(v219, splat((0i64 as i32) as u32));
					v222 = and_r(v18, v221);
					v223 = any(&v222);
					if v223 {
						v322 = a0.wrapping_add(644u64);
						{ let a = [(v322 as u64); 8]; let xs = words2(v219); let ys = [0; 8]; let b = bits(&v222); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v328 = mul64(v40, splat64(((a2 as u64)) as u64));
				v329 = a0.wrapping_add(636u64);
				v330 = lo::<2, 4>(v328);
				v331 = { let a = [(v329 as u64); 8]; let xs = words2(v330); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v334 = clt_r(add_r(v331, v330), v331);
				v335 = bic_r(v18, v334);
				v336 = bsl_r(v335, splat(0u32 as u32), splat(1u32 as u32));
				v337 = a0.wrapping_add(640u64);
				{ let a = [(v337 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v328, (32u64 as u32) % 64))), v336)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe extern "C" fn i9d08a2749b2550ec(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `wave_source_count_inner`, called.
pub(super) unsafe extern "C" fn i9d187df2e032c9b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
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
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<2>;
	let mut v156: u32;
	let mut v160: R<2>;
	let mut v162: R<4>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(24576), v10[0], v10[1]);
	v60 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v10[0], v10[1], a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v10[0], v10[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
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
			v95 = (fp as u64).wrapping_add(19712);
			v96 = v71.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v10[0], v10[1], v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v10[0], v10[1], v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (fp as u64).wrapping_add(21248);
			i93a820c1c2c08525(cx, fp.wrapping_add(24576), v10[0], v10[1], v71, v98, v101, 8u32, v103, v105);
			v108 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = ibbb3d4af87395426(cx, fp.wrapping_add(24576), v122[0], v122[1], v127, v133, v130, v113[0], v113[1], v134, 1u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v152);
					v154 = ic806a120e0965eb4(cx, fp.wrapping_add(24576), v140[0], v140[1], v57, v127, v146, v149, v151, v153, v95, v130, v113[0], v113[1], v135[0], v135[1], 1u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(268435456u32 as u32), v154));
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

/// `clif_tape_end_of`, called.
pub(super) unsafe extern "C" fn i9d194d100fca7650(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iabb484080b4572cd(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i5793ec6c16195f48(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `phase_open`, called.
pub(super) unsafe extern "C" fn i9d7ea00a2248c9ac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let k = R([k_0, k_1]);
	let mut v13: R<2>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v60: u64;
	let mut v64: u8;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u8;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v107: u32;
	let mut v109: bool;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v140: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v111: u32;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v188: bool;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v219: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: u32;
	let mut v238: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v258: u32;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: R<2>;
	let mut v278: u64;
	let mut v276: bool;
	let mut v284: bool;
	'b4: {
		v13 = k;
		v41 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a1 as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v53 = v50.wrapping_sub(v52);
		if ((0u32 < v48)) {
			v56 = 0u32;
			'l3: loop {
				'b9: {
					v57 = (fp as u64).wrapping_add(13824);
					v60 = v57.wrapping_add((((v56 as u64)).wrapping_mul(4u64)));
					v64 = (((v41.wrapping_add(((32u32.wrapping_add(v56) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v64 as u32)) == 1u32)) {
						v107 = 8u32;
						break 'b9;
					} else {
						v107 = 65540u32;
						break 'b9;
					}
				}
				(((v60 as u64)) as *mut u32).write_unaligned(v107);
				v109 = any(&v13);
				if v109 {
					v111 = v56.wrapping_add(1u32);
					if v109 {
						if ((v111 < v48)) {
							v56 = v111;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v68 = (fp as u64).wrapping_add(15872);
	core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 24);
	(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
	v71 = (fp as u64).wrapping_add(15876);
	(((v71 as u64)) as *mut u32).write_unaligned(8u32);
	v73 = (fp as u64).wrapping_add(15880);
	(((v73 as u64)) as *mut u32).write_unaligned(4u32);
	v75 = (fp as u64).wrapping_add(15884);
	(((v75 as u64)) as *mut u32).write_unaligned(4u32);
	v77 = (fp as u64).wrapping_add(15888);
	(((v77 as u64)) as *mut u32).write_unaligned(4u32);
	v79 = (fp as u64).wrapping_add(15892);
	(((v79 as u64)) as *mut u32).write_unaligned(4u32);
	v81 = (fp as u64).wrapping_add(16640);
	core::ptr::write_bytes((v81 as u64) as *mut u8, 0, 8);
	(((v81 as u64)) as *mut u32).write_unaligned(65540u32);
	v84 = (fp as u64).wrapping_add(16644);
	(((v84 as u64)) as *mut u32).write_unaligned(4u32);
	v86 = (fp as u64).wrapping_add(13824);
	v88 = (((v41.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v90 = id1fcc618511dce46(cx, fp.wrapping_add(25600), v13[0], v13[1], a2, a5, 1u32, v86, v48, ((v88 as u32)), v52);
	v91 = id1fcc618511dce46(cx, fp.wrapping_add(25600), v13[0], v13[1], a2, a5, 1u32, v68, 6u32, 0u32, v50);
	v92 = id1fcc618511dce46(cx, fp.wrapping_add(25600), v13[0], v13[1], a2, a5, 1u32, v81, 2u32, 0u32, v53);
	v93 = ceq_r(v90, splat(4294967295u32 as u32));
	v95 = orr_r(v93, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = orr_r(v95, ceq_r(v92, splat(4294967295u32 as u32)));
	v99 = and_r(v13, v98);
	v100 = bic_r(v13, v99);
	v101 = any(&v100);
	if v101 {
		'b14: {
			if ((v44 != 4294967295u32)) {
				v122 = (fp as u64).wrapping_add(20224);
				i3d45c4a6f9b2e87e(cx, fp.wrapping_add(25600), v100[0], v100[1], a0, v44);
				v124 = (fp as u64).wrapping_add(34304);
				core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 80);
				v127 = (((v122.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v128 = ie1a04c412fb097b9(cx, fp.wrapping_add(25600), v100[0], v100[1], a0, v44);
				v130 = (((v128.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v131 = (v130 as u32);
				v132 = add_r(v90, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v132, 1, v100, splat(v127 as u32));
				v136 = add_r(v90, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v136, 1, v100, splat(v44 as u32));
				v140 = add_r(v90, splat(144u32 as u32));
				v142 = add64(splat64(a2 as u64), cat_w(v140, R([vdupq_n_u32(0); 2])));
				stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v140, 1, v100, splat64(((v131 as i64)) as u64));
				v145 = add_r(v90, splat(4u32 as u32));
				v147 = add64(splat64(a2 as u64), cat_w(v145, R([vdupq_n_u32(0); 2])));
				v148 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v145), 1);
				{ let i = words2(v145); stj_u32(v100, orr_r(v148, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v153 = (fp as u64).wrapping_add(17664);
			i4faca9d74034b983(cx, fp.wrapping_add(25600), v100[0], v100[1], a0);
			v155 = (fp as u64).wrapping_add(40960);
			core::ptr::copy((v155 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
			v157 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = icc371d5e157f98e5(cx, fp.wrapping_add(25600), v100[0], v100[1], a2, a5, 1u32, v90[0], v90[1], v157, true);
			v159 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
			v160 = v159;
			v161 = bic_r(v100, v160);
			v162 = any(&v161);
			if v162 {
				v164 = icc371d5e157f98e5(cx, fp.wrapping_add(25600), v161[0], v161[1], a2, a5, 1u32, v91[0], v91[1], 0u32, false);
				v166 = bsl_r(v161, ceq_r(v164, R([vdupq_n_u32(0); 2])), v159);
				v169 = v166;
				break 'b21;
			} else {
				v169 = v159;
				break 'b21;
			}
		}
		'b24: {
			v170 = v169;
			v171 = bic_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = icc371d5e157f98e5(cx, fp.wrapping_add(25600), v171[0], v171[1], a2, a5, 1u32, v92[0], v92[1], 0u32, false);
				v176 = bsl_r(v171, ceq_r(v174, R([vdupq_n_u32(0); 2])), v169);
				v179 = v176;
				break 'b24;
			} else {
				v179 = v169;
				break 'b24;
			}
		}
		v180 = v179;
		v181 = and_r(v100, v180);
		v182 = orr_r(v99, v181);
		v183 = bic_r(v100, v182);
		v184 = any(&v183);
		if v184 {
			'b29: {
				v187 = (((v41.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v188 = (v187 != 0u32);
				v189 = (!v188);
				if v189 {
					v192 = icd331a5cfef8b483(cx, fp.wrapping_add(25600), v183[0], v183[1], a2, a5, 1u32, v90[0], v90[1], v52);
					v193 = ceq_r(v192, R([vdupq_n_u32(0); 2]));
					v196 = v193;
					break 'b29;
				} else {
					v196 = splat(if v189 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v197 = v196;
				v198 = bic_r(v183, v197);
				v199 = any(&v198);
				if v199 {
					v201 = icd331a5cfef8b483(cx, fp.wrapping_add(25600), v198[0], v198[1], a2, a5, 1u32, v92[0], v92[1], v53);
					v203 = bsl_r(v198, ceq_r(v201, R([vdupq_n_u32(0); 2])), v196);
					v206 = v203;
					break 'b32;
				} else {
					v206 = v196;
					break 'b32;
				}
			}
			v207 = v206;
			v208 = and_r(v183, v207);
			v209 = orr_r(v182, v208);
			v210 = bic_r(v183, v209);
			v211 = any(&v210);
			if v211 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v219 = a2.wrapping_add(336u64);
					(((v219 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 2])))[last(&v210)] as u64));
					v222 = a2.wrapping_add(344u64);
					(((v222 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 2])))[last(&v210)] as u64));
					v225 = a2.wrapping_add(352u64);
					(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(v92, R([vdupq_n_u32(0); 2])))[last(&v210)] as u64));
					if v211 {
						v230 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v230 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v211 {
								v238 = v230.wrapping_add(4u32);
								if v211 {
									if ((v238 < 432u32)) {
										v230 = v238;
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
				'b46: {
					if v211 {
						v246 = 0u32;
						'l45: loop {
							v249 = a2.wrapping_add(((432u32.wrapping_add(v246) as u64)));
							v252 = (((v41.wrapping_add(((v246 as u64))) as u64)) as *const u32).read_unaligned();
							(((v249 as u64)) as *mut u32).write_unaligned(v252);
							if v211 {
								v258 = v246.wrapping_add(4u32);
								if v211 {
									if ((v258 < 128u32)) {
										v246 = v258;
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
				'b57: {
					if v188 {
						v266 = i01f409485732728d(cx, fp.wrapping_add(25600), v210[0], v210[1], a0, a2, v52, a5);
						v268 = ceq_r(v266, splat(4294967295u32 as u32));
						v269 = and_r(v210, v268);
						v270 = orr_r(v209, v269);
						v271 = bic_r(v210, v270);
						v272 = any(&v271);
						if v272 {
							v278 = a2.wrapping_add(392u64);
							(((v278 as u64)) as *mut u64).write_unaligned((l64(cat_w(v266, R([vdupq_n_u32(0); 2])))[last(&v271)] as u64));
							v275 = v271;
							break 'b57;
						} else {
							v275 = v271;
							break 'b57;
						}
					} else {
						v275 = v210;
						break 'b57;
					}
				}
				v276 = any(&v275);
				if v276 {
					v284 = id7eb99bc5f9c8526(cx, fp.wrapping_add(25600), v275[0], v275[1], a5, a4, ((v46 as u64)));
					return ;
				} else {
					return ;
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

/// `state_owner`, called.
pub(super) unsafe extern "C" fn i9e3f546f5051fc2a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 2]);
	(v11, v12, v13, v14, v15, v16, v17, v18) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v11);
			if v19 {
				v25 = cne_r(v12, splat(4294967295u32 as u32));
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = fla((fp as u64).wrapping_add(8960), 80);
					{ let c0: R<4> = splat64(a0 as u64); ib82160de1abc9cf1(cx, fp.wrapping_add(12288), v26[0], v26[1], c0[0], c0[1], c0[2], c0[3], v12[0], v12[1]) };
					v32 = fla((fp as u64).wrapping_add(20992), 80);
					cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v26, 80);
					v35 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v26, v35, v13);
					v41 = bsl_r(v26, v37, v14);
					v42 = bsl_r(v26, v39, v15);
					v44 = cge_r(splat(a2 as u32), v40);
					v45 = and_r(v26, v44);
					v47 = clt_r(splat(a2 as u32), v41);
					v48 = and_r(v45, v47);
					v49 = bic_r(v45, v47);
					v51 = bsl_r(v49, splat(4294967295u32 as u32), bsl_r(v48, v12, v16));
					v52 = bsl_r(v45, v51, v17);
					v53 = orr_r(v18, v45);
					v54 = bic_r(v26, v53);
					v55 = bsl_r(v54, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17, v18) = (v54, v55, v40, v41, v42, v51, v52, v53);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v0, v18);
		return bsl_r(v21, splat(4294967295u32 as u32), v17);
	}
}

/// `wv_xvalue`, called.
pub(super) unsafe extern "C" fn i9e4ec2c8d48f7256(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: i64;
	let mut v97: R<4>;
	let mut v83: u32;
	let mut v90: u32;
	let mut v91: i32;
	let mut v92: u32;
	let mut v99: u32;
	let mut v108: i32;
	let mut v105: i32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v126: R<4>;
	let mut v129: u32;
	let mut v132: u32;
	let mut v133: R<4>;
	'b3: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (a2 & 255u32);
		v29 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		v30 = v24.wrapping_add(324u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v38 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v31.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = idc3907a88da177d7(cx, fp.wrapping_add(11264), v1[0], v1[1], v22, v38, v27);
		v43 = (((v22.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = i47dc2fc4a7ac8c73(cx, fp.wrapping_add(11264), v1[0], v1[1], v26, v43);
		v47 = v22.wrapping_add(((v39.wrapping_add(12u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		if ((((v48.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
			v54 = i12ff3a06621a173a(cx, fp.wrapping_add(11264), v1[0], v1[1], v26, a0.wrapping_add(200u64), v44);
			v57 = v54;
			break 'b3;
		} else {
			v57 = 4294967295u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v57 != 4294967295u32)) {
			v60 = a0.wrapping_add(200u64);
			v61 = (fp as u64).wrapping_add(16896);
			core::ptr::copy((v60 as u64) as *const u8, (v61 as u64) as *mut u8, 48);
			v63 = (((v61 as u64)) as *const u64).read_unaligned();
			v64 = (fp as u64).wrapping_add(16920);
			v65 = (((v64 as u64)) as *const u32).read_unaligned();
			v70 = (((v63.wrapping_add((((v65.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v71 = ie1a04c412fb097b9(cx, fp.wrapping_add(19456), v1[0], v1[1], a0, v70);
			v72 = 4u32.wrapping_add(v27);
			v73 = (((v30 as u64)) as *const u32).read_unaligned();
			v80 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(a1).wrapping_add(v72))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = i02046eb0ff24ad87(cx, fp.wrapping_add(11264), v1[0], v1[1], v71, v80, v29);
			v97 = splat64(v81 as u64);
			break 'b6;
		} else {
			'b11: {
				v83 = (((v30 as u64)) as *const u32).read_unaligned();
				v90 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v83.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v91 = (v90 as i32);
				v92 = (((v47 as u64)) as *const u32).read_unaligned();
				if ((((v92.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v99 = (((v47 as u64)) as *const u32).read_unaligned();
					if ((((v99.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
						v105 = v91.wrapping_neg();
						v108 = v105;
						break 'b11;
					} else {
						v108 = v91;
						break 'b11;
					}
				} else {
					v108 = v91;
					break 'b11;
				}
			}
			'b16: {
				v109 = 4u32.wrapping_add(v27);
				v110 = (((v30 as u64)) as *const u32).read_unaligned();
				v117 = (((v24.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v110.wrapping_mul(a1).wrapping_add(v109))) as u64))) as u64)) as *const u32).read_unaligned();
				v118 = a0.wrapping_add(200u64);
				v119 = i33dde6e7e7f524ec(cx, fp.wrapping_add(11264), v1[0], v1[1], v26, v118, v44);
				if ((((v117 & 2147483648u32)) != 0u32)) {
					if ((v119 != 4294967295u32)) {
						v126 = if705636dc82d08ef(cx, fp.wrapping_add(11264), v1[0], v1[1], a0, v118, v119, v117, v29);
						v97 = v126;
						break 'b6;
					} else {
						break 'b16;
					}
				} else {
					break 'b16;
				}
			}
			v129 = (((v47 as u64)) as *const u32).read_unaligned();
			v132 = { let c0: R<2> = splat(a1 as u32); i7cd70f8db9c26249(cx, fp.wrapping_add(11264), v1[0], v1[1], a0, c0[0], c0[1], v44, ((v129.wrapping_shr(8u32 as u32) & 255u32)), v108) };
			v133 = i0afb19d6b39aa6b3(cx, fp.wrapping_add(11264), v1[0], v1[1], a0, v26, v44, v132, v117, v29);
			v97 = v133;
			break 'b6;
		}
	}
	return v97;
}

/// `order_open_items_n`, called.
pub(super) unsafe extern "C" fn i9e70811d2bba623b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: bool;
	let mut v15: u32;
	let mut v16: u64;
	let mut v20: u32;
	'b3: {
		v0 = k;
		v8 = (fp as u64).wrapping_add(12032);
		i3805ed440b60cfa7(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, a1, a2);
		v10 = (fp as u64).wrapping_add(31744);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 144);
		v13 = ((((v8.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = ie1a04c412fb097b9(cx, fp.wrapping_add(17408), v0[0], v0[1], a0, v15);
		if v13 {
			v20 = 0u32;
			break 'b3;
		} else {
			v20 = 1u32;
			break 'b3;
		}
	}
	return v20;
}

/// `phase_gone`, called.
pub(super) unsafe extern "C" fn i9ea03140917d23b1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: u32;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v75: R<2>;
	'b3: {
		v2 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v16.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		if ((v26 != 0u32)) {
			v31 = v20;
			break 'b3;
		} else {
			v31 = v18;
			break 'b3;
		}
	}
	v33 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), a3));
	v36 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v2, v33), 1);
	v37 = mul_r(splat(4u32 as u32), v36);
	v38 = add_r(splat(v22 as u32), v37);
	v41 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v2, v38), 1);
	v42 = fla((fp as u64).wrapping_add(10240), 4);
	i543bca6e5128b3d5(cx, fp.wrapping_add(11776), v2[0], v2[1], a1, v41[0], v41[1]);
	v44 = fla((fp as u64).wrapping_add(14848), 4);
	cpyw((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(14848), &v2, 24);
	v47 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v49 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v51 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v52 = sub_r(a3, v47);
	v54 = cge_r(v52, v49);
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		v59 = a2.wrapping_add(352u64);
		v60 = (((v59 as u64)) as *const u64).read_unaligned();
		v61 = (v60 as u32);
		v62 = add_r(v51, v52);
		v63 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(a1 as u64); i254eadf418cee285(cx, fp.wrapping_add(11776), v56[0], v56[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v47[0], v47[1]) };
		v64 = v61.wrapping_add(40u32);
		v66 = i739c82ed702232e4(cx, fp.wrapping_add(13824), v56[0], v56[1], a2, v64, v62[0], v62[1], 0u32, v63[0], v63[1], v63[2], v63[3]);
		v67 = (((v59 as u64)) as *const u64).read_unaligned();
		v68 = (v67 as u32);
		v69 = add_r(splat(v24 as u32), v37);
		v72 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v56, v69), 1);
		v73 = v68.wrapping_add(40u32);
		v75 = { let c0: R<4> = cat_w(v72, R([vdupq_n_u32(0); 2])); i739c82ed702232e4(cx, fp.wrapping_add(13824), v56[0], v56[1], a2, v73, v62[0], v62[1], 1u32, c0[0], c0[1], c0[2], c0[3]) };
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_place_items_inner`, called.
pub(super) unsafe extern "C" fn i9eae67e3616ecf46(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i63199feb124a3657(cx, fp.wrapping_add(20480), v110[0], v110[1], v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_write_inner`, called.
pub(super) unsafe extern "C" fn i9f3434e7f3426847(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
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
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: R<2>;
	v10 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	i871f2def329154fc(cx, fp.wrapping_add(25088), v10[0], v10[1]);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v10[0], v10[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v10[0], v10[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = (fp as u64).wrapping_add(19712);
			v98 = v73.wrapping_add(24u64);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			v100 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v99);
			v102 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v103 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v10[0], v10[1], v59, v102);
			v105 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (fp as u64).wrapping_add(21248);
			i93a820c1c2c08525(cx, fp.wrapping_add(25088), v10[0], v10[1], v73, v100, v103, 8u32, v105, v107);
			v110 = (fp as u64).wrapping_add(28160);
			core::ptr::copy((v110 as u64) as *const u8, (v97 as u64) as *mut u8, 48);
			v115 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v120 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v10, v122);
			v124 = bic_r(v10, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v128);
				v131 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v132 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v124[0], v124[1], v59, v131);
				v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v138 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v134 as u32), v115), splat(3u32 as u32))));
				v141 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v124, v138), 1);
				v142 = (((v76 as u64)) as *const u32).read_unaligned();
				v145 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v141.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
				v146 = and_r(v124, v145);
				v147 = orr_r(v123, v146);
				v148 = bic_r(v124, v147);
				v149 = any(&v148);
				if v149 {
					v152 = v73.wrapping_add(20u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v148[0], v148[1], v59, v153);
					v155 = ibbb3d4af87395426(cx, fp.wrapping_add(25088), v148[0], v148[1], v129, v154, v132, v115[0], v115[1], v142, 2u32);
					v157 = ceq_r(v155, splat(4294967295u32 as u32));
					v158 = and_r(v148, v157);
					v159 = orr_r(v147, v158);
					v160 = bic_r(v148, v159);
					v161 = any(&v160);
					if v161 {
						'b16: {
							v164 = ic47bb35bfddba300(cx, fp.wrapping_add(25088), v160[0], v160[1], v129, v132, v115[0], v115[1], v142);
							v165 = v164;
							v166 = and_r(v160, v165);
							v167 = bic_r(v160, v165);
							v168 = any(&v166);
							if v168 {
								v172 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v173 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v172);
								v175 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v176 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v175);
								v177 = (((v152 as u64)) as *const u32).read_unaligned();
								v178 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v177);
								v179 = (((v98 as u64)) as *const u32).read_unaligned();
								v180 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v179);
								v182 = (((v73.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v182);
								v185 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i883546beba4de125(cx, fp.wrapping_add(25088), v166[0], v166[1], v59, v129, v173, v176, v178, v180, v97, v132, v115[0], v115[1], v155[0], v155[1], 2u32, v183, c0[0], c0[1]) };
								break 'b16;
							} else {
								break 'b16;
							}
						}
						v188 = any(&v167);
						if v188 {
							v191 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v192 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v191);
							v194 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v195 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v194);
							v196 = (((v152 as u64)) as *const u32).read_unaligned();
							v197 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v196);
							v198 = (((v98 as u64)) as *const u32).read_unaligned();
							v199 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v198);
							v201 = (((v73.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ie1a04c412fb097b9(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v201);
							v204 = { let c0: R<2> = and_r(v141, splat(268435455u32 as u32)); i883546beba4de125(cx, fp.wrapping_add(25088), v167[0], v167[1], v59, v129, v192, v195, v197, v199, v97, v132, v115[0], v115[1], v155[0], v155[1], 2u32, v202, c0[0], c0[1]) };
							return ;
						} else {
							return ;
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
}

/// `wv_compare`, called.
pub(super) unsafe extern "C" fn i9fbec71eb13966a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn i9fc7f947d51fc71c(cx: Cx) {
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
	i54be33caa0e06f10(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `wave_join_count_items`'s chunk of every lane.
pub(super) unsafe fn ia056dfc52b4e3d90(cx: Cx) {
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
	ia20278ceb9314876(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_source_count_items_inner`, called.
pub(super) unsafe extern "C" fn ia06ad6d6b9306755(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i871f2def329154fc(cx, fp.wrapping_add(20480), v7[0], v7[1]);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(28672), v108[0], v108[1], v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v84, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn ia07f5a77230c2271(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v33: u64;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		(((a0.wrapping_add(((v14.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *mut i64).write_unaligned((l64(a3)[last(&v0)] as i64));
		return ;
	} else {
		v33 = a0.wrapping_add(((v14.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64)));
		(((v33 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(a3)))[last(&v0)] as i32));
		return ;
	}
}

