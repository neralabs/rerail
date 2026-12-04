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
pub(super) unsafe fn i4cc0a6e3b15330f4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: R<2>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<1>;
	let mut v164: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v301: R<2>;
	let mut v302: u64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: u64;
	let mut v314: R<1>;
	let mut v231: R<1>;
	let mut v237: R<1>;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: R<1>;
	let mut v257: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v264: R<1>;
	let mut v267: u64;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v274: R<1>;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<1>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = id049b8827b302248(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<1, 2>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v48); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, splat64(a0 as u64), sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, splat64(a0 as u64), a1, splat(v119 as u32));
											v144 = and_r((lo::<1, 2>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v110); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words1(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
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
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v176 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v176)) {
								v212 = 0u32;
								'l36: loop {
									'b44: {
										v213 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<1, 2>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<1, 2>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<1, 2>(shr64(v223, (32u64 as u32) % 64));
											v243 = v240;
											break 'b47;
										} else {
											v243 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v244 = a0.wrapping_add(776u64);
										v247 = v244.wrapping_add(((16u32.wrapping_mul(v212) as u64)));
										v248 = { let a = [(v247 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words1(v237); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words1(v237); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words1(v243); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words1(v243); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v287 = v212.wrapping_add(1u32);
										if v117 {
											if ((v287 < v176)) {
												v212 = v287;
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
					v180 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v182 = a0.wrapping_add(((v180 as u64)));
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words1(splat(((a2 as u32)) as u32)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v190 = v187;
					v191 = ceq_r(v190, splat((0i64 as i32) as u32));
					v194 = and_r(v191, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v195 = bic_r(v18, v194);
					v196 = bsl_r(v195, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v197 = cne_r(v190, splat((0i64 as i32) as u32));
					v201 = and_r(v197, ceq_r(add_r(v190, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v202 = bic_r(v18, v201);
					v206 = sub_r(v196, bsl_r(v202, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v208 = cne_r(v206, splat((0i64 as i32) as u32));
					v209 = and_r(v18, v208);
					v210 = any(&v209);
					if v210 {
						v295 = a0.wrapping_add(644u64);
						{ let a = [(v295 as u64); 16]; let xs = words1(v206); let ys = [0; 16]; let b = bits(&v209); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<1, 2>(v301);
				v304 = { let a = [(v302 as u64); 16]; let xs = words1(v303); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cfd90d907d7be76(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d0672715c7f1fdb(cx: Cx, k: R<1>, a0: u64) -> u8 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d0ff906fd953fab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v200: R<1>;
	let mut v216: u32;
	let mut v217: u32;
	let mut v218: bool;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v234: R<1>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v257: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v271: R<1>;
	let mut v279: bool;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v293: R<1>;
	let mut v295: u32;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v785: u32;
	let mut v786: R<2>;
	let mut v788: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v343: bool;
	let mut v795: bool;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v335: R<1>;
	let mut v351: u32;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v345: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v797: R<1>;
	let mut v961: bool;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: bool;
	let mut v966: R<1>;
	let mut v967: R<1>;
	let mut v968: bool;
	let mut v963: R<1>;
	let mut v377: u32;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v854: u32;
	let mut v855: u64;
	let mut v856: u32;
	let mut v857: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v864: R<2>;
	let mut v971: u32;
	let mut v972: u32;
	let mut v973: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v416: bool;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: bool;
	let mut v870: bool;
	let mut v981: R<1>;
	let mut v977: R<1>;
	let mut v979: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v836: u32;
	let mut v837: u32;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: bool;
	let mut v948: u32;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v985: R<1>;
	let mut v986: bool;
	let mut v1014: u32;
	let mut v1015: R<2>;
	let mut v1017: R<2>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: u32;
	let mut v426: u32;
	let mut v427: u32;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v878: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v989: u32;
	let mut v993: R<1>;
	let mut v995: R<2>;
	let mut v999: R<1>;
	let mut v1002: R<1>;
	let mut v1021: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v409: R<1>;
	let mut v445: bool;
	let mut v847: R<1>;
	let mut v885: R<1>;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v895: R<1>;
	let mut v898: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v1024: bool;
	let mut v1142: u64;
	let mut v1143: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: bool;
	let mut v1007: R<1>;
	let mut v1035: R<1>;
	let mut v1036: R<1>;
	let mut v1037: bool;
	let mut v1026: R<1>;
	let mut v457: u32;
	let mut v458: u32;
	let mut v460: u32;
	let mut v465: u32;
	let mut v469: u32;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v449: bool;
	let mut v903: u32;
	let mut v904: u32;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1040: u32;
	let mut v1041: u32;
	let mut v1042: bool;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1032: bool;
	let mut v476: bool;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1045: R<1>;
	let mut v1047: R<1>;
	let mut v1050: R<1>;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1068: u32;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<2>;
	let mut v1076: R<2>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v564: R<1>;
	let mut v565: u64;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v919: R<1>;
	let mut v924: R<1>;
	let mut v925: R<1>;
	let mut v926: bool;
	let mut v929: R<1>;
	let mut v930: R<2>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1082: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v491: u32;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v934: u32;
	let mut v935: u32;
	let mut v937: R<1>;
	let mut v938: u32;
	let mut v941: R<2>;
	let mut v931: R<1>;
	let mut v932: bool;
	let mut v1059: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: bool;
	let mut v1134: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v496: bool;
	let mut v554: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v945: R<1>;
	let mut v1090: u32;
	let mut v1091: u32;
	let mut v1092: bool;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v585: u32;
	let mut v586: u64;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v1099: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v550: R<1>;
	let mut v512: u32;
	let mut v513: u64;
	let mut v515: u32;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v521: u32;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v591: bool;
	let mut v1100: R<1>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: bool;
	let mut v527: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v1107: u32;
	let mut v1111: R<1>;
	let mut v1113: R<2>;
	let mut v1117: R<1>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1122: R<2>;
	let mut v1125: R<1>;
	let mut v1126: R<2>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v606: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v1127: R<1>;
	let mut v1128: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v535: R<1>;
	let mut v615: R<1>;
	let mut v622: bool;
	let mut v1131: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v631: u32;
	let mut v632: u32;
	let mut v634: u32;
	let mut v639: u32;
	let mut v643: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v665: u32;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v670: bool;
	let mut v777: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v773: R<1>;
	let mut v680: u32;
	let mut v681: u32;
	let mut v683: R<1>;
	let mut v688: u32;
	let mut v689: u64;
	let mut v691: u32;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v697: u32;
	let mut v698: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v710: R<1>;
	let mut v712: R<2>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v725: R<2>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: bool;
	let mut v760: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v749: R<1>;
	let mut v751: R<1>;
	let mut v769: R<1>;
	v24 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64 + 7936);
	v86 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64 + 48640);
	{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v86 as u64) as *mut u8, 176); }
	{ let f = [(v86 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v85 as u64) as *mut u8, 176); }
	v91 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(16u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v24, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v24, v130);
		v132 = bic_r(v24, v131);
		v133 = any(&v132);
		if v133 {
			'b13: {
				v145 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v146 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v145);
				v148 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v149 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v148);
				v151 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v151);
				v154 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v154);
				v157 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v157);
				v160 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v160);
				v162 = (((v102 as u64)) as *const u32).read_unaligned();
				v164 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v166 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v167 = fla(cx.fp as u64 + 22528, 48);
				v168 = v99.wrapping_add(56u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v169);
				v171 = v99.wrapping_add(60u64);
				v172 = (((v171 as u64)) as *const u32).read_unaligned();
				v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v172);
				v174 = fla(cx.fp as u64 + 24064, 48);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v132, v176);
				v179 = splat(if ((v173 == v173)) { u32::MAX } else { 0 });
				v180 = bic_r(v132, v179);
				v181 = orr_r(v177, v180);
				v182 = any(&v181);
				if v182 {
					ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, splat64(v170 as u64), splat64(v173 as u64), 5u32, v164, 2u32);
					v186 = fla(cx.fp as u64 + 34816, 48);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), at((cx.fp as u64 + 34816), iota(0), 48), &v132, 48);
					break 'b13;
				} else {
					i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v99, v170, v173, 5u32, v164, 2u32);
					v190 = (cx.fp as u64 + 34816);
					cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v190 as u64); 16], &v132, 48);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 22528), iota(0), 48), at((cx.fp as u64 + 24064), iota(0), 48), &v132, 48);
			(v195, v196, v197) = (v132, splat(0u32 as u32), splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v198 = any(&v195);
					if v198 {
						v211 = clt_r(v196, splat(v166 as u32));
						v212 = and_r(v195, v211);
						v213 = any(&v212);
						if v213 {
							'b24: {
								v216 = (words1(v196)[first(&v212)] as u32);
								v217 = i9882444bbb1f1584(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162, v164);
								v218 = (v217 != 4294967295u32);
								if v218 {
									v221 = ia98ea5b08053d12e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v212, v146, v155, v158, v216, v162);
									v222 = bsl_r(v212, v221, splat(if v218 { u32::MAX } else { 0 }));
									v225 = v222;
									break 'b24;
								} else {
									v225 = splat(if v218 { u32::MAX } else { 0 });
									break 'b24;
								}
							}
							v226 = v225;
							v227 = and_r(v212, v226);
							v229 = bsl_r(v227, add_r(v197, splat(1u32 as u32)), v197);
							v230 = bic_r(v212, v131);
							v231 = any(&v230);
							if v231 {
								v234 = bsl_r(v230, add_r(v196, splat(1u32 as u32)), v196);
								(v195, v196, v197) = (v230, v234, v229);
								continue 'l14;
							} else {
								v200 = v229;
								break 'b19;
							}
						} else {
							v200 = v197;
							break 'b19;
						}
					} else {
						v200 = v197;
						break 'b19;
					}
				}
				'b25: {
					v201 = (((v168 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v132, v85, v201);
					v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v205 = cgt_r(v200, splat(0u32 as u32));
					v206 = v205;
					v207 = and_r(v132, v206);
					v208 = any(&v207);
					if v208 {
						v241 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v207, v110, 14u32, cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v204 as u32), v200))), R([vdupq_n_u32(0); 1])));
						v243 = bsl_r(v207, ceq_r(v241, R([vdupq_n_u32(0); 1])), v205);
						v246 = v243;
						break 'b25;
					} else {
						v246 = v205;
						break 'b25;
					}
				}
				v247 = v246;
				v248 = and_r(v132, v247);
				v249 = orr_r(v131, v248);
				v250 = bic_r(v132, v249);
				v251 = any(&v250);
				if v251 {
					'b33: {
						v253 = (((v168 as u64)) as *const u32).read_unaligned();
						v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v250, v85, v253);
						v256 = (((v254.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
						v257 = (v256 != 0u32);
						v258 = splat(if v257 { u32::MAX } else { 0 });
						v259 = and_r(v250, v258);
						v260 = v254.wrapping_add(360u64);
						v261 = (((base_on(&v259, (v260 as u64)) as u64)) as *const u32).read_unaligned();
						v264 = splat(if ((v257 & ((v261 == 0u32)))) { u32::MAX } else { 0 });
						v265 = and_r(v250, v264);
						v266 = any(&v265);
						if v266 {
							(v275, v276, v277, v278) = (v265, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l32: loop {
								'b40: {
									v279 = any(&v275);
									if v279 {
										v287 = clt_r(v276, splat(8u32 as u32));
										v288 = and_r(v275, v287);
										v289 = any(&v288);
										if v289 {
											'b49: {
												v293 = add_r(splat(v164.wrapping_mul(8u32) as u32), v276);
												v295 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v298 = add_r(add_r(splat(v295 as u32), mul_r(splat(128u32 as u32), v293)), splat(8u32 as u32));
												v301 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v288, v298), 1);
												v304 = ceq_r(cne_r(v301, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
												v305 = and_r(v288, v304);
												v306 = bic_r(v288, v305);
												v307 = bic_r(v306, v249);
												v308 = any(&v307);
												if v308 {
													v311 = bsl_r(v307, splat(if true { u32::MAX } else { 0 }), v277);
													v312 = add_r(splat(5u32 as u32), v276);
													v316 = ld_u32((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v307, v312), 4);
													v317 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v307, v85, v316);
													v319 = lda_u32(add64(v317, splat64(328u64 as u64)), v307);
													v321 = ceq_r(v319, splat(810440018u32 as u32));
													v322 = and_r(v307, v321);
													v324 = lda_u32(add64(v317, splat64(332u64 as u64)), v322);
													v326 = bsl_r(v322, add_r(v278, v324), v278);
													(v329, v330) = (v311, v326);
													break 'b49;
												} else {
													(v329, v330) = (v277, v278);
													break 'b49;
												}
											}
											v331 = bic_r(v288, v249);
											v332 = any(&v331);
											if v332 {
												v335 = bsl_r(v331, add_r(v276, splat(1u32 as u32)), v276);
												(v275, v276, v277, v278) = (v331, v335, v329, v330);
												continue 'l32;
											} else {
												(v281, v282) = (v330, v329);
												break 'b40;
											}
										} else {
											(v281, v282) = (v278, v277);
											break 'b40;
										}
									} else {
										(v281, v282) = (v278, v277);
										break 'b40;
									}
								}
								v283 = bic_r(v265, v249);
								v284 = any(&v283);
								if v284 {
									(v340, v341, v342) = (v283, splat(0u32 as u32), v281);
									'l50: loop {
										'b63: {
											v343 = any(&v340);
											if v343 {
												v351 = (((v155.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v353 = clt_r(v341, splat(v351 as u32));
												v354 = and_r(v340, v353);
												v355 = any(&v354);
												if v355 {
													'b80: {
														v358 = mul_r(splat(8u32 as u32), v341);
														v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(4u32 as u32))));
														v364 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v354, v361), 1);
														v365 = cne_r(v364, splat(4294967295u32 as u32));
														v366 = v365;
														v367 = and_r(v354, v366);
														v370 = and_r(v365, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v364.0[r], vdupq_n_s32(-3)))), splat(v164 as u32)));
														v371 = v370;
														v372 = and_r(v354, v371);
														v373 = any(&v372);
														if v373 {
															v377 = (((v155.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v380 = add_r(add_r(splat(v377 as u32), mul_r(splat(128u32 as u32), v364)), splat(8u32 as u32));
															v383 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v372, v380), 1);
															v385 = bsl_r(v372, cne_r(v383, splat(0u32 as u32)), v370);
															v388 = v385;
															break 'b80;
														} else {
															v388 = v370;
															break 'b80;
														}
													}
													'b102: {
														v389 = v388;
														v390 = and_r(v354, v389);
														v391 = any(&v390);
														if v391 {
															v395 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v358, splat(2u32 as u32))));
															v398 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v390, v395), 1);
															v399 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v390, v85, v398);
															v401 = bsl_r(v390, add_r(v342, v399), v342);
															v404 = v401;
															break 'b102;
														} else {
															v404 = v342;
															break 'b102;
														}
													}
													v405 = bic_r(v354, v249);
													v406 = any(&v405);
													if v406 {
														v409 = bsl_r(v405, add_r(v341, splat(1u32 as u32)), v341);
														(v340, v341, v342) = (v405, v409, v404);
														continue 'l50;
													} else {
														v345 = v404;
														break 'b63;
													}
												} else {
													v345 = v342;
													break 'b63;
												}
											} else {
												v345 = v342;
												break 'b63;
											}
										}
										v346 = v282;
										v347 = and_r(v283, v346);
										v348 = any(&v347);
										if v348 {
											(v414, v415) = (v347, splat(16u32 as u32));
											'l81: loop {
												'b105: {
													v416 = any(&v414);
													if v416 {
														v431 = clt_r(v415, mul_r(splat(2u32 as u32), v345));
														v432 = and_r(v414, v431);
														v433 = any(&v432);
														if v433 {
															v437 = bsl_r(v432, mul_r(v415, splat(2u32 as u32)), v415);
															v438 = bic_r(v432, v249);
															(v414, v415) = (v438, v437);
															continue 'l81;
														} else {
															break 'b105;
														}
													} else {
														break 'b105;
													}
												}
												v418 = bic_r(v347, v249);
												v420 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v415));
												v421 = add_r(v420, splat(4u32 as u32));
												v422 = add_r(v421, splat(160u32 as u32));
												v424 = (((base_on(&v418, (v146.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v426 = (((base_on(&v418, (v146.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v427 = v424.wrapping_add(v426);
												(v441, v442, v443, v444) = (v418, splat(0u32 as u32), splat(0u32 as u32), v422);
												'l117: loop {
													'b137: {
														v445 = any(&v441);
														if v445 {
															v452 = clt_r(v442, splat(v427 as u32));
															v453 = and_r(v441, v452);
															v454 = any(&v453);
															if v454 {
																v457 = (words1(v442)[first(&v453)] as u32);
																v458 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v453, v146, v457);
																v460 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v465 = (((v146.wrapping_add(((v460.wrapping_add(4u32.wrapping_mul(v458)) as u64))) as u64)) as *const u32).read_unaligned();
																v469 = (((v146.wrapping_add(((v465.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v472, v473, v474, v475) = (v453, splat(1u32 as u32), v443, v444);
																'l143: loop {
																	'b162: {
																		v476 = any(&v472);
																		if v476 {
																			v484 = clt_r(v473, splat(v469 as u32));
																			v485 = and_r(v472, v484);
																			v486 = any(&v485);
																			if v486 {
																				'b185: {
																					v489 = (words1(v442)[first(&v485)] as u32);
																					v490 = (words1(v473)[first(&v485)] as u32);
																					v491 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490);
																					if ((v491 == 0u32)) {
																						(v501, v502) = (v474, v475);
																						break 'b185;
																					} else {
																						v496 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v146, v155, v164, v489, v490, v491);
																						if ((!v496)) {
																							(v501, v502) = (v474, v475);
																							break 'b185;
																						} else {
																							if v486 {
																								v512 = (((v99.wrapping_add((((5u32.wrapping_add(((v491.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																								v513 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v485, v85, v512);
																								v515 = (((v513.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																								v517 = splat(if ((v515 == 810440018u32)) { u32::MAX } else { 0 });
																								v518 = and_r(v485, v517);
																								v519 = bic_r(v485, v517);
																								v521 = (((base_on(&v518, (v513.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																								v522 = bsl_r(v519, splat(0u32 as u32), splat(v521 as u32));
																								(v525, v526) = (v485, splat(16u32 as u32));
																								'l200: loop {
																									'b213: {
																										v527 = any(&v525);
																										if v527 {
																											v539 = clt_r(v526, mul_r(splat(2u32 as u32), v522));
																											v540 = and_r(v525, v539);
																											v541 = any(&v540);
																											if v541 {
																												v545 = bsl_r(v540, mul_r(v526, splat(2u32 as u32)), v526);
																												v546 = bic_r(v540, v249);
																												(v525, v526) = (v546, v545);
																												continue 'l200;
																											} else {
																												break 'b213;
																											}
																										} else {
																											break 'b213;
																										}
																									}
																									v529 = bic_r(v485, v249);
																									v531 = bsl_r(v529, add_r(v474, splat(1u32 as u32)), v474);
																									v535 = bsl_r(v529, add_r(v475, mul_r(splat(4u32 as u32), add_r(v526, v522))), v475);
																									(v501, v502) = (v531, v535);
																									break 'b185;
																								}
																							} else {
																								(v501, v502) = (v474, v475);
																								break 'b185;
																							}
																						}
																					}
																				}
																				v503 = bic_r(v485, v249);
																				v504 = any(&v503);
																				if v504 {
																					v550 = bsl_r(v503, add_r(v473, splat(1u32 as u32)), v473);
																					(v472, v473, v474, v475) = (v503, v550, v501, v502);
																					continue 'l143;
																				} else {
																					(v478, v479) = (v501, v502);
																					break 'b162;
																				}
																			} else {
																				(v478, v479) = (v474, v475);
																				break 'b162;
																			}
																		} else {
																			(v478, v479) = (v474, v475);
																			break 'b162;
																		}
																	}
																	v480 = bic_r(v453, v249);
																	v481 = any(&v480);
																	if v481 {
																		v554 = bsl_r(v480, add_r(v442, splat(1u32 as u32)), v442);
																		(v441, v442, v443, v444) = (v480, v554, v478, v479);
																		continue 'l117;
																	} else {
																		(v447, v448) = (v478, v479);
																		break 'b137;
																	}
																}
															} else {
																(v447, v448) = (v443, v444);
																break 'b137;
															}
														} else {
															(v447, v448) = (v443, v444);
															break 'b137;
														}
													}
													v449 = any(&v418);
													if v449 {
														'b163: {
															v558 = cgt_r(v447, splat(8u32 as u32));
															v559 = and_r(v418, v558);
															v560 = any(&v559);
															if v560 {
																{ let a = [(v254.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v559); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																v565 = v110.wrapping_add(360u64);
																(((v565 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v568 = orr_r(v249, v559);
																v571 = v568;
																break 'b163;
															} else {
																v571 = v249;
																break 'b163;
															}
														}
														v572 = bic_r(v418, v571);
														v573 = any(&v572);
														if v573 {
															v576 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v572, v110, 15u32, cat_w(v448, R([vdupq_n_u32(0); 1])));
															v578 = ceq_r(v576, R([vdupq_n_u32(0); 1]));
															v579 = and_r(v572, v578);
															v580 = orr_r(v571, v579);
															v581 = bic_r(v572, v580);
															v582 = any(&v581);
															if v582 {
																v585 = (((v171 as u64)) as *const u32).read_unaligned();
																v586 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v581, v85, v585);
																(v589, v590) = (v581, splat(0u32 as u32));
																'l198: loop {
																	'b209: {
																		v591 = any(&v589);
																		if v591 {
																			v600 = clt_r(v590, v415);
																			v601 = and_r(v589, v600);
																			v602 = any(&v601);
																			if v602 {
																				v606 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v590));
																				{ let i = words1(v606); stj_u32(v601, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v610 = bic_r(v601, v580);
																				v611 = any(&v610);
																				if v611 {
																					v615 = bsl_r(v610, add_r(v590, splat(1u32 as u32)), v590);
																					(v589, v590) = (v610, v615);
																					continue 'l198;
																				} else {
																					break 'b209;
																				}
																			} else {
																				break 'b209;
																			}
																		} else {
																			break 'b209;
																		}
																	}
																	(((v586.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v581)] as u32));
																	{ let i = words1(v420); stj_u32(v581, v447, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v618, v619, v620, v621) = (v581, splat(0u32 as u32), splat(0u32 as u32), v422);
																	'l216: loop {
																		'b223: {
																			v622 = any(&v618);
																			if v622 {
																				v626 = clt_r(v619, splat(v427 as u32));
																				v627 = and_r(v618, v626);
																				v628 = any(&v627);
																				if v628 {
																					v631 = (words1(v619)[first(&v627)] as u32);
																					v632 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v627, v146, v631);
																					v634 = (((v146.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																					v639 = (((v146.wrapping_add(((v634.wrapping_add(4u32.wrapping_mul(v632)) as u64))) as u64)) as *const u32).read_unaligned();
																					v643 = (((v146.wrapping_add(((v639.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					(v646, v647, v648, v649) = (v627, splat(1u32 as u32), v620, v621);
																					'l224: loop {
																						'b231: {
																							v650 = any(&v646);
																							if v650 {
																								v658 = clt_r(v647, splat(v643 as u32));
																								v659 = and_r(v646, v658);
																								v660 = any(&v659);
																								if v660 {
																									'b236: {
																										v663 = (words1(v619)[first(&v659)] as u32);
																										v664 = (words1(v647)[first(&v659)] as u32);
																										v665 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664);
																										if ((v665 == 0u32)) {
																											(v675, v676) = (v648, v649);
																											break 'b236;
																										} else {
																											v670 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v146, v155, v164, v663, v664, v665);
																											if ((!v670)) {
																												(v675, v676) = (v648, v649);
																												break 'b236;
																											} else {
																												if v660 {
																													v680 = v665.wrapping_sub(1u32);
																													v681 = (v680 & 255u32);
																													v683 = add_r(v421, mul_r(splat(20u32 as u32), v648));
																													v688 = (((v99.wrapping_add((((5u32.wrapping_add(v681) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																													v689 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v659, v85, v688);
																													v691 = (((v689.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																													v693 = splat(if ((v691 == 810440018u32)) { u32::MAX } else { 0 });
																													v694 = and_r(v659, v693);
																													v695 = bic_r(v659, v693);
																													v697 = (((base_on(&v694, (v689.wrapping_add(332u64) as u64)) as u64)) as *const u32).read_unaligned();
																													v698 = bsl_r(v695, splat(0u32 as u32), splat(v697 as u32));
																													(v701, v702) = (v659, splat(16u32 as u32));
																													'l243: loop {
																														'b248: {
																															v703 = any(&v701);
																															if v703 {
																																v732 = clt_r(v702, mul_r(splat(2u32 as u32), v698));
																																v733 = and_r(v701, v732);
																																v734 = any(&v733);
																																if v734 {
																																	v738 = bsl_r(v733, mul_r(v702, splat(2u32 as u32)), v702);
																																	v739 = bic_r(v733, v580);
																																	(v701, v702) = (v739, v738);
																																	continue 'l243;
																																} else {
																																	break 'b248;
																																}
																															} else {
																																break 'b248;
																															}
																														}
																														v705 = bic_r(v659, v580);
																														v706 = add_r(v683, splat(0u32 as u32));
																														{ let i = words1(v706); stj_u32(v705, splat(v681 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v710 = add_r(v683, splat(4u32 as u32));
																														v712 = add64(splat64(v586 as u64), cat_w(v710, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v710); stj_u32(v705, splat(v680.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v715 = add_r(v683, splat(8u32 as u32));
																														{ let i = words1(v715); stj_u32(v705, v702, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v719 = add_r(v683, splat(12u32 as u32));
																														{ let i = words1(v719); stj_u32(v705, v649, |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														v723 = add_r(v683, splat(16u32 as u32));
																														v725 = add64(splat64(v586 as u64), cat_w(v723, R([vdupq_n_u32(0); 1])));
																														{ let i = words1(v723); stj_u32(v705, add_r(v649, mul_r(splat(4u32 as u32), v702)), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																														(v742, v743) = (v705, splat(0u32 as u32));
																														'l249: loop {
																															'b254: {
																																v744 = any(&v742);
																																if v744 {
																																	v754 = clt_r(v743, v702);
																																	v755 = and_r(v742, v754);
																																	v756 = any(&v755);
																																	if v756 {
																																		v760 = add_r(v649, mul_r(splat(4u32 as u32), v743));
																																		{ let i = words1(v760); stj_u32(v755, splat(0u32 as u32), |j| ((0u64.wrapping_add((v586 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																		v764 = bic_r(v755, v580);
																																		v765 = any(&v764);
																																		if v765 {
																																			v769 = bsl_r(v764, add_r(v743, splat(1u32 as u32)), v743);
																																			(v742, v743) = (v764, v769);
																																			continue 'l249;
																																		} else {
																																			break 'b254;
																																		}
																																	} else {
																																		break 'b254;
																																	}
																																} else {
																																	break 'b254;
																																}
																															}
																															v749 = bsl_r(v705, add_r(v649, mul_r(splat(4u32 as u32), add_r(v702, v698))), v649);
																															v751 = bsl_r(v705, add_r(v648, splat(1u32 as u32)), v648);
																															(v675, v676) = (v751, v749);
																															break 'b236;
																														}
																													}
																												} else {
																													(v675, v676) = (v648, v649);
																													break 'b236;
																												}
																											}
																										}
																									}
																									v677 = bic_r(v659, v580);
																									v678 = any(&v677);
																									if v678 {
																										v773 = bsl_r(v677, add_r(v647, splat(1u32 as u32)), v647);
																										(v646, v647, v648, v649) = (v677, v773, v675, v676);
																										continue 'l224;
																									} else {
																										(v652, v653) = (v675, v676);
																										break 'b231;
																									}
																								} else {
																									(v652, v653) = (v648, v649);
																									break 'b231;
																								}
																							} else {
																								(v652, v653) = (v648, v649);
																								break 'b231;
																							}
																						}
																						v654 = bic_r(v627, v580);
																						v655 = any(&v654);
																						if v655 {
																							v777 = bsl_r(v654, add_r(v619, splat(1u32 as u32)), v619);
																							(v618, v619, v620, v621) = (v654, v777, v652, v653);
																							continue 'l216;
																						} else {
																							break 'b223;
																						}
																					}
																				} else {
																					break 'b223;
																				}
																			} else {
																				break 'b223;
																			}
																		}
																		if v582 {
																			(((v260 as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v581)] as u32));
																			v271 = v580;
																			break 'b33;
																		} else {
																			v271 = v580;
																			break 'b33;
																		}
																	}
																}
															} else {
																v271 = v580;
																break 'b33;
															}
														} else {
															v271 = v571;
															break 'b33;
														}
													} else {
														v271 = v249;
														break 'b33;
													}
												}
											}
										} else {
											v271 = v249;
											break 'b33;
										}
									}
								} else {
									v271 = v249;
									break 'b33;
								}
							}
						} else {
							v271 = v249;
							break 'b33;
						}
					}
					v272 = bic_r(v250, v271);
					v273 = any(&v272);
					if v273 {
						'b48: {
							if v273 {
								(v785, v786) = (0u32, splat64(0u64 as u64));
								'l47: loop {
									(v792, v793, v794) = (v272, splat(0u32 as u32), splat(0u32 as u32));
									'l51: loop {
										'b66: {
											v795 = any(&v792);
											if v795 {
												v806 = clt_r(v793, splat(v166 as u32));
												v807 = and_r(v792, v806);
												v808 = any(&v807);
												if v808 {
													'b82: {
														v811 = i9d8b3b106474cf98(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v807, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v793, v162, v164);
														v812 = cne_r(v811, splat(4294967295u32 as u32));
														v813 = v812;
														v814 = and_r(v807, v813);
														v815 = any(&v814);
														if v815 {
															v818 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v814, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v793, v162);
															v822 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v818), splat(4u32 as u32))));
															v825 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v814, v822), 1);
															v828 = bsl_r(v814, ceq_r(and_r(v825, splat(7)), splat(v785 as u32)), v812);
															v831 = v828;
															break 'b82;
														} else {
															v831 = v812;
															break 'b82;
														}
													}
													'b106: {
														v832 = v831;
														v833 = and_r(v807, v832);
														v834 = any(&v833);
														if v834 {
															v836 = (words1(v811)[first(&v833)] as u32);
															v837 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v833, v161, v836);
															v839 = bsl_r(v833, add_r(v794, splat(v837 as u32)), v794);
															v842 = v839;
															break 'b106;
														} else {
															v842 = v794;
															break 'b106;
														}
													}
													v843 = bic_r(v807, v271);
													v844 = any(&v843);
													if v844 {
														v847 = bsl_r(v843, add_r(v793, splat(1u32 as u32)), v793);
														(v792, v793, v794) = (v843, v847, v842);
														continue 'l51;
													} else {
														v797 = v842;
														break 'b66;
													}
												} else {
													v797 = v794;
													break 'b66;
												}
											} else {
												v797 = v794;
												break 'b66;
											}
										}
										'b84: {
											v799 = ceq_r(v797, splat(0u32 as u32));
											v800 = and_r(v272, v799);
											v801 = bic_r(v272, v800);
											v802 = bic_r(v801, v271);
											v803 = any(&v802);
											if v803 {
												v854 = (((v99.wrapping_add((((5u32.wrapping_add(v785) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v855 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, v85, v854);
												v856 = (words1(v797)[first(&v802)] as u32);
												v857 = ic7b95621d69f7e22(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v802, splat64(v855 as u64), v856);
												v859 = ceq_r(v857, splat(4294967295u32 as u32));
												v860 = bic_r(v802, v859);
												v861 = bsl_r(v860, v857, splat(268435455u32 as u32));
												(v866, v867, v868, v869) = (v802, splat(0u32 as u32), v861, v786);
												'l83: loop {
													v870 = any(&v866);
													if v870 {
														v873 = clt_r(v867, splat(v166 as u32));
														v874 = and_r(v866, v873);
														v875 = any(&v874);
														if v875 {
															'b130: {
																v878 = i9d8b3b106474cf98(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v874, splat64(v85 as u64), splat64(v146 as u64), splat64(v149 as u64), splat64(v152 as u64), splat64(v155 as u64), v167, splat64(v158 as u64), splat64(v161 as u64), v867, v162, v164);
																v879 = ceq_r(v878, splat(4294967295u32 as u32));
																v880 = v879;
																v881 = bic_r(v874, v880);
																v882 = any(&v881);
																if v882 {
																	v885 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v881, splat64(v146 as u64), splat64(v155 as u64), splat64(v158 as u64), v867, v162);
																	v889 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v885), splat(4u32 as u32))));
																	v892 = ld_u32((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v881, v889), 1);
																	v895 = bsl_r(v881, cne_r(and_r(v892, splat(7)), splat(v785 as u32)), v879);
																	v898 = v895;
																	break 'b130;
																} else {
																	v898 = v879;
																	break 'b130;
																}
															}
															'b146: {
																v899 = v898;
																v900 = bic_r(v874, v899);
																v901 = any(&v900);
																if v901 {
																	v903 = (words1(v878)[first(&v900)] as u32);
																	v904 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v900, v161, v903);
																	v906 = bsl_r(v900, splat(if ((v904 == 0u32)) { u32::MAX } else { 0 }), v898);
																	v909 = v906;
																	break 'b146;
																} else {
																	v909 = v898;
																	break 'b146;
																}
															}
															'b166: {
																v910 = v909;
																v911 = and_r(v874, v910);
																v912 = bic_r(v874, v911);
																v913 = bic_r(v912, v271);
																v914 = any(&v913);
																if v914 {
																	v919 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v878), splat(3u32 as u32))));
																	{ let i = words1(v919); stj_u32(v913, v868, |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v924 = cne_r(v868, splat(268435455u32 as u32));
																	v925 = and_r(v913, v924);
																	v926 = any(&v925);
																	if v926 {
																		v934 = (words1(v878)[first(&v925)] as u32);
																		v935 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v937 = bsl_r(v925, add_r(v868, splat(v935 as u32)), v868);
																		v938 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v925, v161, v934);
																		v941 = bsl_w(v925, add64(v869, splat64(((v938 as u64)) as u64)), v869);
																		(v929, v930) = (v937, v941);
																		break 'b166;
																	} else {
																		(v929, v930) = (v868, v869);
																		break 'b166;
																	}
																} else {
																	(v929, v930) = (v868, v869);
																	break 'b166;
																}
															}
															v931 = bic_r(v874, v271);
															v932 = any(&v931);
															if v932 {
																v945 = bsl_r(v931, add_r(v867, splat(1u32 as u32)), v867);
																(v866, v867, v868, v869) = (v931, v945, v929, v930);
																continue 'l83;
															} else {
																v864 = v930;
																break 'b84;
															}
														} else {
															v864 = v869;
															break 'b84;
														}
													} else {
														v864 = v869;
														break 'b84;
													}
												}
											} else {
												v864 = v786;
												break 'b84;
											}
										}
										if v273 {
											v948 = v785.wrapping_add(1u32);
											if v273 {
												if ((v948 < 8u32)) {
													(v785, v786) = (v948, v864);
													continue 'l47;
												} else {
													v788 = v864;
													break 'b48;
												}
											} else {
												v788 = v864;
												break 'b48;
											}
										} else {
											v788 = v864;
											break 'b48;
										}
									}
								}
							} else {
								v788 = splat64(0u64 as u64);
								break 'b48;
							}
						}
						if v273 {
							(v958, v959, v960) = (v272, splat(0u32 as u32), splat(v204 as u32));
							'l60: loop {
								'b79: {
									v961 = any(&v958);
									if v961 {
										v966 = clt_r(v959, splat(v166 as u32));
										v967 = and_r(v958, v966);
										v968 = any(&v967);
										if v968 {
											'b99: {
												v971 = (words1(v959)[first(&v967)] as u32);
												v972 = i9882444bbb1f1584(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162, v164);
												v973 = (v972 == 4294967295u32);
												if v973 {
													v981 = splat(if v973 { u32::MAX } else { 0 });
													break 'b99;
												} else {
													v977 = ia98ea5b08053d12e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v967, v146, v155, v158, v971, v162);
													v979 = bsl_r(v967, ceq_r(v977, R([vdupq_n_u32(0); 1])), splat(if v973 { u32::MAX } else { 0 }));
													v981 = v979;
													break 'b99;
												}
											}
											'b124: {
												v982 = v981;
												v983 = and_r(v967, v982);
												v984 = bic_r(v967, v983);
												v985 = bic_r(v984, v271);
												v986 = any(&v985);
												if v986 {
													v989 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v993 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v989 as u32), v959), splat(3u32 as u32))));
													v995 = add64(splat64(v158 as u64), cat_w(v993, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v993); stj_u32(v985, orr_r(splat(1610612736u32 as u32), v960), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v999 = bsl_r(v985, add_r(v960, splat(1u32 as u32)), v960);
													v1002 = v999;
													break 'b124;
												} else {
													v1002 = v960;
													break 'b124;
												}
											}
											v1003 = bic_r(v967, v271);
											v1004 = any(&v1003);
											if v1004 {
												v1007 = bsl_r(v1003, add_r(v959, splat(1u32 as u32)), v959);
												(v958, v959, v960) = (v1003, v1007, v1002);
												continue 'l60;
											} else {
												v963 = v1002;
												break 'b79;
											}
										} else {
											v963 = v960;
											break 'b79;
										}
									} else {
										v963 = v960;
										break 'b79;
									}
								}
								if v273 {
									'b114: {
										(((v254.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v963)[last(&v272)] as u32));
										if v273 {
											(v1014, v1015) = (0u32, v788);
											'l113: loop {
												(v1021, v1022, v1023) = (v272, splat(0u32 as u32), splat(0u32 as u32));
												'l125: loop {
													'b142: {
														v1024 = any(&v1021);
														if v1024 {
															v1035 = clt_r(v1022, splat(v166 as u32));
															v1036 = and_r(v1021, v1035);
															v1037 = any(&v1036);
															if v1037 {
																'b157: {
																	v1040 = (words1(v1022)[first(&v1036)] as u32);
																	v1041 = i9882444bbb1f1584(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162, v164);
																	v1042 = (v1041 == v1014);
																	if v1042 {
																		v1045 = ia98ea5b08053d12e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1036, v146, v155, v158, v1040, v162);
																		v1047 = bsl_r(v1036, ceq_r(v1045, R([vdupq_n_u32(0); 1])), splat(if v1042 { u32::MAX } else { 0 }));
																		v1050 = v1047;
																		break 'b157;
																	} else {
																		v1050 = splat(if v1042 { u32::MAX } else { 0 });
																		break 'b157;
																	}
																}
																v1051 = v1050;
																v1052 = and_r(v1036, v1051);
																v1054 = bsl_r(v1052, add_r(v1023, splat(1u32 as u32)), v1023);
																v1055 = bic_r(v1036, v271);
																v1056 = any(&v1055);
																if v1056 {
																	v1059 = bsl_r(v1055, add_r(v1022, splat(1u32 as u32)), v1022);
																	(v1021, v1022, v1023) = (v1055, v1059, v1054);
																	continue 'l125;
																} else {
																	v1026 = v1054;
																	break 'b142;
																}
															} else {
																v1026 = v1023;
																break 'b142;
															}
														} else {
															v1026 = v1023;
															break 'b142;
														}
													}
													'b159: {
														v1028 = ceq_r(v1026, splat(0u32 as u32));
														v1029 = and_r(v272, v1028);
														v1030 = bic_r(v272, v1029);
														v1031 = bic_r(v1030, v271);
														v1032 = any(&v1031);
														if v1032 {
															v1066 = (((v99.wrapping_add((((5u32.wrapping_add(v1014) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v1067 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, v85, v1066);
															v1068 = (words1(v1026)[first(&v1031)] as u32);
															v1069 = ic7b95621d69f7e22(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1031, splat64(v1067 as u64), v1068);
															v1071 = ceq_r(v1069, splat(4294967295u32 as u32));
															v1072 = bic_r(v1031, v1071);
															v1073 = bsl_r(v1072, v1069, splat(268435455u32 as u32));
															(v1078, v1079, v1080, v1081) = (v1031, splat(0u32 as u32), v1073, v1015);
															'l158: loop {
																v1082 = any(&v1078);
																if v1082 {
																	v1085 = clt_r(v1079, splat(v166 as u32));
																	v1086 = and_r(v1078, v1085);
																	v1087 = any(&v1086);
																	if v1087 {
																		'b199: {
																			v1090 = (words1(v1079)[first(&v1086)] as u32);
																			v1091 = i9882444bbb1f1584(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162, v164);
																			v1092 = (v1091 != v1014);
																			if v1092 {
																				v1099 = splat(if v1092 { u32::MAX } else { 0 });
																				break 'b199;
																			} else {
																				v1096 = ia98ea5b08053d12e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1086, v146, v155, v158, v1090, v162);
																				v1097 = bsl_r(v1086, v1096, splat(if v1092 { u32::MAX } else { 0 }));
																				v1099 = v1097;
																				break 'b199;
																			}
																		}
																		'b210: {
																			v1100 = v1099;
																			v1101 = and_r(v1086, v1100);
																			v1102 = bic_r(v1086, v1101);
																			v1103 = bic_r(v1102, v271);
																			v1104 = any(&v1103);
																			if v1104 {
																				v1107 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																				v1111 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1107 as u32), v1079), splat(3u32 as u32))));
																				v1113 = add64(splat64(v158 as u64), cat_w(v1111, R([vdupq_n_u32(0); 1])));
																				{ let i = words1(v1111); stj_u32(v1103, orr_r(splat(1610612736u32 as u32), v1080), |j| ((0u64.wrapping_add((v158 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v1117 = cne_r(v1080, splat(268435455u32 as u32));
																				v1118 = and_r(v1103, v1117);
																				v1120 = bsl_r(v1118, add_r(v1080, splat(1u32 as u32)), v1080);
																				v1122 = bsl_w(v1118, add64(v1081, splat64(1u64 as u64)), v1081);
																				(v1125, v1126) = (v1120, v1122);
																				break 'b210;
																			} else {
																				(v1125, v1126) = (v1080, v1081);
																				break 'b210;
																			}
																		}
																		v1127 = bic_r(v1086, v271);
																		v1128 = any(&v1127);
																		if v1128 {
																			v1131 = bsl_r(v1127, add_r(v1079, splat(1u32 as u32)), v1079);
																			(v1078, v1079, v1080, v1081) = (v1127, v1131, v1125, v1126);
																			continue 'l158;
																		} else {
																			v1076 = v1126;
																			break 'b159;
																		}
																	} else {
																		v1076 = v1081;
																		break 'b159;
																	}
																} else {
																	v1076 = v1081;
																	break 'b159;
																}
															}
														} else {
															v1076 = v1015;
															break 'b159;
														}
													}
													if v273 {
														v1134 = v1014.wrapping_add(1u32);
														if v273 {
															if ((v1134 < 8u32)) {
																(v1014, v1015) = (v1134, v1076);
																continue 'l113;
															} else {
																v1017 = v1076;
																break 'b114;
															}
														} else {
															v1017 = v1076;
															break 'b114;
														}
													} else {
														v1017 = v1076;
														break 'b114;
													}
												}
											}
										} else {
											v1017 = v788;
											break 'b114;
										}
									}
									if v273 {
										v1142 = v254.wrapping_add(344u64);
										v1143 = (((v1142 as u64)) as *const u64).read_unaligned();
										(((v1142 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1143 as u64), v1017))[last(&v272)] as u64));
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

/// `po_admitted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d481a5e86aef43e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: i32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: i64;
	let mut v25: i64;
	let mut v26: bool;
	let mut v32: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: i64;
	let mut v43: u32;
	let mut v44: i64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v54: R<1>;
	let mut v60: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v102: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	'b3: {
		v4 = k;
		v18 = 0i32;
		v20 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v26 = (v20 == 4294967295u32);
		if v26 {
			v32 = splat(if v26 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v29 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v4, a0, a1, a2);
			v30 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = v30;
			break 'b3;
		}
	}
	'b7: {
		v33 = v32;
		v34 = and_r(v4, v33);
		v35 = bic_r(v4, v34);
		v36 = any(&v35);
		if v36 {
			v38 = ie38cfe7fd1d35617(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, a1, a2);
			v40 = (((v21.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v41 = (v40 as i64);
			v43 = (((v21.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v44 = (v43 as i64);
			v45 = fla(cx.fp as u64 + 10240, 368);
			v46 = fla(cx.fp as u64 + 22016, 368);
			ib5c2f4212633805f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, a0, v20, 0u32, v23, 1u32, v25);
			v48 = (cx.fp as u64 + 66560);
			cpy(at((cx.fp as u64 + 22016), iota(0), 368), [(v48 as u64); 16], &v35, 368);
			cpy(at((cx.fp as u64 + 10240), iota(0), 368), at((cx.fp as u64 + 22016), iota(0), 368), &v35, 368);
			v51 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v35, v45);
			(v56, v57, v58, v59) = (v35, v51, v34, splat(if true { u32::MAX } else { 0 }));
			'l6: loop {
				'b12: {
					v60 = any(&v56);
					if v60 {
						v68 = cne_r(v57, splat(4294967295u32 as u32));
						v69 = and_r(v56, v68);
						v70 = any(&v69);
						if v70 {
							'b17: {
								v73 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v69, a0, v20, v57, 2u32);
								v75 = ne64(v73, v38);
								v76 = and_r(v69, v75);
								v77 = bic_r(v69, v76);
								v78 = bic_r(v77, v58);
								v79 = any(&v78);
								if v79 {
									'b18: {
										v82 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, v20, v57, 3u32);
										v83 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, v20, v57, 4u32);
										v84 = eq64(v82, splat64(v41 as u64));
										v85 = eq64(v82, splat64(v44 as u64));
										v86 = v85;
										v87 = and_r(v78, v86);
										v88 = bic_r(v78, v86);
										v89 = any(&v87);
										if v89 {
											v97 = i61bfca35e7a717c0(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v87, a0, a1, v83, a3);
											v98 = and_r(v97, splat(1));
											v101 = v98;
											break 'b18;
										} else {
											v101 = splat(v18 as u32);
											break 'b18;
										}
									}
									'b23: {
										v102 = any(&v88);
										if v102 {
											v104 = i07ec1f1bf6023793(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v88, a0, a1, a2, a3, true, v84, v83);
											v106 = bsl_r(v88, and_r(v104, splat(1)), v101);
											v109 = v106;
											break 'b23;
										} else {
											v109 = v101;
											break 'b23;
										}
									}
									v110 = cne_r(v109, R([vdupq_n_u32(0); 1]));
									v111 = i07ec1f1bf6023793(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v78, a0, a1, a2, a3, false, v84, v83);
									v113 = orr_r(v111, and_r(v85, v110));
									v116 = and_r(ceq_r(v110, R([vdupq_n_u32(0); 1])), v113);
									v117 = and_r(v78, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v59);
									v119 = orr_r(v58, v117);
									(v92, v93) = (v119, v118);
									break 'b17;
								} else {
									(v92, v93) = (v58, v59);
									break 'b17;
								}
							}
							v94 = bic_r(v69, v92);
							v95 = any(&v94);
							if v95 {
								v121 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v94, v45);
								v122 = bsl_r(v94, v121, v57);
								(v56, v57, v58, v59) = (v94, v122, v92, v93);
								continue 'l6;
							} else {
								(v62, v63) = (v92, v93);
								break 'b12;
							}
						} else {
							(v62, v63) = (v58, v59);
							break 'b12;
						}
					} else {
						(v62, v63) = (v58, v59);
						break 'b12;
					}
				}
				v64 = bic_r(v35, v62);
				v65 = bsl_r(v64, splat(if true { u32::MAX } else { 0 }), v63);
				v54 = v65;
				break 'b7;
			}
		} else {
			v54 = splat(if true { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v54;
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e3499f4c765bed3(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	iee3ee369b2ca109e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e45d9e1fabf1809(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e90eb5dff0652de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = icba66fbf821e1573(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i91ace4f1fca261a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ea6769526b9b609(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v118: R<2>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v134: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v163: R<1>;
	let mut v148: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v206: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	'b3: {
		v4 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v24 = (((a2 & 63u32)) as u64);
		v26 = add64(shr64(v22, (v24 as u32) % 64), splat64(1u64 as u64));
		v27 = { let w0 = l64(v26); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v29 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v27)));
		v35 = sub64(v22, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v29, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v24 as u32) % 64));
		v36 = add_r(splat(a2 as u32), v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = add_r(v36, splat(v37 as u32));
		v39 = and_r(v38, splat(63u32 as u32));
		v42 = lo::<1, 2>(shrv64(v35, and_r(lo::<1, 2>(cat_w(v39, R([vdupq_n_u32(0); 1]))), splat(63))));
		v44 = add_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v42);
		v46 = clt_r(v39, splat(32u32 as u32));
		v47 = bic_r(v4, v46);
		v50 = bsl_r(v47, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v38, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v52 = add_r(v50, splat(((18446744073709551615u64 as u32)) as u32));
		v54 = and_r((lo::<1, 2>(v35)), v52);
		v57 = add_r(add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v44.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v60 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v57), 1);
		v65 = cne_r(and_r(ne64(and_r(v60, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v66 = and_r(v4, v65);
		v67 = bic_r(v4, v65);
		v68 = any(&v66);
		if v68 {
			v73 = i95da26c7f24e3291(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v66, a0, add_r(splat(a1 as u32), and_r((lo::<1, 2>(v60)), splat(v37 as u32))), v54);
			v74 = bsl_w(v66, v73, splat64(0u64 as u64));
			v77 = v74;
			break 'b3;
		} else {
			v77 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v78 = any(&v67);
		if v78 {
			'b11: {
				v82 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v83 = i1338c6a7d2fa28b1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, a1, a2, a3);
				v84 = bsl_r(v67, v83, splat(0u32 as u32));
				if ((((((v82 == 4u32)) as i32)) != (0i64 as i32))) {
					'b14: {
						v94 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
						v95 = bsl_r(v67, v94, splat(0u32 as u32));
						v97 = bsl_w(v67, cat_w(v95, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v101 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v67, splat(v101 as u32), splat(0u32 as u32));
						v106 = cne_r(and_r(ceq_r(v102, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v107 = and_r(v67, v106);
						v108 = bic_r(v67, v106);
						v109 = bsl_w(v107, v97, splat64(0u64 as u64));
						v110 = any(&v108);
						if v110 {
							'b17: {
								v124 = cne_r(and_r(ceq_r(v102, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v125 = and_r(v108, v124);
								v126 = bic_r(v108, v124);
								v129 = bsl_w(v125, sx64(v95), splat64(0u64 as u64));
								v130 = any(&v126);
								if v130 {
									'b19: {
										v140 = bsl_r(v126, add_r(splat(a1 as u32), R(core::array::from_fn(|r| vshlq_u32(v102.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v143 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v140), 1);
										v144 = bsl_r(v126, v143, splat(0u32 as u32));
										if v130 {
											(v150, v151, v152, v153, v154) = (v126, splat(0u32 as u32), v144, splat(0u32 as u32), v12);
											'l18: loop {
												'b24: {
													v158 = cne_r(and_r(clt_r(v151, v152), splat(1)), splat((0i64 as i32) as u32));
													v159 = and_r(v150, v158);
													v160 = bic_r(v150, v158);
													v161 = any(&v159);
													if v161 {
														v169 = add_r(v151, R(core::array::from_fn(|r| vshlq_u32(sub_r(v152, v151).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v172 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
														v175 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v159, v172), 1);
														v177 = and_r(cle_r(v175, a3), splat(1));
														v178 = add_r(v169, splat(1u32 as u32));
														v180 = cne_r(v177, splat((0i64 as i32) as u32));
														v181 = bic_r(v159, v180);
														v182 = bsl_r(v181, v151, v178);
														v183 = bsl_r(v181, v169, v152);
														v184 = bsl_r(v159, v182, v151);
														v185 = bsl_r(v159, v183, v152);
														(v188, v189) = (v184, v185);
														break 'b24;
													} else {
														(v188, v189) = (v151, v152);
														break 'b24;
													}
												}
												v190 = bsl_r(v160, v188, v153);
												v191 = orr_r(v154, v160);
												v192 = bic_r(v150, v191);
												v193 = any(&v192);
												if v193 {
													(v150, v151, v152, v153, v154) = (v192, v188, v189, v190, v191);
													continue 'l18;
												} else {
													v163 = v190;
													break 'b19;
												}
											}
										} else {
											v163 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v130 {
										v199 = add_r(add_r(v140, R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v202 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v126, v199), 1);
										v206 = bsl_w(v126, orr_r(shl64(cat_w(v202, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v97), v129);
										v147 = v206;
										break 'b17;
									} else {
										v147 = v129;
										break 'b17;
									}
								} else {
									v147 = v129;
									break 'b17;
								}
							}
							v148 = bsl_w(v108, v147, v109);
							v133 = v148;
							break 'b14;
						} else {
							v133 = v109;
							break 'b14;
						}
					}
					v134 = bsl_w(v67, v133, splat64(0u64 as u64));
					v117 = v134;
					break 'b11;
				} else {
					v114 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v84), 1);
					v115 = bsl_w(v67, v114, splat64(0u64 as u64));
					v117 = v115;
					break 'b11;
				}
			}
			v118 = bsl_w(v67, v117, v77);
			v90 = v118;
			break 'b8;
		} else {
			v90 = v77;
			break 'b8;
		}
	}
	return v90;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eafa61c48e5982a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<1> {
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
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = fla(cx.fp as u64 + 19968, 368);
			i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 63488, 368);
			cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v0, 368);
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v0, 368);
			v28 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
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
								v49 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, splat64(((a5 as i64)) as u64)), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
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

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eb79d60e06e8905(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `state_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eef027a63cfe519(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v83: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v10 = (l64(a0)[first(&v1)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v1, v12);
	v14 = (l64(a3)[first(&v1)] as u64);
	v16 = eq64(a3, splat64(v14 as u64));
	v17 = bic_r(v1, v16);
	v18 = orr_r(v13, v17);
	v19 = any(&v18);
	if v19 {
		sta_u64(a3, v1, splat64(0u64 as u64));
		v22 = add64(a3, splat64(8u64 as u64));
		sta_u64(v22, v1, splat64(0u64 as u64));
		v24 = add64(a3, splat64(16u64 as u64));
		sta_u64(v24, v1, splat64(0u64 as u64));
		(v29, v30, v31) = (v1, a1, v6);
		'l3: loop {
			v32 = any(&v29);
			if v32 {
				v35 = cne_r(v30, splat(4294967295u32 as u32));
				v36 = and_r(v29, v35);
				v37 = any(&v36);
				if v37 {
					'b10: {
						v40 = fla(cx.fp as u64 + 6656, 80);
						v41 = fla(cx.fp as u64 + 9216, 80);
						v42 = (l64(a0)[first(&v36)] as u64);
						v44 = eq64(a0, splat64(v42 as u64));
						v45 = bic_r(v36, v44);
						v46 = any(&v45);
						if v46 {
							id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, a0, v30);
							v50 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
							break 'b10;
						} else {
							ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v36, v42, v30);
							v54 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v36, 80);
							break 'b10;
						}
					}
					'b15: {
						cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v36, 80);
						v58 = fla(cx.fp as u64 + 6720, 80);
						v59 = cne_r(ld_u8(((cx.fp as u64 + 6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v61 = ceq_r(v59, R([vdupq_n_u32(0); 1]));
						v62 = and_r(v36, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v65 = i5dd149cc535bdd11(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v62, v40, a2, a3);
								v67 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
								v68 = and_r(v62, v67);
								v69 = any(&v68);
								if v69 {
									sta_u64(a3, v68, splat64(0u64 as u64));
									sta_u64(v22, v68, splat64(0u64 as u64));
									sta_u64(v24, v68, splat64(0u64 as u64));
									break 'b16;
								} else {
									break 'b16;
								}
							}
							v83 = orr_r(v31, v62);
							v72 = v83;
							break 'b15;
						} else {
							v72 = v31;
							break 'b15;
						}
					}
					v73 = bic_r(v36, v72);
					v74 = fla(cx.fp as u64 + 6708, 80);
					v75 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
					v76 = bsl_r(v73, v75, v30);
					(v29, v30, v31) = (v73, v76, v72);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		ic73e7231f9ccefe6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, v14);
		return ;
	}
}

