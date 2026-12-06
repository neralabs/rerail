//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `runs_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1bb49b315a390193(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: i32) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v182: u64;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v212: u32;
	let mut v295: u64;
	let mut v297: R<2>;
	let mut v164: u32;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: u8;
	let mut v220: bool;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v301: R<4>;
	let mut v302: u64;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<2>;
	let mut v231: R<2>;
	let mut v237: R<2>;
	let mut v235: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v254: R<2>;
	let mut v257: u64;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v264: R<2>;
	let mut v267: u64;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v287: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = ie686aec4a9b3280d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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
				v84 = i8d0f699e16608356(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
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
				v104 = cat_w(v103, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v137 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words2(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										v213 = i641b7f3de9ab6951(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), a1, splat(v212 as u32));
										v214 = v213;
										v218 = (((a0.wrapping_add(((376u32.wrapping_add(v212) as u64))) as u64)) as *const u8).read_unaligned();
										v220 = (((v218 as u32)) == 1u32);
										v221 = v214;
										v223 = eor_r(v221, splat64(9223372036854775808u64 as u64));
										if v220 {
											v231 = lo::<2, 4>(v223);
											v237 = v231;
											break 'b44;
										} else {
											v235 = eor_r(((lo::<2, 4>(v221))), splat(2147483648u32 as u32));
											v237 = v235;
											break 'b44;
										}
									}
									'b47: {
										if v220 {
											v240 = lo::<2, 4>(shr64(v223, (32u64 as u32) % 64));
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
										v248 = { let a = [(v247 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v250 = clt_r(v237, v248);
										v251 = and_r(v18, v250);
										v252 = any(&v251);
										if v252 {
											{ let b = bits(&v251); let xs = words2(v237); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v257 = v247.wrapping_add(4u64);
										v258 = { let a = [(v257 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v260 = cgt_r(v237, v258);
										v261 = and_r(v18, v260);
										v262 = any(&v261);
										if v262 {
											{ let b = bits(&v261); let xs = words2(v237); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v257 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v267 = v247.wrapping_add(8u64);
										v268 = { let a = [(v267 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v270 = clt_r(v243, v268);
										v271 = and_r(v18, v270);
										v272 = any(&v271);
										if v272 {
											{ let b = bits(&v271); let xs = words2(v243); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v267 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v277 = v247.wrapping_add(12u64);
										v278 = { let a = [(v277 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = cgt_r(v243, v278);
										v281 = and_r(v18, v280);
										v282 = any(&v281);
										if v282 {
											{ let b = bits(&v281); let xs = words2(v243); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v277 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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
					v185 = add64(splat64(v182 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v187 = { let a = at(0u64.wrapping_add((v182 as u64)), v96, 4); let xs = words2(splat(((a2 as u32)) as u32)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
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
						{ let a = [(v295 as u64); 8]; let xs = words2(v206); let ys = [0; 8]; let b = bits(&v209); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v301 = mul64(v38, splat64(((a2 as u64)) as u64));
				v302 = a0.wrapping_add(636u64);
				v303 = lo::<2, 4>(v301);
				v304 = { let a = [(v302 as u64); 8]; let xs = words2(v303); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v307 = clt_r(add_r(v304, v303), v304);
				v308 = bic_r(v18, v307);
				v309 = bsl_r(v308, splat(0u32 as u32), splat(1u32 as u32));
				v310 = a0.wrapping_add(640u64);
				{ let a = [(v310 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v301, (32u64 as u32) % 64))), v309)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1be260ae0070e85a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v227: R<2>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v34 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v35 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v49 = ibe995f18db9826a5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v50 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v51 = i2f3a3e4fdb9a140b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v50);
		v52 = v27.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v54), 1);
		v58 = ceq_r(v57, v51);
		v59 = v27.wrapping_add(936u32);
		v61 = add_r(splat(v59 as u32), mul_r(splat(8u32 as u32), a2));
		v64 = ld_u64((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v61), 1);
		v65 = if7be9b5c826cd0b3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = iecfa41c9cfa7bf29(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v68, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
			v72 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, a0, v30, v71);
			v73 = fla((cx.fp as u64).wrapping_add(32000), 80);
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, a0, v72);
			v75 = fla((cx.fp as u64).wrapping_add(44032), 80);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v68, 80);
			v77 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, v73, v71, splat(4u32 as u32));
			v78 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v68, v28, v77);
			v79 = bsl_r(v68, v78, v66);
			v82 = v79;
			break 'b3;
		} else {
			v82 = v66;
			break 'b3;
		}
	}
	'b6: {
		v83 = v82;
		v84 = and_r(v2, v83);
		v85 = any(&v84);
		if v85 {
			{ let i = words2(iota(0)); stj_u32(v84, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v88 = v58;
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v88);
			v92 = lt64(v64, splat64(65536u64 as u64));
			v93 = bic_r(v89, v92);
			{ let i = words2(iota(0)); stj_u64(v84, bsl_w(v90, splat64(65536u64 as u64), bsl_w(v93, splat64(65536u64 as u64), v64)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v84, orr_r(bsl_r(v90, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v100 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v84, v100, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v102 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v84, 48);
			v106 = v84;
			break 'b6;
		} else {
			v106 = v14;
			break 'b6;
		}
	}
	v107 = bic_r(v2, v106);
	v108 = any(&v107);
	if v108 {
		'b11: {
			v110 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v111 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v112 = iccd293caceb2e865(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, splat64(a0 as u64), splat64(a1 as u64), a2, v110, v111);
			v113 = ceq_r(v112, splat(4294967295u32 as u32));
			v114 = v113;
			v115 = and_r(v107, v114);
			v116 = any(&v115);
			if v116 {
				v119 = iecfa41c9cfa7bf29(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v115, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
				v120 = i9f22fbacdc1c413e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, a0, v30, v119);
				v121 = fla((cx.fp as u64).wrapping_add(32000), 80);
				i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, a0, v120);
				v123 = fla((cx.fp as u64).wrapping_add(44032), 80);
				cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v115, 80);
				v125 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, v121, v119, splat(5u32 as u32));
				v126 = ibe995f18db9826a5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v115, a0, a1, a2);
				v127 = i5e4e180ccef886ff(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v115, v28, v125, v126);
				v129 = bsl_r(v115, cne_r(v127, splat(4294967295u32 as u32)), v113);
				v132 = v129;
				break 'b11;
			} else {
				v132 = v113;
				break 'b11;
			}
		}
		v133 = v132;
		v134 = and_r(v107, v133);
		v135 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v134, 48);
		v137 = orr_r(v106, v134);
		v138 = bic_r(v107, v137);
		v139 = any(&v138);
		if v139 {
			'b18: {
				v141 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v143 = cne_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v138, v143);
				v145 = bic_r(v138, v143);
				v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v147 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v148 = bsl_r(v145, v147, v146);
				v149 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v150 = i46c35b77b41b059a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, v49, v51, v149);
				{ let i = words2(iota(0)); stj_u32(v138, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v152 = i55e162fce25f5b23(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, a0, v148, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v138, v152, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v156 = i96e8ece5f9396a3b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, splat64(a0 as u64), v148, v150, v154, add64(v35, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v138, v156, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v158 = if7be9b5c826cd0b3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, a0, a1, a2);
				v160 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
				v161 = and_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v161, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v161, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v167 = v58;
						v168 = and_r(v161, v167);
						v169 = any(&v168);
						if v169 {
							v177 = lt64(v64, splat64(65536u64 as u64));
							v178 = bic_r(v168, v177);
							{ let i = words2(iota(0)); stj_u64(v168, bsl_w(v178, splat64(65536u64 as u64), v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v168, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v184 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v161, orr_r(v184, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v187 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v161, v187, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v161, 48);
					v190 = orr_r(v137, v161);
					v172 = v190;
					break 'b18;
				} else {
					v172 = v137;
					break 'b18;
				}
			}
			v173 = bic_r(v138, v172);
			v174 = any(&v173);
			if v174 {
				'b26: {
					v192 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v193 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v194 = ib2ea959fba05b058(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v173, splat64(a0 as u64), splat64(a1 as u64), a2, v148, v51, v192, v193);
					v195 = v58;
					v196 = bic_r(v173, v195);
					{ let i = words2(iota(0)); stj_u64(v173, bsl_w(v196, v194, v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v173, bsl_r(v196, v199, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v202 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = and_r(v173, v204);
					v206 = any(&v205);
					if v206 {
						'b27: {
							v209 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v211 = lt64(splat64(65536u64 as u64), v209);
							v212 = and_r(v205, v211);
							v213 = any(&v212);
							if v213 {
								{ let i = words2(iota(0)); stj_u64(v212, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v227 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v205, orr_r(v227, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v216 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v173, v216, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v218 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v220 = cne_r(v218, splat(0u32 as u32));
					v221 = bic_r(v173, v220);
					v222 = any(&v221);
					if v222 {
						v231 = ib6c3e4561d63967d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v221, a0, a1, a2, a3, v194);
						v232 = bsl_w(v221, v231, splat64(18446744073709551615u64 as u64));
						v235 = v232;
						break 'b30;
					} else {
						v235 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v237 = ne64(v235, splat64(18446744073709551615u64 as u64));
					v238 = and_r(v173, v237);
					v239 = any(&v238);
					if v239 {
						{ let i = words2(iota(0)); stj_u64(v238, v235, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v173, 48);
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
}

/// `wave_retract_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1c29a6328723a8e9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `src_rank`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1c61eadc7c7a83e9(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	v1 = k;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19) = (v1, v10, v10);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = clt_r(v18, v15);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v30 = cne_r(v18, a2);
						v31 = v30;
						v32 = and_r(v26, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i7954cfc980257b9e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v32, a0, v18, a2);
							v37 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v38 = ceq_r(v36, splat((0i64 as i32) as u32));
							v42 = bsl_r(v32, orr_r(v37, and_r(v38, clt_r(v18, a2))), v30);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v30;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = bic_r(v26, v46);
					v50 = bsl_r(v26, add_r(v19, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32))), v19);
					if v27 {
						v52 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19) = (v26, v52, v50);
						continue 'l1;
					} else {
						v22 = v50;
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

/// `rr_child`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ca574e276fbd028(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v14 = a0.wrapping_add(8u64);
	v15 = (((v14 as u64)) as *const u64).read_unaligned();
	v16 = a0.wrapping_add(40u64);
	v17 = (((v14 as u64)) as *const u64).read_unaligned();
	v18 = i925e182526251616(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					v39 = (((v14 as u64)) as *const u64).read_unaligned();
					v40 = (((v14 as u64)) as *const u64).read_unaligned();
					v41 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v43 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41));
					v46 = ld_u32((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v33, v43), 1);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = (((v14 as u64)) as *const u64).read_unaligned();
						v60 = (((v14 as u64)) as *const u64).read_unaligned();
						v61 = i2771c92429ec0ecb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = (((v14 as u64)) as *const u64).read_unaligned();
						v63 = (((v14 as u64)) as *const u64).read_unaligned();
						v64 = i3df3335a28dd8138(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

/// `enc_resid`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ce5e38078a5733d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v80: R<4>;
	let mut v82: R<4>;
	v1 = k;
	v10 = a1;
	v11 = sar64(a1, ((63i64 as i64) as u32) % 64);
	v12 = fla((cx.fp as u64).wrapping_add(6144), 16);
	v13 = add64(v12, splat64(0u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v10, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v15 = add64(v12, splat64(8u64 as u64));
	{ let i = words2(iota(0)); stj_u64(v1, v11, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v20 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v22 = ld_u64(((cx.fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v23 = fla((cx.fp as u64).wrapping_add(2560), 16);
	i331a960b87c04f2f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a2, a3);
	v25 = fla((cx.fp as u64).wrapping_add(6656), 16);
	cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v28 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(0u64)) as *const u8, iota(0), 16);
	v30 = ld_u64(((cx.fp as u64).wrapping_add(2560).wrapping_add(8u64)) as *const u8, iota(0), 16);
	v31 = fla((cx.fp as u64).wrapping_add(3072), 16);
	v32 = add64(v20, v28);
	{ let i = words2(iota(0)); stj_u64(v1, v32, |j| (((cx.fp as u64).wrapping_add(3072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(3080), 16);
	v35 = v22;
	v37 = add64(v35, v30);
	v39 = lt64(v32, v20);
	v40 = bic_r(v1, v39);
	{ let i = words2(iota(0)); stj_u64(v1, add64(v37, cat_w(bsl_r(v40, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]))), |j| (((cx.fp as u64).wrapping_add(3080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v46 = a0;
	v47 = sar64(a0, ((63i64 as i64) as u32) % 64);
	{ let i = words2(iota(0)); stj_u64(v1, v46, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, v47, |j| (((cx.fp as u64).wrapping_add(6144).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(4096), 16);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(6144), &v1, 16);
	v52 = fla((cx.fp as u64).wrapping_add(5120), 16);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v1, 16);
	v54 = fla((cx.fp as u64).wrapping_add(5632), 16);
	cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(3072), &v1, 16);
	v56 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v57 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	v58 = sub64(v56, v57);
	v59 = fla((cx.fp as u64).wrapping_add(5128), 16);
	v60 = ld_u64(((cx.fp as u64).wrapping_add(5128)) as *const u8, iota(0), 16);
	v61 = v60;
	v62 = fla((cx.fp as u64).wrapping_add(5640), 16);
	v63 = ld_u64(((cx.fp as u64).wrapping_add(5640)) as *const u8, iota(0), 16);
	v65 = sub64(v61, v63);
	v66 = ld_u64(((cx.fp as u64).wrapping_add(5120)) as *const u8, iota(0), 16);
	v67 = ld_u64(((cx.fp as u64).wrapping_add(5632)) as *const u8, iota(0), 16);
	v69 = lt64(v66, v67);
	v70 = bic_r(v1, v69);
	v74 = sub64(v65, cat_w(bsl_r(v70, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])));
	v75 = fla((cx.fp as u64).wrapping_add(6656), 16);
	{ let i = words2(iota(0)); stj_u64(v1, v58, |j| (((cx.fp as u64).wrapping_add(6656).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u64(v1, v74, |j| (((cx.fp as u64).wrapping_add(6656).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v80 = fla((cx.fp as u64).wrapping_add(3584), 16);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(6656), &v1, 16);
	v82 = fla((cx.fp as u64).wrapping_add(4608), 16);
	cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(3584), &v1, 16);
	return ;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d0f9c3dd05f238c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v166: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v188: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v194: u32;
	let mut v198: u32;
	let mut v180: u32;
	let mut v206: u32;
	let mut v201: u32;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v219: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u64;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v233: u32;
	let mut v259: u32;
	let mut v254: u32;
	let mut v261: u32;
	let mut v262: u64;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v272: u32;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u64;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v357: u32;
	let mut v339: u32;
	let mut v365: u32;
	let mut v360: u32;
	let mut v367: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v378: u32;
	let mut v381: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v453: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u32;
	let mut v459: u32;
	let mut v463: u32;
	let mut v445: u32;
	let mut v471: u32;
	let mut v466: u32;
	let mut v473: u32;
	let mut v474: u64;
	let mut v475: u32;
	let mut v478: u64;
	let mut v479: u32;
	let mut v480: u64;
	let mut v484: u32;
	let mut v487: u64;
	let mut v488: u32;
	let mut v489: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v493: u64;
	let mut v506: u64;
	let mut v507: u32;
	let mut v508: u64;
	let mut v510: u32;
	let mut v512: u32;
	let mut v516: u32;
	let mut v498: u32;
	let mut v519: u32;
	let mut v521: u32;
	let mut v522: u64;
	let mut v523: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v528: u64;
	let mut v532: u32;
	let mut v535: u64;
	let mut v536: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v541: u64;
	let mut v546: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = (((v68.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v75 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v79 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v65) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v97 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v102 = (((v93.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v97, splat(v102 as u32));
			v104 = v103;
			v105 = bic_r(v13, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v109 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v110 = (v109 != 0u32);
					if v110 {
						v125 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v123 = bsl_r(v105, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
						v125 = v123;
						break 'b8;
					}
				}
				v126 = bsl_r(v105, v125, v103);
				v113 = v126;
				break 'b7;
			} else {
				v113 = v103;
				break 'b7;
			}
		}
		v114 = v113;
		v115 = and_r(v13, v114);
		v116 = bic_r(v13, v115);
		v117 = any(&v116);
		if v117 {
			'b15: {
				v128 = v86.wrapping_add(16u64);
				v129 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v129.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v135 = v83.wrapping_add(52u64);
						v136 = (((v135 as u64)) as *const u32).read_unaligned();
						v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v136);
						v139 = (((v137.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v141 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v145 = v139.wrapping_add(128u32.wrapping_mul(v141.wrapping_mul(8u32).wrapping_add(0u32)));
						if v117 {
							v153 = 0u32;
							'l16: loop {
								v155 = (((v83.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v156 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v155);
								v157 = 4u32.wrapping_mul(v153);
								v160 = v156.wrapping_add(((344u32.wrapping_add(v157) as u64)));
								v161 = (((v135 as u64)) as *const u32).read_unaligned();
								v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v161);
								v166 = (((v162.wrapping_add(((v145.wrapping_add(v157) as u64))) as u64)) as *const u32).read_unaligned();
								(((v160 as u64)) as *mut u32).write_unaligned(v166);
								if v117 {
									v180 = v153.wrapping_add(1u32);
									if v117 {
										if ((v180 < 32u32)) {
											v153 = v180;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v169 = v83.wrapping_add(20u64);
					v170 = (((v169 as u64)) as *const u32).read_unaligned();
					v171 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v170);
					v172 = (((v169 as u64)) as *const u32).read_unaligned();
					v173 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v172);
					v175 = (((v173.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v171, v175);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v148 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v148.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v188 = v83.wrapping_add(52u64);
						v189 = (((v188 as u64)) as *const u32).read_unaligned();
						v190 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v189);
						v192 = (((v190.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v194 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v198 = v192.wrapping_add(128u32.wrapping_mul(v194.wrapping_mul(8u32).wrapping_add(1u32)));
						if v117 {
							v206 = 0u32;
							'l27: loop {
								v208 = (((v83.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v209 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v208);
								v210 = 4u32.wrapping_mul(v206);
								v213 = v209.wrapping_add(((344u32.wrapping_add(v210) as u64)));
								v214 = (((v188 as u64)) as *const u32).read_unaligned();
								v215 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v214);
								v219 = (((v215.wrapping_add(((v198.wrapping_add(v210) as u64))) as u64)) as *const u32).read_unaligned();
								(((v213 as u64)) as *mut u32).write_unaligned(v219);
								if v117 {
									v233 = v206.wrapping_add(1u32);
									if v117 {
										if ((v233 < 32u32)) {
											v206 = v233;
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
					v222 = v83.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v225);
					v228 = (((v226.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v224, v228);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v201 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v201.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v241 = v83.wrapping_add(52u64);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v242);
						v245 = (((v243.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v247 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v251 = v245.wrapping_add(128u32.wrapping_mul(v247.wrapping_mul(8u32).wrapping_add(2u32)));
						if v117 {
							v259 = 0u32;
							'l40: loop {
								v261 = (((v83.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v262 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v261);
								v263 = 4u32.wrapping_mul(v259);
								v266 = v262.wrapping_add(((344u32.wrapping_add(v263) as u64)));
								v267 = (((v241 as u64)) as *const u32).read_unaligned();
								v268 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v267);
								v272 = (((v268.wrapping_add(((v251.wrapping_add(v263) as u64))) as u64)) as *const u32).read_unaligned();
								(((v266 as u64)) as *mut u32).write_unaligned(v272);
								if v117 {
									v286 = v259.wrapping_add(1u32);
									if v117 {
										if ((v286 < 32u32)) {
											v259 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v275 = v83.wrapping_add(28u64);
					v276 = (((v275 as u64)) as *const u32).read_unaligned();
					v277 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v276);
					v278 = (((v275 as u64)) as *const u32).read_unaligned();
					v279 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v277, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v254 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v254.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v83.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v117 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v83.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v117 {
									v339 = v312.wrapping_add(1u32);
									if v117 {
										if ((v339 < 32u32)) {
											v312 = v339;
											continue 'l53;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
						} else {
							break 'b54;
						}
					}
					v328 = v83.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v329);
					v331 = (((v328 as u64)) as *const u32).read_unaligned();
					v332 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v331);
					v334 = (((v332.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v330, v334);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v347 = v83.wrapping_add(52u64);
						v348 = (((v347 as u64)) as *const u32).read_unaligned();
						v349 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v348);
						v351 = (((v349.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v353 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v357 = v351.wrapping_add(128u32.wrapping_mul(v353.wrapping_mul(8u32).wrapping_add(4u32)));
						if v117 {
							v365 = 0u32;
							'l66: loop {
								v367 = (((v83.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v368 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v367);
								v369 = 4u32.wrapping_mul(v365);
								v372 = v368.wrapping_add(((344u32.wrapping_add(v369) as u64)));
								v373 = (((v347 as u64)) as *const u32).read_unaligned();
								v374 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v373);
								v378 = (((v374.wrapping_add(((v357.wrapping_add(v369) as u64))) as u64)) as *const u32).read_unaligned();
								(((v372 as u64)) as *mut u32).write_unaligned(v378);
								if v117 {
									v392 = v365.wrapping_add(1u32);
									if v117 {
										if ((v392 < 32u32)) {
											v365 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v381 = v83.wrapping_add(36u64);
					v382 = (((v381 as u64)) as *const u32).read_unaligned();
					v383 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v382);
					v384 = (((v381 as u64)) as *const u32).read_unaligned();
					v385 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v383, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v360 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v360.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v83.wrapping_add(52u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v117 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v83.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v421 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v117 {
									v445 = v418.wrapping_add(1u32);
									if v117 {
										if ((v445 < 32u32)) {
											v418 = v445;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v83.wrapping_add(40u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v435);
					v437 = (((v434 as u64)) as *const u32).read_unaligned();
					v438 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v436, v440);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v128 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v453 = v83.wrapping_add(52u64);
						v454 = (((v453 as u64)) as *const u32).read_unaligned();
						v455 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v454);
						v457 = (((v455.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v459 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v463 = v457.wrapping_add(128u32.wrapping_mul(v459.wrapping_mul(8u32).wrapping_add(6u32)));
						if v117 {
							v471 = 0u32;
							'l92: loop {
								v473 = (((v83.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v474 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v473);
								v475 = 4u32.wrapping_mul(v471);
								v478 = v474.wrapping_add(((344u32.wrapping_add(v475) as u64)));
								v479 = (((v453 as u64)) as *const u32).read_unaligned();
								v480 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v479);
								v484 = (((v480.wrapping_add(((v463.wrapping_add(v475) as u64))) as u64)) as *const u32).read_unaligned();
								(((v478 as u64)) as *mut u32).write_unaligned(v484);
								if v117 {
									v498 = v471.wrapping_add(1u32);
									if v117 {
										if ((v498 < 32u32)) {
											v471 = v498;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v487 = v83.wrapping_add(44u64);
					v488 = (((v487 as u64)) as *const u32).read_unaligned();
					v489 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v488);
					v490 = (((v487 as u64)) as *const u32).read_unaligned();
					v491 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v490);
					v493 = (((v491.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v489, v493);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v466 = (((v128 as u64)) as *const u32).read_unaligned();
			if ((((v466.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v506 = v83.wrapping_add(52u64);
					v507 = (((v506 as u64)) as *const u32).read_unaligned();
					v508 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v507);
					v510 = (((v508.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v512 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v516 = v510.wrapping_add(128u32.wrapping_mul(v512.wrapping_mul(8u32).wrapping_add(7u32)));
					if v117 {
						v519 = 0u32;
						'l104: loop {
							v521 = (((v83.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v522 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v521);
							v523 = 4u32.wrapping_mul(v519);
							v526 = v522.wrapping_add(((344u32.wrapping_add(v523) as u64)));
							v527 = (((v506 as u64)) as *const u32).read_unaligned();
							v528 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v527);
							v532 = (((v528.wrapping_add(((v516.wrapping_add(v523) as u64))) as u64)) as *const u32).read_unaligned();
							(((v526 as u64)) as *mut u32).write_unaligned(v532);
							if v117 {
								v546 = v519.wrapping_add(1u32);
								if v117 {
									if ((v546 < 32u32)) {
										v519 = v546;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v535 = v83.wrapping_add(48u64);
				v536 = (((v535 as u64)) as *const u32).read_unaligned();
				v537 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v67, v536);
				v538 = (((v535 as u64)) as *const u32).read_unaligned();
				v539 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v74, v538);
				v541 = (((v539.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i218aafad057a2f14(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v116, v537, v541);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d262e0a7b287de3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v22: R<2>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v101: R<2>;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: u32;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v129: R<2>;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v190: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v185: bool;
	let mut v196: u64;
	let mut v198: u32;
	let mut v203: u32;
	let mut v247: bool;
	let mut v210: u32;
	let mut v253: bool;
	let mut v220: u32;
	let mut v228: u32;
	let mut v259: bool;
	let mut v237: u32;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u64;
	v22 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (cx.fp as u64).wrapping_add(7936);
	v74 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v22, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v76 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v76 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	core::ptr::copy((v74 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v22, a5, a3, a27);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v83 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v22, a5, a3, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v101 = add_r(splat(a27.wrapping_sub(v83).wrapping_mul(8u32) as u32), a28);
			v106 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v107 = cge_r(v101, splat(v106 as u32));
			v108 = v107;
			v109 = bic_r(v22, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v113 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v114 = (v113 != 0u32);
					if v114 {
						v129 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v125 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v127 = bsl_r(v109, splat(if ((v125 != 0u32)) { u32::MAX } else { 0 }), splat(if v114 { u32::MAX } else { 0 }));
						v129 = v127;
						break 'b8;
					}
				}
				v130 = bsl_r(v109, v129, v107);
				v117 = v130;
				break 'b7;
			} else {
				v117 = v107;
				break 'b7;
			}
		}
		v118 = v117;
		v119 = and_r(v22, v118);
		v120 = bic_r(v22, v119);
		v121 = any(&v120);
		if v121 {
			v133 = cne_r(v101, splat(0u32 as u32));
			v134 = and_r(v120, v133);
			v135 = orr_r(v119, v134);
			v136 = bic_r(v120, v135);
			v137 = any(&v136);
			if v137 {
				'b17: {
					v141 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v141);
					v144 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v144 != 0u32)) {
						'b18: {
							(((v142.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v142.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v142.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v142.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v142.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v142.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							v160 = v142.wrapping_add(352u64);
							v162 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							if ((v162 != 0u32)) {
								v190 = 1u32;
								break 'b18;
							} else {
								v190 = 0u32;
								break 'b18;
							}
						}
						'b25: {
							(((v160 as u64)) as *mut u32).write_unaligned(v190);
							(((v142.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v142.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
							v196 = v142.wrapping_add(364u64);
							v198 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							if ((v198 == 1u32)) {
								v203 = 0u32;
								break 'b25;
							} else {
								v203 = 1u32;
								break 'b25;
							}
						}
						'b33: {
							(((v196 as u64)) as *mut u32).write_unaligned(v203);
							(((v142.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((v142.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
							if v137 {
								v210 = 0u32;
								'l32: loop {
									(((v142.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v210)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v137 {
										v220 = v210.wrapping_add(1u32);
										if v137 {
											if ((v220 < 16u32)) {
												v210 = v220;
												continue 'l32;
											} else {
												break 'b33;
											}
										} else {
											break 'b33;
										}
									} else {
										break 'b33;
									}
								}
							} else {
								break 'b33;
							}
						}
						if v137 {
							v228 = 0u32;
							'l44: loop {
								(((v142.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v137 {
									v237 = v228.wrapping_add(1u32);
									if v137 {
										if ((v237 < 8u32)) {
											v228 = v237;
											continue 'l44;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v167 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v168 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v167);
				v170 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v173 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v172);
				v175 = (((v87.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v176 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v175);
				v177 = ie2d7bd2ee3094f9a(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v168, v173, v142, v176, v170);
				v179 = (((v168.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v180 = 4u32.wrapping_add(v179);
				v185 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v98, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v180).wrapping_mul(v177)) as u64)));
				if ((!v185)) {
					return ;
				} else {
					if v137 {
						v247 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v98, 4u32, 384u64);
						if ((!v247)) {
							return ;
						} else {
							if v137 {
								v253 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v98, 6u32, 384u64);
								if ((!v253)) {
									return ;
								} else {
									if v137 {
										v259 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v98, 7u32, 328u64);
										if ((!v259)) {
											return ;
										} else {
											if v137 {
												v266 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
												v267 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v266);
												v269 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
												v270 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v269);
												v272 = (((v87.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
												v273 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v272);
												v275 = (((v87.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v276 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v136, v73, v275);
												(((v267.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v177);
												(((v267.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v180);
												(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
												(((v270.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v180);
												(((v273.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
												(((v273.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
												(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
												return ;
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
	}
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d5c0767dddd0df0(cx: Cx) {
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	idbba7fa0a7888bda(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_term`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dad39e360b2f0b0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: i64;
	let mut v51: R<4>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v74: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v94: bool;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v105: i64;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v131: bool;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v144: i64;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v158: i64;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v31 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = a0.wrapping_add(8u64);
		v33 = (((v32 as u64)) as *const u64).read_unaligned();
		v34 = a0.wrapping_add(40u64);
		v35 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = ice38525a99021318(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v33, v34, v35, a2);
		v38 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v36));
		v41 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = and_r(v41, splat(65535u32 as u32));
		v44 = ceq_r(v42, splat(42u32 as u32));
		v45 = and_r(v2, v44);
		v46 = bic_r(v2, v44);
		v47 = any(&v45);
		if v47 {
			v50 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v51 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
			v55 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
			v58 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v45, v55), 1);
			id3f5f07e31cdb794(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, a1, 3u32, splat64(v50 as u64), v51, cat_w(v58, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v63 = any(&v46);
		if v63 {
			'b11: {
				v66 = ceq_r(v42, splat(46u32 as u32));
				v67 = and_r(v46, v66);
				v68 = bic_r(v46, v66);
				v69 = any(&v67);
				if v69 {
					'b12: {
						v77 = a0.wrapping_add(16u64);
						v78 = (((v77 as u64)) as *const u64).read_unaligned();
						v80 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v83 = add64(cat_w(v80, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v85 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v78 as u64))) as *const u8, ix_on(v67, v80), 1);
						v87 = ceq_r(v85, splat(0u32 as u32));
						v88 = and_r(v67, v87);
						v89 = any(&v88);
						if v89 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v88)] as u32));
							(v99, v100) = (v88, 0u32);
							break 'b12;
						} else {
							(v99, v100) = (v7, v20);
							break 'b12;
						}
					}
					v101 = bic_r(v67, v99);
					v102 = any(&v101);
					if v102 {
						v105 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
						v106 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v107 = (((v77 as u64)) as *const u64).read_unaligned();
						v109 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v107 as u64))) as *const u8, ix_on(v101, v80), 1);
						id3f5f07e31cdb794(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v101, a1, 4u32, splat64(v105 as u64), v106, cat_w(v109, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v92, v93) = (v100, v99);
						break 'b11;
					} else {
						(v92, v93) = (v100, v99);
						break 'b11;
					}
				} else {
					(v92, v93) = (v20, v7);
					break 'b11;
				}
			}
			v94 = any(&v68);
			if v94 {
				'b21: {
					v115 = ceq_r(v42, splat(44u32 as u32));
					v116 = and_r(v68, v115);
					v117 = bic_r(v68, v115);
					v118 = any(&v116);
					if v118 {
						'b22: {
							v121 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v122 = ia83ce4fe1829da8b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v116, splat64(a0 as u64), a2, v121);
							v124 = ceq_r(v122, R([vdupq_n_u32(0); 2]));
							v125 = and_r(v116, v124);
							v126 = any(&v125);
							if v126 {
								(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v125)] as u32));
								v134 = bsl_r(v125, splat(1u32 as u32), splat(v92 as u32));
								v135 = orr_r(v93, v125);
								(v138, v139) = (v135, v134);
								break 'b22;
							} else {
								(v138, v139) = (v93, splat(v92 as u32));
								break 'b22;
							}
						}
						v140 = bic_r(v116, v138);
						v141 = any(&v140);
						if v141 {
							v144 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v145 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v146 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							id3f5f07e31cdb794(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v140, a1, 5u32, splat64(v144 as u64), v145, v146, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v129, v130) = (v139, v138);
							break 'b21;
						} else {
							(v129, v130) = (v139, v138);
							break 'b21;
						}
					} else {
						(v129, v130) = (splat(v92 as u32), v93);
						break 'b21;
					}
				}
				v131 = any(&v117);
				if v131 {
					'b29: {
						v151 = ceq_r(v42, splat(43u32 as u32));
						v152 = and_r(v117, v151);
						v153 = bic_r(v117, v151);
						v154 = any(&v152);
						if v154 {
							v158 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							id3f5f07e31cdb794(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v152, a1, 6u32, splat64(v158 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v163 = any(&v153);
					if v163 {
						(((a3 as u64)) as *mut u32).write_unaligned((words2(a2)[last(&v153)] as u32));
						v166 = bsl_r(v153, splat(2u32 as u32), v129);
						v167 = orr_r(v130, v153);
						(v72, v73) = (v167, v166);
						break 'b8;
					} else {
						(v72, v73) = (v130, v129);
						break 'b8;
					}
				} else {
					(v72, v73) = (v130, v129);
					break 'b8;
				}
			} else {
				(v72, v73) = (v93, splat(v92 as u32));
				break 'b8;
			}
		} else {
			(v72, v73) = (v7, splat(v20 as u32));
			break 'b8;
		}
	}
	v74 = bic_r(v2, v72);
	return bsl_r(v74, splat(4294967295u32 as u32), v73);
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e901415946aaa27(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	v0 = k;
	v10 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `plan_order_order_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e96f5e3f0bcfeb7(cx: Cx) {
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
	i7936862cadbc90c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_line_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ea93db9c1db32a1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) {
	let mut v3: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v97: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v99: R<2>;
	let mut v127: R<2>;
	let mut v100: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<4>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	'b3: {
		v3 = k;
		v32 = lda_u32(add64(a1, cat_w(a5, R([vdupq_n_u32(0); 2]))), v3);
		v34 = sx64(v32);
		v38 = lda_u32(add64(a1, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v40 = sx64(v38);
		v41 = add64(a0, splat64(176u64 as u64));
		v42 = lda_u32(v41, v3);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = bic_r(v3, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v41, v45);
			v49 = (words2(v48)[first(&v45) & 7] as u32);
			v50 = i9d979d2708d0d599(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v45, a0, v49, v34, v40);
			v51 = bsl_r(v45, v50, splat(4294967295u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = bic_r(v3, v56);
		v58 = any(&v57);
		if v58 {
			'b9: {
				v60 = lda_u32(v41, v57);
				v61 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, a0, v60, v54);
				v62 = fla((cx.fp as u64).wrapping_add(19200), 80);
				v63 = (l64(a0)[first(&v57) & 7] as u64);
				v65 = eq64(a0, splat64(v63 as u64));
				v66 = bic_r(v57, v65);
				v67 = any(&v66);
				if v67 {
					ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, a0, v61);
					v84 = fla((cx.fp as u64).wrapping_add(31232), 80);
					cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v57, 80);
					break 'b9;
				} else {
					i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, v63, v61);
					v88 = fla((cx.fp as u64).wrapping_add(31232), 80);
					cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(31232), &v57, 80);
					break 'b9;
				}
			}
			v91 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v57, v62, v54, splat(2u32 as u32));
			v92 = bsl_w(v57, v91, splat64((0i64 as i64) as u64));
			v70 = v92;
			break 'b8;
		} else {
			v70 = splat64((0i64 as i64) as u64);
			break 'b8;
		}
	}
	v74 = lda_u32(add64(a1, cat_w(add_r(a5, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	v76 = ceq_r(v74, splat(2u32 as u32));
	v77 = bic_r(v3, v76);
	v78 = bsl_r(v77, splat(0u32 as u32), splat(1u32 as u32));
	v80 = add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), a4));
	v81 = ia102816127875567(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v3, a0, v34, v40, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v94, v95, v96) = (v3, v81, splat(0u32 as u32));
	'l10: loop {
		'b15: {
			v97 = any(&v94);
			if v97 {
				v121 = cne_r(v95, splat(4294967295u32 as u32));
				v122 = and_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					v127 = bsl_r(v122, add_r(v96, splat(1u32 as u32)), v96);
					if v123 {
						'b20: {
							v130 = add64(a0, splat64(180u64 as u64));
							v131 = lda_u32(v130, v122);
							v132 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v131, v95);
							v133 = fla((cx.fp as u64).wrapping_add(26880), 80);
							v134 = (l64(a0)[first(&v122) & 7] as u64);
							v136 = eq64(a0, splat64(v134 as u64));
							v137 = bic_r(v122, v136);
							v138 = any(&v137);
							if v138 {
								ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v132);
								v142 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b20;
							} else {
								i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v134, v132);
								v146 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b20;
							}
						}
						'b23: {
							v149 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v133, v95, splat(2u32 as u32));
							v150 = lda_u32(v130, v122);
							v151 = i33371c578793892a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v150, v95);
							if v138 {
								ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, a0, v151);
								v154 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b23;
							} else {
								i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v134, v151);
								v158 = fla((cx.fp as u64).wrapping_add(38912), 80);
								cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(38912), &v122, 80);
								break 'b23;
							}
						}
						v161 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v122, v133, v95, splat(3u32 as u32));
						v162 = ia102816127875567(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v122, a0, v34, v40, splat(if false { u32::MAX } else { 0 }), v149, v161);
						(v94, v95, v96) = (v122, v162, v127);
						continue 'l10;
					} else {
						v99 = v127;
						break 'b15;
					}
				} else {
					v99 = v96;
					break 'b15;
				}
			} else {
				v99 = v96;
				break 'b15;
			}
		}
		v100 = fla((cx.fp as u64).wrapping_add(10752), 64);
		{ let i = words2(iota(0)); stj_u64(v3, a1, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, a2, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, a3, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, v34, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, v40, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v3, v70, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v3, v78, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v3, v99, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v3, v80, |j| (((cx.fp as u64).wrapping_add(10752).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
		return ;
	}
}

/// `wv_put`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1eb35e3a339b5018(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v72: R<4>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v86: R<2>;
	let mut v77: R<2>;
	let mut v84: R<2>;
	let mut v89: u32;
	v2 = k;
	v17 = (l64(a0)[first(&v2) & 7] as u64);
	v19 = eq64(a0, splat64(v17 as u64));
	v20 = bic_r(v2, v19);
	v21 = (l64(a2)[first(&v2) & 7] as u64);
	v23 = eq64(a2, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = orr_r(v20, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add64(a0, splat64(324u64 as u64));
		v29 = lda_u32(v28, v2);
		v31 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
		v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a3), splat(0u32 as u32))));
		(v39, v40) = (v2, 0u32);
		'l3: loop {
			'b8: {
				v41 = any(&v39);
				if v41 {
					v64 = clt_r(splat(v40 as u32), v29);
					v65 = and_r(v39, v64);
					v66 = any(&v65);
					if v66 {
						'b13: {
							v72 = add64(a2, cat_w(add_r(v35, splat(4u32.wrapping_mul(v40) as u32)), R([vdupq_n_u32(0); 2])));
							if ((v40 == 3u32)) {
								v86 = splat(0u32 as u32);
								break 'b13;
							} else {
								v77 = lda_u32(v28, v65);
								v84 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, a1), splat(v40 as u32)))), R([vdupq_n_u32(0); 2]))), v65);
								v86 = v84;
								break 'b13;
							}
						}
						sta_u32(v72, v65, v86);
						if v66 {
							v89 = v40.wrapping_add(1u32);
							(v39, v40) = (v65, v89);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			v45 = add64(a2, cat_w(add_r(v35, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
			v46 = lda_u32(v28, v2);
			v53 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			sta_u32(v45, v2, mul_r(v53, a4));
			v59 = cne_r(a5, splat(4294967295u32 as u32));
			v60 = and_r(v2, v59);
			v61 = any(&v60);
			if v61 {
				sta_u32(add64(a2, cat_w(add_r(v35, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5))), R([vdupq_n_u32(0); 2]))), v60, a6);
				return ;
			} else {
				return ;
			}
		}
	} else {
		i50a5a15a0b15669c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, a1, v21, a3, a4, a5, a6);
		return ;
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ec646a8627af495(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v77: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v94: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = i4c7506acf17ed8a3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = if948f766fb84fa5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, splat(a4 as u32), v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					v43 = 0u32;
					'l9: loop {
						v44 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v46 = ((v43 as u64)).wrapping_mul(8u64);
						v47 = add64(v44, splat64(v46 as u64));
						v48 = 11u32.wrapping_add(v43);
						v49 = if948f766fb84fa5f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v50 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v49);
						v52 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v54 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v50, splat(a4 as u32), splat(v48 as u32));
						{ let i = words2(iota(0)); stj_u64(v36, v54, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v77 = v43.wrapping_add(1u32);
							if v37 {
								if ((v77 < 4u32)) {
									v43 = v77;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v60 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v60), 1);
			v64 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v65 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v66 = i1b243ff4b7db06c1(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v63, v64, v65);
			v68 = ceq_r(v66, R([vdupq_n_u32(0); 2]));
			v69 = and_r(v36, v68);
			v70 = bsl_w(v69, splat64((0i64 as i64) as u64), v35);
			v71 = orr_r(v34, v69);
			v72 = bic_r(v36, v71);
			v73 = any(&v72);
			if v73 {
				v85 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v86 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v72, a0, v85);
				v87 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v88 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v92 = lda_u32(add64(v86, cat_w(add_r(v88, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v72);
				v94 = bsl_w(v72, cat_w(v92, R([vdupq_n_u32(0); 2])), v70);
				v41 = v94;
				break 'b8;
			} else {
				v41 = v70;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `state_reading`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f0bc54b4ca21faf(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: R<4>) {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v94: R<2>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	v13 = 0u32;
	sta_u64(a3, v1, splat64(0u64 as u64));
	v15 = add64(a3, splat64(8u64 as u64));
	sta_u64(v15, v1, splat64(0u64 as u64));
	v17 = add64(a3, splat64(16u64 as u64));
	sta_u64(v17, v1, splat64(0u64 as u64));
	(v20, v21, v22, v23, v24) = (v1, a1, splat(v13 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
	'l1: loop {
		v25 = any(&v20);
		if v25 {
			v28 = cne_r(v21, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = any(&v29);
			if v30 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v34 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v35 = (l64(a0)[first(&v29) & 7] as u64);
					v37 = eq64(a0, splat64(v35 as u64));
					v38 = bic_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, a0, v21);
						v43 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					} else {
						i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v29, v35, v21);
						v47 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v29, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v29, 80);
					v52 = ld_u32(((cx.fp as u64).wrapping_add(9216).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9216).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v55 = bsl_r(v29, v52, v22);
					v56 = bsl_r(v29, v54, v23);
					v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
					v59 = and_r(v29, v58);
					v60 = any(&v59);
					if v60 {
						'b14: {
							v62 = fla((cx.fp as u64).wrapping_add(12288), 80);
							cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6656), &v59, 80);
							v64 = fla((cx.fp as u64).wrapping_add(15360), 4);
							v65 = fla((cx.fp as u64).wrapping_add(15616), 4);
							v66 = i5aec9f5514ef6421(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v59, v62, a2, v64, v65);
							v67 = v66;
							v68 = and_r(v59, v67);
							v69 = any(&v68);
							if v69 {
								v76 = ld_u64(((cx.fp as u64).wrapping_add(12288)) as *const u8, iota(0), 80);
								v77 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(4 * r))));
								v78 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15616)) as *const u32).add(4 * r))));
								v79 = i7aa1686dfdd421d3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v68, v76, v77, v78, a3);
								v80 = bsl_r(v68, v79, v66);
								v83 = v80;
								break 'b14;
							} else {
								v83 = v66;
								break 'b14;
							}
						}
						'b17: {
							v85 = ceq_r(v83, R([vdupq_n_u32(0); 2]));
							v86 = and_r(v59, v85);
							v87 = any(&v86);
							if v87 {
								sta_u64(a3, v86, splat64(0u64 as u64));
								sta_u64(v15, v86, splat64(0u64 as u64));
								sta_u64(v17, v86, splat64(0u64 as u64));
								break 'b17;
							} else {
								break 'b17;
							}
						}
						v94 = orr_r(v24, v59);
						v72 = v94;
						break 'b13;
					} else {
						v72 = v24;
						break 'b13;
					}
				}
				v73 = bic_r(v29, v72);
				v74 = bsl_r(v73, v55, v21);
				(v20, v21, v22, v23, v24) = (v73, v74, v55, v56, v72);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

