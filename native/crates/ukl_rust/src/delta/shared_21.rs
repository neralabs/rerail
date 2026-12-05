//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `runs_index`, called.
pub(super) unsafe fn i51d61f03528b7489(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: i32) {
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
	let mut v227: i64;
	let mut v228: u64;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: i64;
	let mut v237: u64;
	let mut v307: u64;
	let mut v309: R<2>;
	let mut v243: u32;
	let mut v249: u32;
	let mut v247: u32;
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
	let mut v252: u32;
	let mut v255: u32;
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
	v40 = ic199bd99b34c50f5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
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
				v88 = i425fdba21bbe2162(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, a0, sub_r(v81, splat(1u32 as u32)), a1);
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
										v150 = i7697ede1aaab7698(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, a0, a1, v124);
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
								v227 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1, v226);
								v228 = (v227 as u64);
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = (v228 as i64);
								v237 = (((v235 as u64)) ^ 9223372036854775808u64);
								if v234 {
									v243 = (v237 as u32);
									v249 = v243;
									break 'b34;
								} else {
									v247 = (((((v235 as i32)) as u32)) ^ 2147483648u32);
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = (v237.wrapping_shr(32u64 as u32) as u32);
									v255 = v252;
									break 'b37;
								} else {
									v255 = 0u32;
									break 'b37;
								}
							}
							'b40: {
								v256 = a0.wrapping_add(776u64);
								v259 = v256.wrapping_add(((16u32.wrapping_mul(v226) as u64)));
								v260 = { let a = [(v259 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v262 = clt_r(splat(v249 as u32), v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words2(splat(v249 as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v272 = cgt_r(splat(v249 as u32), v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words2(splat(v249 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v282 = clt_r(splat(v255 as u32), v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words2(splat(v255 as u32)); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
								v292 = cgt_r(splat(v255 as u32), v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words2(splat(v255 as u32)); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `k0_pass_place`'s chunk of every lane.
pub(super) unsafe fn i524fa992d1bce51f(cx: Cx) {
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
	i3d67c381e056b492(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn i525c3542e902ffc7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = mul_r(a4, v32);
			v34 = i0affef1396504908(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, 0u32);
			v35 = add_r(v33, v34);
			if ((a3 == 0u32)) {
				v40 = v35;
				break 'b5;
			} else {
				v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
				v49 = sub_r(v47, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
				v51 = clt_r(v49, splat(1024u32 as u32));
				v52 = bic_r(v1, v51);
				v53 = bsl_r(v52, splat(1024u32 as u32), v49);
				v54 = i0affef1396504908(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3);
				v56 = add_r(v35, mul_r(v53, v54));
				v40 = v56;
				break 'b5;
			}
		} else {
			v38 = ib8e5b1b4eced0d51(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3, a4);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `replaced_one`, called.
pub(super) unsafe fn i52a6a660122a5af3(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: bool;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v76: R<2>;
	let mut v161: R<2>;
	let mut v203: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v163: u32;
	let mut v168: u64;
	let mut v169: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v164: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v182: u32;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v111: bool;
	let mut v106: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v232: R<4>;
	let mut v236: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v238: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v113: R<4>;
	let mut v247: bool;
	let mut v325: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v118: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v240: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v146: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v402: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v349: R<2>;
	let mut v350: R<4>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v279: bool;
	let mut v274: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v404: u32;
	let mut v409: R<2>;
	let mut v411: u64;
	let mut v412: R<2>;
	let mut v357: bool;
	let mut v352: R<2>;
	let mut v396: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v281: R<4>;
	let mut v405: R<2>;
	let mut v406: R<4>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v359: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: u64;
	let mut v286: R<2>;
	let mut v425: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v384: R<4>;
	let mut v385: R<4>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v363: u64;
	let mut v364: R<2>;
	let mut v314: R<2>;
	let mut v392: R<2>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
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
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v108, v109, v110) = (v89, splat(0u32 as u32), v73);
																	'l52: loop {
																		'b68: {
																			v111 = any(&v108);
																			if v111 {
																				v127 = clt_r(v109, splat(a4 as u32));
																				v128 = and_r(v108, v127);
																				v129 = any(&v128);
																				if v129 {
																					v132 = add_r(a7, v72);
																					v133 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, a1, v71);
																					v134 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, v133);
																					v136 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v128, 80);
																					v138 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, v134, v71, v109);
																					v139 = bsl_w(v128, v138, v110);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v128, a6, v132, v109, v139);
																					v141 = bic_r(v128, v29);
																					v142 = any(&v141);
																					if v142 {
																						v146 = bsl_r(v141, add_r(v109, splat(1u32 as u32)), v109);
																						(v108, v109, v110) = (v141, v146, v139);
																						continue 'l52;
																					} else {
																						v113 = v139;
																						break 'b68;
																					}
																				} else {
																					v113 = v110;
																					break 'b68;
																				}
																			} else {
																				v113 = v110;
																				break 'b68;
																			}
																		}
																		v114 = bic_r(v89, v29);
																		v115 = add_r(a7, v72);
																		v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v118 = mul_r(splat(4u32 as u32), v115);
																		{ let i = words2(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v114, a6, v115, (-1i64 as i32));
																		(v103, v104) = (v114, v113);
																		break 'b53;
																	}
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b53;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														v150 = bsl_r(v98, v149, v71);
														(v70, v71, v72, v73) = (v98, v150, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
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
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v163 = 0u32;
										'l39: loop {
											v164 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a2, a3, v163);
											i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a6, a7, v163, v164);
											if v52 {
												v182 = v163.wrapping_add(1u32);
												if v52 {
													if ((v182 < a4)) {
														v163 = v182;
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
							v168 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v169 = mul_r(splat(4u32 as u32), a7);
							{ let i = words2(v169); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v161 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v161;
					break 'b5;
				} else {
					if v52 {
						v190 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v191 = fla((cx.fp as u64).wrapping_add(18688), 352);
						i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v193 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v196 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v190);
						(v199, v200, v201, v202) = (v51, v196, v50, v49);
						'l28: loop {
							'b42: {
								v203 = any(&v199);
								if v203 {
									v211 = cne_r(v200, splat(4294967295u32 as u32));
									v212 = and_r(v199, v211);
									v213 = any(&v212);
									if v213 {
										v216 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v212, a0, a1, v200, a2, a3, a4);
										v217 = v216;
										v218 = and_r(v212, v217);
										v219 = bsl_r(v218, splat(0u32 as u32), v201);
										v220 = orr_r(v202, v218);
										v221 = bic_r(v212, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, v190);
											v226 = bsl_r(v221, v225, v200);
											(v199, v200, v201, v202) = (v221, v226, v219, v220);
											continue 'l28;
										} else {
											(v205, v206) = (v220, v219);
											break 'b42;
										}
									} else {
										(v205, v206) = (v202, v201);
										break 'b42;
									}
								} else {
									(v205, v206) = (v202, v201);
									break 'b42;
								}
							}
							v207 = bic_r(v51, v205);
							v208 = any(&v207);
							if v208 {
								'b77: {
									if ((a5 > 0u32)) {
										v232 = fla((cx.fp as u64).wrapping_add(30208), 352);
										i1017fb8182b182b7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v207, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v207, 352);
										v236 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, v190);
										(v243, v244, v245, v246) = (v207, v236, splat(0u32 as u32), splat64(v17 as u64));
										'l64: loop {
											v247 = any(&v243);
											if v247 {
												v250 = cne_r(v244, splat(4294967295u32 as u32));
												v251 = and_r(v243, v250);
												v252 = any(&v251);
												if v252 {
													'b88: {
														v255 = i56f05ecc167e1b2a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v251, a0, a1, v244, a2, a3, a5);
														v256 = v255;
														v257 = and_r(v251, v256);
														v258 = any(&v257);
														if v258 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v276, v277, v278) = (v257, splat(0u32 as u32), v246);
																	'l95: loop {
																		'b113: {
																			v279 = any(&v276);
																			if v279 {
																				v295 = clt_r(v277, splat(a4 as u32));
																				v296 = and_r(v276, v295);
																				v297 = any(&v296);
																				if v297 {
																					v300 = add_r(a7, v245);
																					v301 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, a1, v244);
																					v302 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, v301);
																					v304 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v296, 80);
																					v306 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, v302, v244, v277);
																					v307 = bsl_w(v296, v306, v278);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v296, a6, v300, v277, v307);
																					v309 = bic_r(v296, v205);
																					v310 = any(&v309);
																					if v310 {
																						v314 = bsl_r(v309, add_r(v277, splat(1u32 as u32)), v277);
																						(v276, v277, v278) = (v309, v314, v307);
																						continue 'l95;
																					} else {
																						v281 = v307;
																						break 'b113;
																					}
																				} else {
																					v281 = v278;
																					break 'b113;
																				}
																			} else {
																				v281 = v278;
																				break 'b113;
																			}
																		}
																		v282 = bic_r(v257, v205);
																		v283 = add_r(a7, v245);
																		v285 = (((base_on(&v282, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v286 = mul_r(splat(4u32 as u32), v283);
																		{ let i = words2(v286); stj_u32(v282, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v285 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v282, a6, v283, (-1i64 as i32));
																		(v271, v272) = (v282, v281);
																		break 'b96;
																	}
																} else {
																	(v271, v272) = (v257, v246);
																	break 'b96;
																}
															}
															v274 = bsl_r(v271, add_r(v245, splat(1u32 as u32)), v245);
															(v264, v265) = (v274, v272);
															break 'b88;
														} else {
															(v264, v265) = (v245, v246);
															break 'b88;
														}
													}
													v266 = bic_r(v251, v205);
													v267 = any(&v266);
													if v267 {
														v317 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v266, v190);
														v318 = bsl_r(v266, v317, v244);
														(v243, v244, v245, v246) = (v266, v318, v264, v265);
														continue 'l64;
													} else {
														v240 = v264;
														break 'b77;
													}
												} else {
													v240 = v245;
													break 'b77;
												}
											} else {
												v240 = v245;
												break 'b77;
											}
										}
									} else {
										v238 = i31a40b9214f30f1d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1);
										(v321, v322, v323, v324) = (v207, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
										'l65: loop {
											v325 = any(&v321);
											if v325 {
												v328 = clt_r(v322, v238);
												v329 = and_r(v321, v328);
												v330 = any(&v329);
												if v330 {
													'b94: {
														v333 = i08201e93a4dd3b52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v329, a0, a1, v322);
														v334 = v333;
														v335 = and_r(v329, v334);
														v336 = any(&v335);
														if v336 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v354, v355, v356) = (v335, splat(0u32 as u32), v324);
																	'l102: loop {
																		'b118: {
																			v357 = any(&v354);
																			if v357 {
																				v373 = clt_r(v355, splat(a4 as u32));
																				v374 = and_r(v354, v373);
																				v375 = any(&v374);
																				if v375 {
																					v378 = add_r(a7, v323);
																					v379 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, a1, v322);
																					v380 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, v379);
																					v382 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v374, 80);
																					v384 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, v380, v322, v355);
																					v385 = bsl_w(v374, v384, v356);
																					if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v374, a6, v378, v355, v385);
																					v387 = bic_r(v374, v205);
																					v388 = any(&v387);
																					if v388 {
																						v392 = bsl_r(v387, add_r(v355, splat(1u32 as u32)), v355);
																						(v354, v355, v356) = (v387, v392, v385);
																						continue 'l102;
																					} else {
																						v359 = v385;
																						break 'b118;
																					}
																				} else {
																					v359 = v356;
																					break 'b118;
																				}
																			} else {
																				v359 = v356;
																				break 'b118;
																			}
																		}
																		v360 = bic_r(v335, v205);
																		v361 = add_r(a7, v323);
																		v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v364 = mul_r(splat(4u32 as u32), v361);
																		{ let i = words2(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v361, (-1i64 as i32));
																		(v349, v350) = (v360, v359);
																		break 'b103;
																	}
																} else {
																	(v349, v350) = (v335, v324);
																	break 'b103;
																}
															}
															v352 = bsl_r(v349, add_r(v323, splat(1u32 as u32)), v323);
															(v342, v343) = (v352, v350);
															break 'b94;
														} else {
															(v342, v343) = (v323, v324);
															break 'b94;
														}
													}
													v344 = bic_r(v329, v205);
													v345 = any(&v344);
													if v345 {
														v396 = bsl_r(v344, add_r(v322, splat(1u32 as u32)), v322);
														(v321, v322, v323, v324) = (v344, v396, v342, v343);
														continue 'l65;
													} else {
														v240 = v342;
														break 'b77;
													}
												} else {
													v240 = v323;
													break 'b77;
												}
											} else {
												v240 = v323;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v208 {
												if ((0u32 < a4)) {
													v404 = 0u32;
													'l108: loop {
														v405 = add_r(a7, v240);
														v406 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a2, a3, v404);
														i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a6, v405, v404, v406);
														if v208 {
															v425 = v404.wrapping_add(1u32);
															if v208 {
																if ((v425 < a4)) {
																	v404 = v425;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v409 = add_r(a7, v240);
										v411 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v412 = mul_r(splat(4u32 as u32), v409);
										{ let i = words2(v412); stj_u32(v207, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v411 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										idef5153d3ad88d3a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, v409, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v402 = bsl_r(v207, add_r(v240, splat(1u32 as u32)), v206);
								v44 = v402;
								break 'b5;
							} else {
								v44 = v206;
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

/// `merge_encwords_items_n`, called.
pub(super) unsafe fn i531b94aaa1abfdde(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v43: u64;
	let mut v45: u32;
	let mut v53: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v15 = (cx.fp as u64).wrapping_add(20736);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
		v19 = (cx.fp as u64).wrapping_add(7628);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
		v23 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		v26 = (((v16 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(25088);
		v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (cx.fp as u64).wrapping_add(28416);
		i1e8d787f57cf8aae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v31, v9, v36);
		v39 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v39 as u64) as *const u8, (v37 as u64) as *mut u8, 104);
		core::ptr::copy((v37 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v43 = (((v32 as u64)) as *const u64).read_unaligned();
		v45 = (((v43.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v45 != 0u32)) {
			v53 = 0u32;
			break 'b3;
		} else {
			v49 = (cx.fp as u64).wrapping_add(25188);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((v50 != 0u32)) {
				v55 = (((v28 as u64)) as *const u64).read_unaligned();
				v56 = (cx.fp as u64).wrapping_add(25148);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = (((v55.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v53 = v61;
				break 'b3;
			} else {
				v53 = 0u32;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `wave_seed_seed_inner`, called.
pub(super) unsafe fn i532575099d18954e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v16: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: u32;
	let mut v140: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v227: bool;
	let mut v173: u32;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v180: u32;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v191: u32;
	let mut v194: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v214: R<2>;
	let mut v250: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v229: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	v16 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v16, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v16, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v16, v109);
		v111 = bic_r(v16, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v124);
				v127 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v127);
				v130 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v130);
				v133 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = v131.wrapping_add(324u64);
				v135 = (((v134 as u64)) as *const u32).read_unaligned();
				v136 = (((v134 as u64)) as *const u32).read_unaligned();
				v140 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v136 as u32), v92), splat(0u32 as u32))));
				if ((v133 == 0u32)) {
					v145 = (((v125.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
					v146 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v145 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					v148 = (((v125.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
					v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v146));
					v153 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v150), 1);
					v154 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v145 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
					(v158, v159, v160) = (v153, v154, splat(0u32 as u32));
					break 'b13;
				} else {
					if ((v133 == 1u32)) {
						v163 = (((v125.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(v163 as u32), mul_r(splat(4u32 as u32), v92));
						v168 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v165), 1);
						(v158, v159, v160) = (v168, splat(0u32 as u32), splat(0u32 as u32));
						break 'b13;
					} else {
						if ((v133 == 2u32)) {
							'b28: {
								v173 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v173 == 1u32)) {
									v191 = (((v125.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
									v194 = v191;
									break 'b28;
								} else {
									v194 = 0u32;
									break 'b28;
								}
							}
							v195 = add_r(splat(v194 as u32), v92);
							v197 = (((v125.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
							v199 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v195));
							v202 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v199), 1);
							(v158, v159, v160) = (v202, splat(0u32 as u32), splat(0u32 as u32));
							break 'b13;
						} else {
							'b29: {
								v177 = (((v125.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
								v178 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
								v180 = (((v125.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
								v182 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), v178));
								v185 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v111, v182), 1);
								v187 = (((v128.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									v205 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v111, v64, v205);
									v209 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]))));
									v212 = ld_u32((0u64.wrapping_add((v206 as u64))) as *const u8, ix_on(v111, v209), 1);
									v216 = v212;
									break 'b29;
								} else {
									v214 = bsl_r(v111, { let w0 = words2(v92); let w1 = words2(splat(v177 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v216 = v214;
									break 'b29;
								}
							}
							v220 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v216), splat(1u32 as u32))));
							v223 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v111, v220), 1);
							(v158, v159, v160) = (v185, v216, v223);
							break 'b13;
						}
					}
				}
			}
			(v225, v226) = (v111, splat(0u32 as u32));
			'l16: loop {
				'b27: {
					v227 = any(&v225);
					if v227 {
						v244 = clt_r(v226, splat(v135 as u32));
						v245 = and_r(v225, v244);
						v246 = any(&v245);
						if v246 {
							v250 = add_r(v140, mul_r(splat(4u32 as u32), v226));
							{ let i = words2(v250); stj_u32(v245, splat(0u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v254 = bic_r(v245, v110);
							v255 = any(&v254);
							if v255 {
								v259 = bsl_r(v254, add_r(v226, splat(1u32 as u32)), v226);
								(v225, v226) = (v254, v259);
								continue 'l16;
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
				v229 = add_r(v140, splat(0u32 as u32));
				{ let i = words2(v229); stj_u32(v111, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v233 = add_r(v140, splat(4u32 as u32));
				{ let i = words2(v233); stj_u32(v111, v159, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v237 = add_r(v140, splat(8u32 as u32));
				{ let i = words2(v237); stj_u32(v111, splat(1u32 as u32), |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				if ((v135 > 4u32)) {
					v262 = add_r(v140, splat(16u32 as u32));
					{ let i = words2(v262); stj_u32(v111, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	}
}

/// `sk_few_add`, called.
pub(super) unsafe fn i532cca096e2956d4(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v28: R<4>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v37: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v71: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v73: R<2>;
	let mut v63: R<2>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	v4 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	(v17, v18, v19, v20) = (v4, splat(0u32 as u32), splat(if v14 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v28 = cat_w(v18, R([vdupq_n_u32(0); 2]));
				v30 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v32 = lt64(v28, splat64(v30 as u64));
				v33 = and_r(v17, v32);
				v34 = any(&v33);
				if v34 {
					'b11: {
						v37 = a0.wrapping_add(1360u64);
						v40 = add64(splat64(v37 as u64), mul64(cat_w(v18, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
						v42 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v33, v18), 16);
						v44 = eq64(v42, a1);
						v45 = and_r(v33, v44);
						v46 = any(&v45);
						if v46 {
							v49 = add64(v40, splat64(8u64 as u64));
							v50 = ld_u64((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v45, v18), 16);
							{ let i = words2(v18); stj_u64(v45, add64(v50, splat64(a2 as u64)), |j| ((0u64.wrapping_add((v37 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v53 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v19);
							v54 = orr_r(v20, v45);
							(v57, v58) = (v54, v53);
							break 'b11;
						} else {
							(v57, v58) = (v20, v19);
							break 'b11;
						}
					}
					v59 = bic_r(v33, v57);
					v60 = any(&v59);
					if v60 {
						v63 = bsl_r(v59, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v59, v63, v58, v57);
						continue 'l1;
					} else {
						(v23, v24) = (v57, v58);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		'b14: {
			v25 = bic_r(v4, v23);
			v26 = any(&v25);
			if v26 {
				v66 = a0.wrapping_add(16u64);
				v67 = (((v66 as u64)) as *const u64).read_unaligned();
				if ((v67 == 64u64)) {
					v73 = bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v24);
					v71 = v73;
					break 'b14;
				} else {
					if v26 {
						v76 = a0.wrapping_add(1360u64);
						v77 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v77 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v25)] as i64));
						v83 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v76.wrapping_add((((v83 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
						v89 = (((v66 as u64)) as *const u64).read_unaligned();
						(((v66 as u64)) as *mut u64).write_unaligned(v89.wrapping_add(1u64));
						v92 = bsl_r(v25, splat(if true { u32::MAX } else { 0 }), v24);
						v71 = v92;
						break 'b14;
					} else {
						v71 = v24;
						break 'b14;
					}
				}
			} else {
				v71 = v24;
				break 'b14;
			}
		}
		return v71;
	}
}

/// `span_set`, called.
pub(super) unsafe fn i53410e3ed883f9be(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) {
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v23: i64;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 2]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<2, 4>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words2(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words2(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `k0_pass_keep`'s chunk of every lane.
pub(super) unsafe fn i535becd890a2d5db(cx: Cx) {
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
	i7575b50a1858aa9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `packed_perm`, called.
pub(super) unsafe fn i53bfa143d86dd571(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v45: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v36: R<2>;
	let mut v60: R<2>;
	v5 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v11 = 0u64;
	v16 = (((40u32 & ((!7u32)))) as i64);
	v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
	v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	(v28, v29, v30, v31) = (v5, splat(0u32 as u32), splat64(v11 as u64), v9);
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(v29, splat(v26 as u32));
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v45 = mul_r(v29, splat(200u32 as u32));
					v47 = add64(splat64(v24 as u64), cat_w(v45, R([vdupq_n_u32(0); 2])));
					v49 = ld_u32((0u64.wrapping_add((v24 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v41, v45), 1);
					v51 = ceq_r(v49, a1);
					v52 = and_r(v41, v51);
					v53 = bsl_w(v52, v47, v30);
					v54 = orr_r(v31, v52);
					v55 = bic_r(v41, v54);
					v56 = any(&v55);
					if v56 {
						v60 = bsl_r(v55, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31) = (v55, v60, v53, v54);
						continue 'l1;
					} else {
						(v34, v35) = (v54, v53);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v5, v34);
		return bsl_w(v36, splat64(0u64 as u64), v35);
	}
}

/// `named_row`, called.
pub(super) unsafe fn i54154a8c226a28e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v36: R<4>;
	let mut v38: u64;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v54: u32;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: u32;
	v0 = k;
	v15 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v23 = (cx.fp as u64).wrapping_add(7424);
	core::ptr::write_bytes((v23 as u64) as *mut u8, 0, 12);
	(((v23 as u64)) as *mut u32).write_unaligned(v15);
	v26 = (cx.fp as u64).wrapping_add(7428);
	(((v26 as u64)) as *mut u32).write_unaligned(v17);
	v28 = (cx.fp as u64).wrapping_add(7432);
	(((v28 as u64)) as *mut u32).write_unaligned(v19);
	(v31, v32) = (0u32, splat(0u32 as u32));
	'l1: loop {
		'b5: {
			v33 = any(&v0);
			if v33 {
				v35 = 0u32;
				'l4: loop {
					v36 = fla((cx.fp as u64).wrapping_add(8448), 32);
					v38 = ((v35 as u64)).wrapping_mul(8u64);
					v39 = add64(v36, splat64(v38 as u64));
					v40 = (v20 as u32);
					v44 = (((v23.wrapping_add((((v31 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v45 = v44.wrapping_add(v35);
					v46 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v40, a2);
					v47 = fla((cx.fp as u64).wrapping_add(17152), 80);
					i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, a0, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(29184), &v0, 80);
					v51 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v0, v47, a2, splat(v45 as u32));
					{ let i = words2(iota(0)); stj_u64(v0, v51, |j| (((cx.fp as u64).wrapping_add(8448).wrapping_add((v38 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					if v33 {
						v64 = v35.wrapping_add(1u32);
						if v33 {
							if ((v64 < 4u32)) {
								v35 = v64;
								continue 'l4;
							} else {
								break 'b5;
							}
						} else {
							break 'b5;
						}
					} else {
						break 'b5;
					}
				}
			} else {
				break 'b5;
			}
		}
		'b12: {
			v54 = (v22 as u32);
			v55 = fla((cx.fp as u64).wrapping_add(8448), 32);
			v56 = fla((cx.fp as u64).wrapping_add(9472), 12);
			v57 = i5c12e9451c3f04ac(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, splat64(a0 as u64), splat(v54 as u32), v55, v56);
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = any(&v59);
			if v60 {
				v74 = bsl_r(v59, orr_r(v32, splat(1u32.wrapping_shl(v31 as u32) as u32)), v32);
				v77 = add64(a3, splat64((((v31 as u64)).wrapping_mul(4u64)) as u64));
				v78 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 12);
				sta_u32(v77, v59, v78);
				v82 = v74;
				break 'b12;
			} else {
				v82 = v32;
				break 'b12;
			}
		}
		if v33 {
			v84 = v31.wrapping_add(1u32);
			if v33 {
				if ((v84 < 3u32)) {
					(v31, v32) = (v84, v82);
					continue 'l1;
				} else {
					return v82;
				}
			} else {
				return v82;
			}
		} else {
			return v82;
		}
	}
}

/// `change_rows_header_inner`, called.
pub(super) unsafe fn i541a74ef6ea68a7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	v6 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v6, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v6, v95);
		v97 = bic_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			if ((((v110.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v117);
				v120 = (((v67.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, ((v120 as u32)));
				ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v118, v122);
				v124 = (((v116 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v50, v124);
				v126 = (((v50 as u64)) as *const u64).read_unaligned();
				v127 = (((v116 as u64)) as *const u32).read_unaligned();
				v128 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v126, v127);
				v130 = (((v128.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				ieda50419379bf85a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v97, v125, v130);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_stats`, called.
pub(super) unsafe fn i541ef593bb211bfa(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v17: i64;
	let mut v19: u64;
	let mut v23: i64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: i64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v67: u64;
	let mut v71: i64;
	let mut v73: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v83: i64;
	let mut v85: u64;
	v0 = k;
	v14 = (cx.fp as u64).wrapping_add(512);
	v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	(((v14 as u64)) as *mut i64).write_unaligned(v17);
	v19 = (cx.fp as u64).wrapping_add(520);
	v23 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v19 as u64)) as *mut i64).write_unaligned(v23);
	v25 = (cx.fp as u64).wrapping_add(552);
	v29 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v25 as u64)) as *mut u64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(560);
	v35 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v31 as u64)) as *mut i64).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(568);
	v41 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v37 as u64)) as *mut u64).write_unaligned(v41);
	v43 = (cx.fp as u64).wrapping_add(576);
	v47 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v43 as u64)) as *mut i64).write_unaligned(v47);
	v49 = (cx.fp as u64).wrapping_add(584);
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v49 as u64)) as *mut u64).write_unaligned(v53);
	v55 = (cx.fp as u64).wrapping_add(592);
	v59 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v55 as u64)) as *mut u32).write_unaligned(v59);
	v61 = (cx.fp as u64).wrapping_add(596);
	v65 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v61 as u64)) as *mut u32).write_unaligned(v65);
	v67 = (cx.fp as u64).wrapping_add(528);
	v71 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v67 as u64)) as *mut i64).write_unaligned(v71);
	v73 = (cx.fp as u64).wrapping_add(536);
	v77 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v73 as u64)) as *mut i64).write_unaligned(v77);
	v79 = (cx.fp as u64).wrapping_add(544);
	v83 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(v83);
	v85 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((v14 as u64) as *const u8, (v85 as u64) as *mut u8, 88);
	return ;
}

/// `merge_xpasses_more`, called.
pub(super) unsafe fn i5433aae328578010(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v6: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v51: bool;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v62: bool;
	let mut v54: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v60: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v93: bool;
	let mut v85: u32;
	let mut v87: u64;
	let mut v88: u32;
	let mut v91: bool;
	'b3: {
		v6 = k;
		v15 = (cx.fp as u64).wrapping_add(7424);
		v16 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 208);
		v21 = (cx.fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(7628);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v24, v26);
		v29 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v32 = (((v22 as u64)) as *const u32).read_unaligned();
		v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v51 = false;
			break 'b3;
		} else {
			'b6: {
				v42 = (((v21 as u64)) as *const u64).read_unaligned();
				core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v44 = (((v34 as u64)) as *const u64).read_unaligned();
				v46 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v47 = v42.wrapping_add(24u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				if ((v48 >= v46)) {
					v62 = false;
					break 'b6;
				} else {
					v54 = 16u32.wrapping_mul(v48);
					(((v47 as u64)) as *mut u32).write_unaligned(v54);
					v56 = v42.wrapping_add(28u64);
					v57 = (((v56 as u64)) as *const u32).read_unaligned();
					(((v56 as u64)) as *mut u32).write_unaligned(((v57 ^ 1u32)));
					v60 = (v54 < v46);
					v62 = v60;
					break 'b6;
				}
			}
			'b9: {
				v63 = (((v21 as u64)) as *const u64).read_unaligned();
				v64 = (cx.fp as u64).wrapping_add(25600);
				i2deba05a353074f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v15);
				v66 = (cx.fp as u64).wrapping_add(55296);
				core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 216);
				v68 = (((v64 as u64)) as *const u32).read_unaligned();
				v69 = (cx.fp as u64).wrapping_add(32512);
				i2deba05a353074f0(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v15);
				core::ptr::copy((v66 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v73 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v74 = v68.wrapping_add(v73);
				core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v76 = (((v34 as u64)) as *const u64).read_unaligned();
				v78 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v74.wrapping_mul(v78);
				v80 = v63.wrapping_add(32u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				if ((v81 >= v79)) {
					v93 = false;
					break 'b9;
				} else {
					v85 = 16u32.wrapping_mul(v81);
					(((v80 as u64)) as *mut u32).write_unaligned(v85);
					v87 = v63.wrapping_add(36u64);
					v88 = (((v87 as u64)) as *const u32).read_unaligned();
					(((v87 as u64)) as *mut u32).write_unaligned(((v88 ^ 1u32)));
					v91 = (v85 < v79);
					v93 = v91;
					break 'b9;
				}
			}
			if v62 {
				v51 = v62;
				break 'b3;
			} else {
				v51 = v93;
				break 'b3;
			}
		}
	}
	return v51;
}

/// `rows_init`, called.
pub(super) unsafe fn i5433e02c68075488(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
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
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `clif_f17_size`, called.
pub(super) unsafe fn i5446b50c181b3baf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i6742f808a9883b62(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i544799747cc2ea2f(cx: Cx) {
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
	i75d843c971a75ae7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_args`, called.
pub(super) unsafe fn i5479005fb7abcee4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: i32, a4: R<2>, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v32: R<2>;
	let mut v51: i64;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: i64;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	v0 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = a0.wrapping_add(8u64);
	v18 = (((v17 as u64)) as *const u64).read_unaligned();
	v19 = a0.wrapping_add(32u64);
	v20 = (((v17 as u64)) as *const u64).read_unaligned();
	v21 = ie90fbac569dc9099(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v18, v19, v20, a4);
	(v23, v24, v25, v26, v27) = (v0, v21, v8, splat((0i64 as i32) as u32), splat(v11 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v36 = cne_r(v24, splat(4294967295u32 as u32));
				v37 = and_r(v23, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = icfff540080569d0a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v37, a0, v24);
						v43 = ceq_r(v41, R([vdupq_n_u32(0); 2]));
						v44 = and_r(v37, v43);
						v45 = bic_r(v37, v44);
						v46 = bic_r(v45, v25);
						v47 = any(&v46);
						if v47 {
							v51 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v52 = (a2 as i64);
							v53 = (a3 as i64);
							v54 = ((-1i64 as i32) as i64);
							v56 = bsl_r(v46, add_r(v26, splat((1i64 as i32) as u32)), v26);
							v57 = sx64(v26);
							ic966999b6619354d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a1, 2u32, v51, v52, v53, v54, v57, cat_w(v24, R([vdupq_n_u32(0); 2])));
							v60 = i9ef3f85049e6f5a0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, a0, a1, v24, a5);
							v62 = cne_r(v60, splat(4294967295u32 as u32));
							v63 = and_r(v46, v62);
							v64 = bsl_r(v63, v60, v27);
							v65 = orr_r(v25, v63);
							(v68, v69, v70) = (v65, v56, v64);
							break 'b9;
						} else {
							(v68, v69, v70) = (v25, v26, v27);
							break 'b9;
						}
					}
					v71 = bic_r(v37, v68);
					v72 = any(&v71);
					if v72 {
						v74 = i31dae13028fcbcd0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v71, a0, a4, v24);
						v75 = bsl_r(v71, v74, v24);
						(v23, v24, v25, v26, v27) = (v71, v75, v68, v69, v70);
						continue 'l1;
					} else {
						(v30, v31) = (v68, v70);
						break 'b6;
					}
				} else {
					(v30, v31) = (v25, v27);
					break 'b6;
				}
			} else {
				(v30, v31) = (v25, v27);
				break 'b6;
			}
		}
		v32 = bic_r(v0, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i547a602c5dda9e50(cx: Cx) {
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
	ie387f561c604e30b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_step`, called.
pub(super) unsafe fn i54dbd0ecaeca633f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v29: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v51: R<2>;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, splat(0u32 as u32), v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(v25, splat(a2 as u32));
				v34 = and_r(v31, clt_r(v25, v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v51 = bsl_r(v35, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26) = (v35, v51, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `ix_of`, called.
pub(super) unsafe fn i55247142ae5df77f(cx: Cx, k: R<2>, a0: R<4>, a1: u64) {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<4>;
	let mut v21: u64;
	let mut v25: R<4>;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v38: u64;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v58: R<4>;
	'b3: {
		v1 = k;
		v8 = fla((cx.fp as u64).wrapping_add(6912), 472);
		v9 = fla((cx.fp as u64).wrapping_add(22016), 216);
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla((cx.fp as u64).wrapping_add(67584), 216);
			cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(67584), &v1, 216);
			break 'b3;
		} else {
			ie99d8cd4c4215998(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = (cx.fp as u64).wrapping_add(67584);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 216), [(v21 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 472), at((cx.fp as u64).wrapping_add(22016), iota(0), 216), &v1, 216);
		v25 = fla((cx.fp as u64).wrapping_add(7128), 472);
		v27 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v1, splat(((v27 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla((cx.fp as u64).wrapping_add(28928), 240);
		if v14 {
			i258e3e056a67b312(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, splat64(a1 as u64));
			v34 = fla((cx.fp as u64).wrapping_add(69120), 240);
			cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(69120), &v1, 240);
			break 'b6;
		} else {
			ib58f5c8bfff4796d(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, a1);
			v38 = (cx.fp as u64).wrapping_add(69120);
			cpy(at((cx.fp as u64).wrapping_add(28928), iota(0), 240), [(v38 as u64); 8], &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64).wrapping_add(28928), iota(0), 240), &v1, 240);
	v42 = fla((cx.fp as u64).wrapping_add(7132), 472);
	v43 = iaa677c3874e3e397(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words2(iota(0)); stj_u32(v1, v43, |j| (((cx.fp as u64).wrapping_add(7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(7136), 472);
	v46 = ld_u32(((cx.fp as u64).wrapping_add(7128)) as *const u8, iota(0), 472);
	v47 = add_r(v46, splat(8u32 as u32));
	v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v47), 1);
	{ let i = words2(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v52 = fla((cx.fp as u64).wrapping_add(7140), 472);
	{ let i = words2(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v55 = v1;
	'l7: loop {
		'b12: {
			v56 = any(&v55);
			if v56 {
				v61 = ld_u32(((cx.fp as u64).wrapping_add(7140)) as *const u8, iota(0), 472);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(7132)) as *const u8, iota(0), 472);
				v64 = clt_r(v61, v62);
				v65 = and_r(v55, v64);
				v66 = any(&v65);
				if v66 {
					v69 = ld_u32(((cx.fp as u64).wrapping_add(7140)) as *const u8, iota(0), 472);
					{ let i = words2(iota(0)); stj_u32(v65, mul_r(v69, splat(2u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v55 = v65;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v58 = fla((cx.fp as u64).wrapping_add(36864), 472);
		cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(6912), &v1, 472);
		return ;
	}
}

/// `ch_derived`, called.
pub(super) unsafe fn i55379db984fcbc2a(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: bool;
	let mut v8: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0i64;
		v14 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v20 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v18 = i31a40b9214f30f1d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, v14);
			(v22, v23, v24, v25, v26) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = clt_r(v23, v18);
						v36 = and_r(v22, v35);
						v37 = any(&v36);
						if v37 {
							'b12: {
								v40 = i08201e93a4dd3b52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, v14, v23);
								v41 = v40;
								v42 = and_r(v36, v41);
								v43 = any(&v42);
								if v43 {
									v46 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v14, v23);
									v47 = fla((cx.fp as u64).wrapping_add(14592), 80);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, a0, v46);
									v49 = fla((cx.fp as u64).wrapping_add(26624), 80);
									cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v42, 80);
									v51 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v42, v47, v23, splat(2u32 as u32));
									v52 = bsl_w(v42, v51, v24);
									v54 = bsl_r(v42, eq64(v52, a1), v40);
									(v57, v58) = (v54, v52);
									break 'b12;
								} else {
									(v57, v58) = (v40, v24);
									break 'b12;
								}
							}
							v59 = v57;
							v60 = and_r(v36, v59);
							v61 = bsl_r(v60, splat(if true { u32::MAX } else { 0 }), v25);
							v62 = orr_r(v26, v60);
							v63 = bic_r(v36, v62);
							v64 = any(&v63);
							if v64 {
								v67 = bsl_r(v63, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v63, v67, v58, v61, v62);
								continue 'l4;
							} else {
								(v29, v30) = (v62, v61);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v2, v29);
				v32 = bsl_r(v31, splat(if false { u32::MAX } else { 0 }), v30);
				v20 = v32;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i5567cc9354c38ff7(cx: Cx, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v2: u32;
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 2]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words2(v9); let ys = words2(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_arity`, called.
pub(super) unsafe fn i560131e7d22011d0(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v14, v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, a0, v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v14, v29);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i6dda1517973bf64d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							v71 = bsl_r(v37, v70, v29);
							(v28, v29, v30, v31, v32) = (v37, v71, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

