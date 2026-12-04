//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2c4ef9403624ad4(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v189: u32;
	let mut v137: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v226: u32;
	let mut v194: u64;
	let mut v196: u64;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v173: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v232: u8;
	let mut v234: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v307: u64;
	let mut v309: R<1>;
	let mut v243: R<1>;
	let mut v249: R<1>;
	let mut v247: R<1>;
	let mut v313: R<2>;
	let mut v314: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: u64;
	let mut v326: R<1>;
	let mut v185: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: u64;
	let mut v259: u64;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v266: R<1>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v276: R<1>;
	let mut v279: u64;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v286: R<1>;
	let mut v289: u64;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: R<1>;
	let mut v241: bool;
	let mut v299: u32;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = ic3358d6d7b1af138(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
				v88 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), splat(a1 as u32));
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
				(((a0.wrapping_add(((v106.wrapping_add(v108) as u64))) as u64)) as *mut u32).write_unaligned((words1(v100)[last(&v18)] as u32));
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
										v150 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v144, splat64(a0 as u64), splat(a1 as u32), v124);
										v158 = bsl_r(v144, and_r((lo::<1, 2>(shr64(mul64(v150, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v125);
										v161 = add64(v149, mul64(cat_w(v158, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v163 = { let a = l64(v161); let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v144); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
								v227 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v226 as u32));
								v228 = v227;
								v232 = (((a0.wrapping_add(((376u32.wrapping_add(v226) as u64))) as u64)) as *const u8).read_unaligned();
								v234 = (((v232 as u32)) == 1u32);
								v235 = v228;
								v237 = eor_r(v235, splat64(9223372036854775808u64 as u64));
								if v234 {
									v243 = lo::<1, 2>(v237);
									v249 = v243;
									break 'b34;
								} else {
									v247 = eor_r(((lo::<1, 2>(v235))), splat(2147483648u32 as u32));
									v249 = v247;
									break 'b34;
								}
							}
							'b37: {
								if v234 {
									v252 = lo::<1, 2>(shr64(v237, (32u64 as u32) % 64));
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
								v260 = { let a = [(v259 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v262 = clt_r(v249, v260);
								v263 = and_r(v18, v262);
								v264 = any(&v263);
								if v264 {
									{ let b = bits(&v263); let xs = words1(v249); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v259 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b40;
								} else {
									break 'b40;
								}
							}
							'b43: {
								v269 = v259.wrapping_add(4u64);
								v270 = { let a = [(v269 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v272 = cgt_r(v249, v270);
								v273 = and_r(v18, v272);
								v274 = any(&v273);
								if v274 {
									{ let b = bits(&v273); let xs = words1(v249); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v269 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
									break 'b43;
								} else {
									break 'b43;
								}
							}
							'b46: {
								v279 = v259.wrapping_add(8u64);
								v280 = { let a = [(v279 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v282 = clt_r(v255, v280);
								v283 = and_r(v18, v282);
								v284 = any(&v283);
								if v284 {
									{ let b = bits(&v283); let xs = words1(v255); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v279 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
									break 'b46;
								} else {
									break 'b46;
								}
							}
							'b49: {
								v289 = v259.wrapping_add(12u64);
								v290 = { let a = [(v289 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v292 = cgt_r(v255, v290);
								v293 = and_r(v18, v292);
								v294 = any(&v293);
								if v294 {
									{ let b = bits(&v293); let xs = words1(v255); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v289 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
				v199 = add64(splat64(v196 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v201 = { let a = at(0u64.wrapping_add((v196 as u64)), v100, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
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
					{ let a = [(v307 as u64); 16]; let xs = words1(v220); let ys = [0; 16]; let b = bits(&v223); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v313 = mul64(v40, splat64(((a2 as u64)) as u64));
			v314 = a0.wrapping_add(636u64);
			v315 = lo::<1, 2>(v313);
			v316 = { let a = [(v314 as u64); 16]; let xs = words1(v315); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v319 = clt_r(add_r(v316, v315), v316);
			v320 = bic_r(v18, v319);
			v321 = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32));
			v322 = a0.wrapping_add(640u64);
			{ let a = [(v322 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v313, (32u64 as u32) % 64))), v321)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id323151a1ca060b5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = ib07f444418e51258(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `room_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id32c46c08821dcec(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	v0 = k;
	v12 = (cx.fp as u64 + 2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (cx.fp as u64 + 2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (cx.fp as u64 + 2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (cx.fp as u64 + 2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i79e90bfb2fc83bd7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, splat(0u32 as u32));
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(v35, v31);
				v41 = and_r(v38, clt_r(v35, splat(9u32 as u32)));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add64(splat64(a2 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v49 = add_r(v21, splat(32u32 as u32));
					v51 = add_r(v49, mul_r(splat(4u32 as u32), v35));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v42, v35), 4);
					{ let i = words1(v35); stj_u32(v42, add_r(v55, v54), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v63 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35) = (v58, v63);
						continue 'l3;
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

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id372e6c478febe0f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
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
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25600, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28928, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25680, 104);
				v104 = ld_u32(((cx.fp as u64 + 25680)) as *const u8, iota(0), 104);
				v105 = fla(cx.fp as u64 + 25688, 104);
				v106 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
				v108 = cgt_r(v106, splat(1u32 as u32));
				v109 = and_r(v100, v108);
				v110 = bic_r(v100, v108);
				v111 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
				v114 = bsl_r(v100, mul_r(v104, bsl_r(v110, splat(1u32 as u32), v111)), splat(0u32 as u32));
				v29 = v114;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = i8eb46c88dca80e2f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `plan_order_order_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id37a358c4c3bc150(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v42: R<1>;
	'b5: {
		v5 = k;
		v13 = (l64(a0)[first(&v5)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v5, v15);
		v17 = (l64(a3)[first(&v5)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a2.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
			if ((v25 != 0u64)) {
				v33 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v34 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v5, a0, splat(v33 as u32));
				v36 = lda_u32(add64(v34, splat64(320u64 as u64)), v5);
				v30 = v36;
				break 'b5;
			} else {
				v39 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				v40 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v5, a0, splat(v39 as u32));
				v42 = lda_u32(add64(v40, splat64(452u64 as u64)), v5);
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = if95cfb7b14246543(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v13, a1, a2, v17, a4, a5);
			v30 = splat(v28 as u32);
			break 'b5;
		}
	}
	return v30;
}

/// `merge_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id386d4e572150d27(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v55: i64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v104: u32;
	let mut v85: u32;
	let mut v90: u32;
	let mut v108: u32;
	let mut v112: u64;
	let mut v115: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: u64;
	let mut v134: u32;
	let mut v135: bool;
	let mut v149: R<1>;
	let mut v146: u32;
	let mut v147: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v150: bool;
	let mut v158: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v166: u32;
	let mut v160: i32;
	let mut v162: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: R<2>;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: i64;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v381: R<2>;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v384: R<1>;
	let mut v385: u32;
	let mut v386: R<1>;
	let mut v389: R<1>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<2>;
	let mut v401: u32;
	let mut v351: bool;
	let mut v405: bool;
	let mut v354: R<1>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v361: R<2>;
	let mut v412: R<2>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v477: R<2>;
	let mut v416: R<1>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v378: R<1>;
	let mut v478: R<1>;
	let mut v479: u32;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<2>;
	let mut v495: u32;
	let mut v433: u32;
	let mut v435: u64;
	let mut v437: u32;
	let mut v439: u64;
	let mut v442: u64;
	let mut v443: u32;
	let mut v462: u64;
	let mut v505: R<2>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v444: u32;
	let mut v449: u32;
	let mut v451: u64;
	let mut v455: u32;
	let mut v457: u64;
	let mut v458: i64;
	let mut v506: R<2>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v512: R<1>;
	let mut v515: R<2>;
	let mut v518: R<1>;
	let mut v521: R<2>;
	let mut v467: u64;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v529: u32;
	let mut v531: u64;
	let mut v533: u32;
	let mut v535: u64;
	let mut v468: u32;
	let mut v538: u64;
	let mut v539: u32;
	let mut v558: u64;
	let mut v540: u32;
	let mut v545: u32;
	let mut v547: u64;
	let mut v551: u32;
	let mut v553: u64;
	let mut v554: i64;
	let mut v563: u64;
	let mut v564: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v55 = 0i64;
		v58 = 0u64;
		v61 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v67 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v71 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v67 >= v71)) {
				return;
			} else {
				v76 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v81 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v76 >= v81)) {
					return;
				} else {
					v85 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v90 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v85 >= v90)) {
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
	v95 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v96 = iota(cx.lid0);
	v97 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v98 = (cx.fp as u64 + 16896);
	v99 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v101 = (cx.fp as u64 + 80896);
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v99 as u64) as *mut u8, 176); }
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	v104 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v95);
	if ((v104 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v108 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v104);
			v112 = v11.wrapping_add((((v104.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v115 = v12.wrapping_add(((v104.wrapping_mul(v63) as u64)));
			v121 = ((v104.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v122 = v14.wrapping_add(v121);
			v123 = v15.wrapping_add(v121);
			v124 = v95.wrapping_sub(v108);
			v126 = ceq_r(v96, splat(0u32 as u32));
			v127 = any(&v126);
			if v127 {
				'b17: {
					v129 = v42.wrapping_add(0u64);
					v134 = (((v122.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v135 = (v124 >= v134);
					if v135 {
						v149 = splat(if v135 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v146 = (((v123.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v147 = (v146 != 0u32);
							if v147 {
								v158 = splat(if v147 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v154 = (((v123.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v156 = bsl_r(v126, splat(if ((v154 != 0u32)) { u32::MAX } else { 0 }), splat(if v147 { u32::MAX } else { 0 }));
								v158 = v156;
								break 'b24;
							}
						}
						v160 = (words1(and_r(v158, splat(1)))[first(&v126)] as i32);
						v162 = bsl_r(v126, splat(if ((v160 != 0)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v149 = v162;
						break 'b17;
					}
				}
				'b27: {
					v150 = (words1(v149)[first(&v126)] != 0);
					if v150 {
						v166 = 1u32;
						break 'b27;
					} else {
						v166 = 0u32;
						break 'b27;
					}
				}
				(((v129 as u64)) as *mut u32).write_unaligned(v166);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v140 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v141 = (v140 != 0u32);
		if v141 {
			return;
		} else {
			'b28: {
				v170 = fla(cx.fp as u64 + 29184, 216);
				v171 = fla(cx.fp as u64 + 36096, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v112, v115, false);
				v173 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v176 = fla(cx.fp as u64 + 43008, 64);
				v177 = v112.wrapping_add(4u64);
				v178 = (((v177 as u64)) as *const u32).read_unaligned();
				v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v178);
				v180 = fla(cx.fp as u64 + 29396, 216);
				v181 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v182 = fla(cx.fp as u64 + 45056, 64);
				v184 = splat(if ((v179 == v179)) { u32::MAX } else { 0 });
				v185 = bic_r(v9, v184);
				v186 = any(&v185);
				if v186 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v179 as u64), v181);
					v189 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v179, v181);
					v193 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v197 = (((v177 as u64)) as *const u32).read_unaligned();
				v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v197);
				v199 = fla(cx.fp as u64 + 47360, 104);
				v201 = (((v112.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v98, v201);
				v203 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v205 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v208 = fla(cx.fp as u64 + 50688, 104);
				v210 = splat(if ((v202 == v202)) { u32::MAX } else { 0 });
				v211 = bic_r(v9, v210);
				v212 = (l64(v170)[first(&v9)] as u64);
				v214 = eq64(v170, splat64(v212 as u64));
				v215 = bic_r(v9, v214);
				v216 = orr_r(v211, v215);
				v217 = any(&v216);
				if v217 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v202 as u64), v170, v207);
					v220 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v202, v212, v207);
					v224 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v9, 104);
				v228 = fla(cx.fp as u64 + 54016, 288);
				v230 = splat(if ((v198 == v198)) { u32::MAX } else { 0 });
				v231 = bic_r(v9, v230);
				v232 = orr_r(v215, v231);
				v233 = any(&v232);
				if v233 {
					i1f6a6e7443c7653f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v170, splat64(v198 as u64));
					v236 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				} else {
					i0297964fea36b903(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v212, v198);
					v240 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				}
			}
			v243 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v9, 104);
			v245 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v9, 288);
			(v248, v249, v250) = (v9, splat(v124 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v251 = any(&v248);
					if v251 {
						v266 = add64(v245, splat64(12u64 as u64));
						v268 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v269 = add64(v266, v268);
						v270 = lda_u32(v269, v248);
						v272 = add64(add64(v245, splat64(24u64 as u64)), v268);
						v273 = lda_u32(v272, v248);
						v276 = cge_r(v249, mul_r(v270, v273));
						v277 = and_r(v248, v276);
						v278 = any(&v277);
						if v278 {
							v281 = lda_u32(v269, v277);
							v282 = lda_u32(v272, v277);
							v285 = bsl_r(v277, sub_r(v249, mul_r(v281, v282)), v249);
							v287 = bsl_r(v277, add_r(v250, splat(1u32 as u32)), v250);
							(v248, v249, v250) = (v277, v285, v287);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v253 = add64(v245, splat64(24u64 as u64));
					v255 = mul64(cat_w(v250, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v256 = add64(v253, v255);
					v257 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v258 = { let w0 = words1(v249); let w1 = words1(v257); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v259 = lda_u32(v256, R([vdupq_n_u32(u32::MAX); 1]));
					v260 = { let w0 = words1(v249); let w1 = words1(v259); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v262 = ceq_r(v250, splat(0u32 as u32));
					v263 = bic_r(v9, v262);
					v264 = any(&v262);
					if v264 {
						v291 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v262, add64(v245, splat64(40u64 as u64)));
						v294 = v291;
						break 'b43;
					} else {
						v294 = splat(v44 as u32);
						break 'b43;
					}
				}
				'b46: {
					v295 = any(&v263);
					if v295 {
						v298 = lda_u32(add64(v245, v255), v263);
						v300 = add_r(add_r(v298, splat(40u32 as u32)), splat(0u32 as u32));
						v303 = ld_u32((0u64.wrapping_add((v198 as u64))) as *const u8, ix_on(v263, v300), 1);
						v304 = bsl_r(v263, v303, v294);
						v307 = v304;
						break 'b46;
					} else {
						v307 = v294;
						break 'b46;
					}
				}
				v309 = mul_r(add_r(v260, splat(1u32 as u32)), splat(1024u32 as u32));
				v311 = clt_r(v309, v307);
				v312 = bic_r(v9, v311);
				v313 = bsl_r(v312, v307, v309);
				v314 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v316 = add_r(mul_r(v260, splat(1024u32 as u32)), v96);
				(v318, v319, v320, v321, v322, v323, v324) = (v9, v316, splat64(v55 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v55 as u64), splat64(v314 as u64), splat64(v55 as u64));
				'l47: loop {
					'b52: {
						v325 = any(&v318);
						if v325 {
							v335 = clt_r(v319, v313);
							v336 = and_r(v318, v335);
							v337 = any(&v336);
							if v337 {
								'b56: {
									v340 = and_r(v336, v262);
									v341 = bic_r(v336, v262);
									v342 = any(&v340);
									if v342 {
										v346 = id7f47c8afd6f3234(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v340, add64(v245, splat64(40u64 as u64)), v319, v258);
										v347 = bsl_w(v340, v346, v320);
										v350 = v347;
										break 'b56;
									} else {
										v350 = v320;
										break 'b56;
									}
								}
								'b63: {
									v351 = any(&v341);
									if v351 {
										v354 = lda_u32(add64(v245, v255), v341);
										v356 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v341, splat64(v198 as u64), add_r(v354, splat(40u32 as u32)), v319, v258);
										v358 = bsl_w(v341, v356, v350);
										v361 = v358;
										break 'b63;
									} else {
										v361 = v350;
										break 'b63;
									}
								}
								v363 = lt64s(v361, v321);
								v364 = and_r(v336, v363);
								v365 = bic_r(v336, v363);
								v367 = bsl_w(v365, v321, bsl_w(v364, v361, v322));
								v368 = bsl_w(v336, v367, v321);
								v370 = lt64s(v323, v361);
								v371 = and_r(v336, v370);
								v372 = bic_r(v336, v370);
								v374 = bsl_w(v372, v323, bsl_w(v371, v361, v324));
								v375 = bsl_w(v336, v374, v323);
								if v337 {
									v378 = bsl_r(v336, add_r(v319, splat(v97 as u32)), v319);
									(v318, v319, v320, v321, v322, v323, v324) = (v336, v378, v361, v368, v367, v375, v374);
									continue 'l47;
								} else {
									(v327, v328) = (v368, v375);
									break 'b52;
								}
							} else {
								(v327, v328) = (v321, v323);
								break 'b52;
							}
						} else {
							(v327, v328) = (v321, v323);
							break 'b52;
						}
					}
					v329 = v327;
					v330 = and_r(v96, splat(15));
					v331 = R(core::array::from_fn(|r| vshlq_u32(v96.0[r], vdupq_n_s32(-4))));
					v332 = v97.checked_div(16u32).unwrap_or(0);
					(v381, v382, v383) = (v329, 1u32, splat64(v58 as u64));
					'l55: loop {
						v384 = lo::<1, 2>(v381);
						v385 = (v382 & 15u32);
						v386 = { let v = words1(v384); let l = words1(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v389 = { let v = words1((lo::<1, 2>(shr64(v381, (32u64 as u32) % 64)))); let l = words1(splat(v385 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v391 = shl64(cat_w(v389, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v393 = orr_r(v391, cat_w(v386, R([vdupq_n_u32(0); 1])));
						v394 = v381;
						v397 = lt64s(v394, v393);
						v398 = bic_r(v9, v397);
						v400 = bsl_w(v398, v393, bsl_w(v397, v381, v383));
						v401 = v382.wrapping_shl(1u32 as u32);
						if ((v401 < 16u32)) {
							(v381, v382, v383) = (v400, v401, v400);
							continue 'l55;
						} else {
							'b64: {
								v405 = (v332 <= 1u32);
								if v405 {
									v412 = v400;
									break 'b64;
								} else {
									'b70: {
										v409 = ceq_r(v330, splat(0u32 as u32));
										v410 = any(&v409);
										if v410 {
											v416 = mul_r(splat(2u32 as u32), v331);
											v419 = add64(splat64(v43 as u64), mul64(cat_w(v416, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v416); stj_u32(v409, (lo::<1, 2>(v400)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v422 = add_r(v416, splat(1u32 as u32));
											v425 = add64(splat64(v43 as u64), mul64(cat_w(v422, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v422); stj_u32(v409, (lo::<1, 2>(shr64(v400, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v433 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v435 = ((v433 as u64)).wrapping_shl(32u64 as u32);
										v437 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v439 = (v435 | ((v437 as u64)));
										if ((1u32 < v332)) {
											(v442, v443) = (v439, 1u32);
											'l77: loop {
												'b87: {
													v444 = 2u32.wrapping_mul(v443);
													v449 = (((v43.wrapping_add((((v444.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v451 = ((v449 as u64)).wrapping_shl(32u64 as u32);
													v455 = (((v43.wrapping_add((((v444 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v457 = (v451 | ((v455 as u64)));
													v458 = (v442 as i64);
													if ((v458 < ((v457 as i64)))) {
														v467 = v442;
														break 'b87;
													} else {
														v467 = v457;
														break 'b87;
													}
												}
												v468 = v443.wrapping_add(1u32);
												if ((v468 < v332)) {
													(v442, v443) = (v467, v468);
													continue 'l77;
												} else {
													v462 = v467;
													break 'b78;
												}
											}
										} else {
											v462 = v439;
											break 'b78;
										}
									}
									v412 = splat64(v462 as u64);
									break 'b64;
								}
							}
							v413 = v412;
							v414 = v328;
							(v475, v476, v477) = (v414, 1u32, splat64(v58 as u64));
							'l69: loop {
								v478 = lo::<1, 2>(v475);
								v479 = (v476 & 15u32);
								v480 = { let v = words1(v478); let l = words1(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v483 = { let v = words1((lo::<1, 2>(shr64(v475, (32u64 as u32) % 64)))); let l = words1(splat(v479 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v485 = shl64(cat_w(v483, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v487 = orr_r(v485, cat_w(v480, R([vdupq_n_u32(0); 1])));
								v488 = v475;
								v491 = lt64s(v488, v487);
								v492 = bic_r(v9, v491);
								v494 = bsl_w(v492, v475, bsl_w(v491, v487, v477));
								v495 = v476.wrapping_shl(1u32 as u32);
								if ((v495 < 16u32)) {
									(v475, v476, v477) = (v494, v495, v494);
									continue 'l69;
								} else {
									'b79: {
										if v405 {
											v505 = v494;
											break 'b79;
										} else {
											'b86: {
												v502 = ceq_r(v330, splat(0u32 as u32));
												v503 = any(&v502);
												if v503 {
													v512 = mul_r(splat(2u32 as u32), v331);
													v515 = add64(splat64(v43 as u64), mul64(cat_w(v512, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v512); stj_u32(v502, (lo::<1, 2>(v494)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v518 = add_r(v512, splat(1u32 as u32));
													v521 = add64(splat64(v43 as u64), mul64(cat_w(v518, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v518); stj_u32(v502, (lo::<1, 2>(shr64(v494, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v529 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v531 = ((v529 as u64)).wrapping_shl(32u64 as u32);
												v533 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v535 = (v531 | ((v533 as u64)));
												if ((1u32 < v332)) {
													(v538, v539) = (v535, 1u32);
													'l92: loop {
														'b96: {
															v540 = 2u32.wrapping_mul(v539);
															v545 = (((v43.wrapping_add((((v540.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v547 = ((v545 as u64)).wrapping_shl(32u64 as u32);
															v551 = (((v43.wrapping_add((((v540 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v553 = (v547 | ((v551 as u64)));
															v554 = (v538 as i64);
															if ((v554 < ((v553 as i64)))) {
																v563 = v553;
																break 'b96;
															} else {
																v563 = v538;
																break 'b96;
															}
														}
														v564 = v539.wrapping_add(1u32);
														if ((v564 < v332)) {
															(v538, v539) = (v563, v564);
															continue 'l92;
														} else {
															v558 = v563;
															break 'b93;
														}
													}
												} else {
													v558 = v535;
													break 'b93;
												}
											}
											v505 = splat64(v558 as u64);
											break 'b79;
										}
									}
									v506 = v505;
									v508 = cne_r(v96, splat(0u32 as u32));
									v509 = bic_r(v9, v508);
									v510 = any(&v509);
									if v510 {
										v571 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v572 = fla(cx.fp as u64 + 64272, 104);
										v573 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v574 = 16u32.wrapping_mul(v124);
										sta_u64(add64(v571, cat_w(add_r(v573, splat(v574 as u32)), R([vdupq_n_u32(0); 1]))), v509, v413);
										v579 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v580 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v579, cat_w(add_r(add_r(v580, splat(v574 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v509, v506);
										return;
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
	}
}

/// `member_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id38bd9c2220202f3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<1, 2>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i188aea2998c11a4b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 1]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i779acf4345e9dbbd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
					v44 = bsl_r(v37, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v42.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v35);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v35;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = and_r(v3, v48);
			v50 = bic_r(v3, v49);
			v51 = any(&v50);
			if v51 {
				v53 = fla(cx.fp as u64 + 8448, 368);
				v54 = fla(cx.fp as u64 + 20224, 368);
				i98b8fe07e5dc420b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 52224, 368);
				cpy(at((cx.fp as u64 + 20224), iota(0), 368), at((cx.fp as u64 + 52224), iota(0), 368), &v50, 368);
				cpy(at((cx.fp as u64 + 8448), iota(0), 368), at((cx.fp as u64 + 20224), iota(0), 368), &v50, 368);
				v59 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
				(v62, v63, v64, v65) = (v50, v59, v49, splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v62);
						if v66 {
							v74 = cne_r(v63, splat(4294967295u32 as u32));
							v75 = and_r(v62, v74);
							v76 = any(&v75);
							if v76 {
								(v81, v82, v83) = (v75, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l15: loop {
									'b20: {
										v84 = any(&v81);
										if v84 {
											v97 = and_r(clt_r(v82, splat(v24 as u32)), v83);
											v98 = and_r(v81, v97);
											v99 = any(&v98);
											if v99 {
												v103 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i157d8000cbf044be(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, v20, a2, v82);
												v106 = bsl_r(v98, eq64(v103, v104), v83);
												v107 = bic_r(v98, v64);
												v108 = any(&v107);
												if v108 {
													v112 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
													(v81, v82, v83) = (v107, v112, v106);
													continue 'l15;
												} else {
													v86 = v106;
													break 'b20;
												}
											} else {
												v86 = v83;
												break 'b20;
											}
										} else {
											v86 = v83;
											break 'b20;
										}
									}
									v87 = bic_r(v75, v64);
									v88 = v86;
									v89 = and_r(v87, v88);
									v90 = bsl_r(v89, v63, v65);
									v91 = orr_r(v64, v89);
									v92 = bic_r(v75, v91);
									v93 = any(&v92);
									if v93 {
										v115 = i974e345a7871d8c3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
										v116 = bsl_r(v92, v115, v63);
										(v62, v63, v64, v65) = (v92, v116, v91, v90);
										continue 'l9;
									} else {
										(v68, v69) = (v91, v90);
										break 'b14;
									}
								}
							} else {
								(v68, v69) = (v64, v65);
								break 'b14;
							}
						} else {
							(v68, v69) = (v64, v65);
							break 'b14;
						}
					}
					v70 = bic_r(v50, v68);
					v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
					v40 = v71;
					break 'b3;
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id397dd8b37ce2fb2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3cb81618a6045a5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i70a26d471e3763dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

