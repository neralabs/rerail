//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_index`, called.
pub(super) unsafe fn i491a0d0520072884(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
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
	let mut v108: u64;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v173: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<4>;
	let mut v237: R<4>;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v243: R<2>;
	let mut v249: R<2>;
	let mut v247: R<2>;
	let mut v313: R<4>;
	let mut v314: u64;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: u64;
	let mut v326: R<2>;
	let mut v185: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v269: u64;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v276: R<2>;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v286: R<2>;
	let mut v289: u64;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: R<2>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 2]);
	v24 = 0u32;
	v40 = i8647c2015b4b7a25(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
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
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
				v88 = ia1a8c8ae3b8060f7(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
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
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v108 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words2(v100)[last(&v18)] as u32));
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v123, v124, v125, v126, v127) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v128 = any(&v123);
						if v128 {
							v131 = clt_r(v124, splat(v118 as u32));
							v132 = and_r(v123, v131);
							v133 = any(&v132);
							if v133 {
								'b28: {
									v137 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v124));
									v140 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v132, v137), 1);
									v142 = eq64(v140, splat64(0u64 as u64));
									v143 = and_r(v132, v142);
									v144 = bic_r(v132, v143);
									v145 = any(&v144);
									if v145 {
										v148 = v140;
										v149 = add64(splat64(a0 as u64), v148);
										v150 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<2, 4>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words2(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 8]; let b = bits(&v144); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										v164 = bsl_r(v144, v163, v126);
										v165 = v148;
										v173 = bsl_w(v144, mul64(shr64(add64(add64(v165, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v127);
										sta_u32(add64(splat64(a0 as u64), add64(v173, splat64(v108 as u64))), v144, v164);
										(v180, v181, v182) = (v158, v164, v173);
										break 'b28;
									} else {
										(v180, v181, v182) = (v125, v126, v127);
										break 'b28;
									}
								}
								if v133 {
									v185 = bsl_r(v132, add_r(v124, splat(1u32 as u32)), v124);
									(v123, v124, v125, v126, v127) = (v132, v185, v180, v181, v182);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b22: {
				if ((a2 > (0i64 as i32))) {
					v189 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v189)) {
						v226 = 0u32;
						'l25: loop {
							'b34: {
								v227 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<2, 4>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<2, 4>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<2, 4>(shr64(v237, (32u64 as u32) % 64));
									v255 = v252;
									break 'b37;
								} else {
									v255 = splat(0u32 as u32);
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words2(v249); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words2(v249); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words2(v255); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words2(v255); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b49;
								} else {
									break 'b49;
								}
							}
							v241 = any(&v18);
							if v241 {
								v299 = v226.wrapping_add(1u32);
								if v241 {
									if ((v299 < v189)) {
										v226 = v299;
										continue 'l25;
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							} else {
								break 'b22;
							}
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				v194 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v196 = a0.wrapping_add(((v194 as u64)));
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v204 = v201;
				v205 = ceq_r(v204, splat((0i64 as i32) as u32));
				v208 = and_r(v205, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
				v209 = bic_r(v18, v208);
				v210 = bsl_r(v209, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v211 = cne_r(v204, splat((0i64 as i32) as u32));
				v215 = and_r(v211, ceq_r(add_r(v204, splat(a2 as u32)), splat((0i64 as i32) as u32)));
				v216 = bic_r(v18, v215);
				v220 = sub_r(v210, bsl_r(v216, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v222 = cne_r(v220, splat((0i64 as i32) as u32));
				v223 = and_r(v18, v222);
				v224 = any(&v223);
				if v224 {
					v307 = a0.wrapping_add(644u64);
					{ let a = [(v307 as u64); 8]; let xs = words2(v220); let ys = [0; 8]; let b = bits(&v223); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<2, 4>(v313);
			v316 = { let a = [(v314 as u64); 8]; let xs = words2(v315); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		}
	}
}

/// `merge_encplan_items_n`, called.
pub(super) unsafe fn i496b4e881456f595(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v66: u32;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<4>;
	let mut v90: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f2bca0c2161aa43(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25188, 104);
			v102 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v104 = cne_r(v102, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v107 = bsl_r(v100, bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i0568ccbbafeadcf3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i4985cff60c4c69f5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v27: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v28: R<4>;
	let mut v43: R<2>;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(v23, v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, v23);
							v38 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v43 = bsl_r(v32, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24) = (v32, v43, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = ic92312b3049b8be0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_t_ld`, called.
pub(super) unsafe fn i499a1d1447ef29ab(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: u64;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i6a385537b31c0147(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, v9.wrapping_add(((a2 as u64))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = (v12 & v27);
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `k0_put`, called.
pub(super) unsafe fn i49b1a97ee298fae1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64, a6: R<4>, a7: R<4>) {
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						i212c62cd608324d9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						i19bd9072b905172f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i491a0d0520072884(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `wv_crows`, called.
pub(super) unsafe fn i49d0be3367254e01(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `own_of`, called.
pub(super) unsafe fn i4a006dc9170e63f2(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v3: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v55: R<4>;
	'b3: {
		v3 = k;
		v12 = fla(cx.fp as u64 + 6912, 240);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v14 = fla(cx.fp as u64 + 6920, 240);
		{ let i = words2(iota(0)); stj_u64(v3, add64(a1, splat64(((((623u32 & ((!63u32)))) as u64)) as u64)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v20 = fla(cx.fp as u64 + 6928, 240);
		v22 = lda_u64(add64(a1, splat64(336u64 as u64)), v3);
		{ let i = words2(iota(0)); stj_u32(v3, (lo::<2, 4>(v22)), |j| (((cx.fp as u64 + 6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
		v25 = fla(cx.fp as u64 + 6932, 240);
		v27 = lda_u32(add64(a0, splat64(204u64 as u64)), v3);
		v28 = fla(cx.fp as u64 + 14592, 64);
		v29 = (l64(a1)[first(&v3)] as u64);
		v31 = eq64(a1, splat64(v29 as u64));
		v32 = bic_r(v3, v31);
		v33 = any(&v32);
		if v33 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v27);
			v36 = fla(cx.fp as u64 + 27648, 64);
			cpy(at((cx.fp as u64 + 14592), iota(0), 64), at((cx.fp as u64 + 27648), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, v29, v27);
			v40 = fla(cx.fp as u64 + 27648, 64);
			cpy(at((cx.fp as u64 + 14592), iota(0), 64), at((cx.fp as u64 + 27648), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	v44 = ld_u32(((cx.fp as u64 + 14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words2(iota(0)); stj_u32(v3, v44, |j| (((cx.fp as u64 + 6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v46 = fla(cx.fp as u64 + 6936, 240);
	v48 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v50 = lda_u32(add64(v48, splat64(12u64 as u64)), v3);
	{ let i = words2(iota(0)); stj_u8(v3, and_r(cne_r(v50, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64 + 6912).wrapping_add(32u64), iota(0), 240), l64(a0), &v3, 208);
	v55 = fla(cx.fp as u64 + 16896, 240);
	cpy(at((cx.fp as u64 + 16896), iota(0), 240), at((cx.fp as u64 + 6912), iota(0), 240), &v3, 240);
	return ;
}

/// `consolidate_header_inner`, called.
pub(super) unsafe fn i4a38af2eb694f718(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i474d9280e17233c0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `text_utf8`, called.
pub(super) unsafe fn i4a61d967f8e49447(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v12: u32;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v79: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v100: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	'b5: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v22 = (l64(a1)[first(&v6)] as u64);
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
			v33 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, v22);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `rr_entry`, called.
pub(super) unsafe fn i4aa7c36e865c152f(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i46e7b84bdbbd25cd(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i780b44dd83e59cea(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `merge_encplan_inner`, called.
pub(super) unsafe fn i4ab15df4a1b83756(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v78: R<4>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: u64;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v146: R<4>;
	let mut v150: R<4>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<4>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<4>;
	let mut v209: u64;
	let mut v212: u64;
	v6 = k;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7936);
		v50 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 73216);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v55 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
		v57 = ceq_r(v55, splat(4294967295u32 as u32));
		v58 = and_r(v6, v57);
		v59 = bic_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			'b7: {
				v64 = (words2(v55)[first(&v59)] as u32);
				v65 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v59, a5, a3, v64);
				v67 = lda_u32(add64(a3, splat64(12u64 as u64)), v59);
				v72 = bsl_w(v59, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v55, v67), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v74 = lda_u32(add64(a3, splat64(16u64 as u64)), v59);
				v78 = bsl_w(v59, add64(splat64(a2 as u64), cat_w(mul_r(v55, v74), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v84 = mul64(cat_w(mul_r(v55, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v86 = bsl_w(v59, add64(splat64(a4 as u64), v84), splat64(a4 as u64));
				v88 = bsl_w(v59, add64(splat64(a5 as u64), v84), splat64(a5 as u64));
				v91 = add_r(mul_r(sub_r(splat(a27 as u32), v65), splat(8u32 as u32)), a28);
				v92 = lda_u32(a3, v59);
				v97 = lda_u32(add64(v86, mul64(cat_w(add_r(splat(0u32 as u32), v92), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
				v98 = cge_r(v91, v97);
				v99 = v98;
				v100 = bic_r(v59, v99);
				v101 = any(&v100);
				if v101 {
					v105 = lda_u32(add64(v88, splat64(360u64 as u64)), v100);
					v106 = cne_r(v105, splat(0u32 as u32));
					v107 = v106;
					v108 = bic_r(v100, v107);
					v110 = lda_u32(add64(v88, splat64(364u64 as u64)), v108);
					v113 = bsl_r(v100, orr_r(v106, cne_r(v110, splat(0u32 as u32))), v98);
					v116 = v113;
					break 'b7;
				} else {
					v116 = v98;
					break 'b7;
				}
			}
			v117 = v116;
			v118 = and_r(v59, v117);
			v119 = orr_r(v58, v118);
			v120 = bic_r(v59, v119);
			v121 = any(&v120);
			if v121 {
				'b12: {
					v123 = fla(cx.fp as u64 + 19968, 208);
					v124 = fla(cx.fp as u64 + 26624, 208);
					v125 = (l64(v72)[first(&v120)] as u64);
					v126 = (l64(v78)[first(&v120)] as u64);
					ia213294d50086cc7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v125, v126, false);
					v128 = fla(cx.fp as u64 + 75776, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v120, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v120, 208);
					v131 = fla(cx.fp as u64 + 33280, 64);
					v132 = add64(v72, splat64(4u64 as u64));
					v133 = lda_u32(v132, v120);
					v134 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v133);
					v135 = fla(cx.fp as u64 + 20172, 208);
					v136 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v137 = fla(cx.fp as u64 + 35328, 64);
					v138 = (l64(v134)[first(&v120)] as u64);
					v140 = eq64(v134, splat64(v138 as u64));
					v141 = bic_r(v120, v140);
					v142 = any(&v141);
					if v142 {
						ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v134, v136);
						v146 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					} else {
						i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v138, v136);
						v150 = fla(cx.fp as u64 + 59392, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v120, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v120, 64);
					v154 = lda_u32(v132, v120);
					v155 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v154);
					v156 = fla(cx.fp as u64 + 37632, 104);
					v158 = lda_u32(add64(v72, splat64(8u64 as u64)), v120);
					v159 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v49, v158);
					v160 = fla(cx.fp as u64 + 56320, 64);
					cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v120, 64);
					v162 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v164 = lda_u32(add64(v162, splat64(4u64 as u64)), v120);
					v165 = fla(cx.fp as u64 + 40960, 104);
					v166 = (l64(v159)[first(&v120)] as u64);
					v168 = eq64(v159, splat64(v166 as u64));
					v169 = bic_r(v120, v168);
					v170 = (l64(v123)[first(&v120)] as u64);
					v172 = eq64(v123, splat64(v170 as u64));
					v173 = bic_r(v120, v172);
					v174 = orr_r(v169, v173);
					v175 = any(&v174);
					if v175 {
						ia2f658618473226e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v159, v123, v164);
						v178 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					} else {
						ifcc954ab7383a927(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v166, v170, v164);
						v182 = fla(cx.fp as u64 + 81920, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v120, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v120, 104);
					v186 = fla(cx.fp as u64 + 44288, 352);
					v187 = (l64(v131)[first(&v120)] as u64);
					v189 = eq64(v131, splat64(v187 as u64));
					v190 = bic_r(v120, v189);
					v191 = orr_r(v173, v190);
					v192 = (l64(v155)[first(&v120)] as u64);
					v194 = eq64(v155, splat64(v192 as u64));
					v195 = bic_r(v120, v194);
					v196 = orr_r(v191, v195);
					v197 = (l64(v156)[first(&v120)] as u64);
					v199 = eq64(v156, splat64(v197 as u64));
					v200 = bic_r(v120, v199);
					v201 = orr_r(v196, v200);
					v202 = any(&v201);
					if v202 {
						i16ef543b1a2d17ce(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v123, v131, v155, v156);
						v205 = fla(cx.fp as u64 + 87552, 352);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v120, 352);
						break 'b18;
					} else {
						ie6c9d16879960e3a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v170, v187, v192, v197);
						v209 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v209 as u64); 8], &v120, 352);
						break 'b18;
					}
				}
				v212 = (l64(v88)[first(&v120)] as u64);
				i5e4fd8c36b4671a9(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v120, v186, v192, v212);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	} else {
		i3e2a39555585d867(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `own_row`, called.
pub(super) unsafe fn i4adb9edd45d6bbfc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: i64;
	let mut v100: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v91: R<2>;
	let mut v133: bool;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<4>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v135: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v205: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v232: R<2>;
	let mut v239: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v254: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v195: R<2>;
	let mut v269: R<2>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<2, 4>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 2]))), v212);
										v223 = i0bcb29eb17f3c6ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, a0, a2, v221);
										v225 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<2, 4>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = i040184fdfe0521db(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i52c5a326a75d60ae(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i5277c09d5aa2171f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i4adf156748188ded(cx: Cx) {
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
	ic089527e43b393f8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `kept_of`, called.
pub(super) unsafe fn i4aebf977f4253591(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v55: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v61: u32;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v96: R<2>;
	let mut v103: R<2>;
	let mut v82: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	i388a69717b2c65e4(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpy(at((cx.fp as u64 + 19456), iota(0), 352), at((cx.fp as u64 + 61440), iota(0), 352), &v2, 352);
	cpy(at((cx.fp as u64 + 8192), iota(0), 352), at((cx.fp as u64 + 19456), iota(0), 352), &v2, 352);
	v29 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = ice67457db83006cf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(splat(a7 as u32), v33);
													v63 = ifbc99a1acede6ae8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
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
									v66 = add_r(splat(a7 as u32), v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words2(v69); stj_u32(v48, splat(a5 as u32), |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, splat(a5 as u32));
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b25: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v96 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v33)));
										{ let i = words2(v96); stj_u64(v48, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b25;
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							v103 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v103;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v105 = ibecb0baa393b7262(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v106 = bsl_r(v40, v105, v32);
						(v31, v32, v33) = (v40, v106, v55);
						continue 'l1;
					} else {
						v36 = v55;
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

