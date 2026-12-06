//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7075ddec82c04846(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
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
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v124: u64;
	let mut v179: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v144: R<1>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v215: u32;
	let mut v298: u64;
	let mut v300: R<1>;
	let mut v164: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: u8;
	let mut v223: bool;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v304: R<2>;
	let mut v305: u64;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v317: R<1>;
	let mut v234: R<1>;
	let mut v240: R<1>;
	let mut v238: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: u64;
	let mut v250: u64;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: R<1>;
	let mut v260: u64;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v267: R<1>;
	let mut v270: u64;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: R<1>;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v290: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = icf91c5d5e809cf05(cx, fp.wrapping_add(4608), v18, a0, a1);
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
				v84 = idd0b64b7944ff84e(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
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
											v137 = ifd25853bdc49a619(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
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
					v173 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v174 = and_r(v18, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v175 {
							if ((0u32 < v179)) {
								v215 = 0u32;
								'l36: loop {
									'b44: {
										v216 = ibf86343aaae0c354(cx, fp.wrapping_add(4608), v174, splat64(a0 as u64), a1, splat(v215 as u32));
										v217 = v216;
										v221 = (((a0.wrapping_add(((376u32.wrapping_add(v215) as u64))) as u64)) as *const u8).read_unaligned();
										v223 = (((v221 as u32)) == 1u32);
										v224 = v217;
										v226 = eor_r(v224, splat64(9223372036854775808u64 as u64));
										if v223 {
											v234 = lo::<1, 2>(v226);
											v240 = v234;
											break 'b44;
										} else {
											v238 = eor_r(((lo::<1, 2>(v224))), splat(2147483648u32 as u32));
											v240 = v238;
											break 'b44;
										}
									}
									'b47: {
										if v223 {
											v243 = lo::<1, 2>(shr64(v226, (32u64 as u32) % 64));
											v246 = v243;
											break 'b47;
										} else {
											v246 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v247 = a0.wrapping_add(776u64);
										v250 = v247.wrapping_add(((16u32.wrapping_mul(v215) as u64)));
										v251 = { let a = [(v250 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v253 = clt_r(v240, v251);
										v254 = and_r(v174, v253);
										v255 = any(&v254);
										if v255 {
											{ let b = bits(&v254); let xs = words1(v240); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v250 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v260 = v250.wrapping_add(4u64);
										v261 = { let a = [(v260 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v263 = cgt_r(v240, v261);
										v264 = and_r(v174, v263);
										v265 = any(&v264);
										if v265 {
											{ let b = bits(&v264); let xs = words1(v240); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v260 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v270 = v250.wrapping_add(8u64);
										v271 = { let a = [(v270 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v273 = clt_r(v246, v271);
										v274 = and_r(v174, v273);
										v275 = any(&v274);
										if v275 {
											{ let b = bits(&v274); let xs = words1(v246); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v280 = v250.wrapping_add(12u64);
										v281 = { let a = [(v280 as u64); 16]; let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v174); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v283 = cgt_r(v246, v281);
										v284 = and_r(v174, v283);
										v285 = any(&v284);
										if v285 {
											{ let b = bits(&v284); let xs = words1(v246); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v175 {
										v290 = v215.wrapping_add(1u32);
										if v175 {
											if ((v290 < v179)) {
												v215 = v290;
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
					v183 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v185 = a0.wrapping_add(((v183 as u64)));
					v188 = add64(splat64(v185 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v190 = { let a = at(0u64.wrapping_add((v185 as u64)), v96, 4); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v193 = v190;
					v194 = ceq_r(v193, splat((0i64 as i32) as u32));
					v197 = and_r(v194, cne_r(a2, splat((0i64 as i32) as u32)));
					v198 = bic_r(v18, v197);
					v199 = bsl_r(v198, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v200 = cne_r(v193, splat((0i64 as i32) as u32));
					v204 = and_r(v200, ceq_r(add_r(v193, a2), splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v209 = sub_r(v199, bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v211 = cne_r(v209, splat((0i64 as i32) as u32));
					v212 = and_r(v18, v211);
					v213 = any(&v212);
					if v213 {
						v298 = a0.wrapping_add(644u64);
						{ let a = [(v298 as u64); 16]; let xs = words1(v209); let ys = [0; 16]; let b = bits(&v212); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v304 = mul64(v38, sx64(a2));
				v305 = a0.wrapping_add(636u64);
				v306 = lo::<1, 2>(v304);
				v307 = { let a = [(v305 as u64); 16]; let xs = words1(v306); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = a0.wrapping_add(640u64);
				{ let a = [(v313 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v304, (32u64 as u32) % 64))), v312)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i708e9a29b583afd1(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u64;
	let mut v117: u64;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(44544);
	ic086693179f2f1dc(cx, fp.wrapping_add(27648), v5, v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 15] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = if762121b01fc084b(cx, fp.wrapping_add(27648), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = id2ad57e00e046617(cx, fp.wrapping_add(27648), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v107 = i8cbe686790887801(cx, fp.wrapping_add(27648), v100, v76, 11u32, cat_w(add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), add_r(v91, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v109 = ceq_r(v107, R([vdupq_n_u32(0); 1]));
				v110 = and_r(v100, v109);
				v111 = orr_r(v99, v110);
				v112 = bic_r(v100, v111);
				v113 = any(&v112);
				if v113 {
					v116 = (fp as u64).wrapping_add(19968);
					v117 = (fp as u64).wrapping_add(42496);
					i99fc309338f9bbaf(cx, fp.wrapping_add(27648), v112, v50, v68, v116.wrapping_sub(v117));
					v120 = fla((fp as u64).wrapping_add(19968), 216);
					v121 = (l64(v120)[first(&v112) & 15] as u64);
					core::ptr::copy((v121 as u64) as *const u8, (v116 as u64) as *mut u8, 216);
					v124 = (((v65.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(27648), v112, v50, v124);
					i0c3da7c90f227c44(cx, fp.wrapping_add(27648), v112, v116, v125, v91);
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i70938f3604bd8b54(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = idba4051999cc504b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i207757caffb87281(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ia07c0b240f707378(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `own_print`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i709b419ac040e525(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v17: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v38: u32;
	v1 = k;
	(v12, v13, v14) = (v1, 0u32, splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(splat(v13 as u32), a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, splat64((((v13 as u64)).wrapping_mul(4u64)) as u64)), v23);
					v31 = i2a48215f9d11599b(cx, fp.wrapping_add(9728), v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v38 = v13.wrapping_add(1u32);
						(v12, v13, v14) = (v23, v38, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<1, 2>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `wave_seed_seed_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i717bbe3cbc8b669a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v133: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v168: u32;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v176: u32;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: u32;
	let mut v210: u32;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v199: R<1>;
	let mut v211: u32;
	let mut v212: R<1>;
	let mut v244: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v236: u32;
	v14 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(39936);
	ic086693179f2f1dc(cx, fp.wrapping_add(23040), v14, v63.wrapping_sub(v64));
	v67 = fla((fp as u64).wrapping_add(7936), 176);
	v68 = (l64(v67)[first(&v14) & 15] as u64);
	core::ptr::copy((v68 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v70 = if762121b01fc084b(cx, fp.wrapping_add(23040), v14, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id2ad57e00e046617(cx, fp.wrapping_add(23040), v14, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v61) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v14, v111);
			v113 = bic_r(v14, v112);
			v114 = any(&v113);
			if v114 {
				'b12: {
					v117 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v117);
					v120 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v121 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v120);
					v123 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v123);
					v126 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v127 = v124.wrapping_add(324u64);
					v128 = (((v127 as u64)) as *const u32).read_unaligned();
					v129 = (((v127 as u64)) as *const u32).read_unaligned();
					v133 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v129 as u32), v104), splat(0u32 as u32))));
					if ((v126 == 0u32)) {
						v138 = (((v118.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						v141 = (((v118.wrapping_add(504u64) as u64)) as *const u32).read_unaligned();
						v143 = add_r(splat(v141 as u32), mul_r(splat(4u32 as u32), v139));
						v146 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v143), 1);
						v147 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v138 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
						(v151, v152, v153) = (v146, v147, splat(0u32 as u32));
						break 'b12;
					} else {
						if ((v126 == 1u32)) {
							v156 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
							v158 = add_r(splat(v156 as u32), mul_r(splat(4u32 as u32), v104));
							v161 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v158), 1);
							(v151, v152, v153) = (v161, splat(0u32 as u32), splat(0u32 as u32));
							break 'b12;
						} else {
							if ((v126 == 2u32)) {
								v165 = i55749ab97f0c8097(cx, fp.wrapping_add(23040), v113, v118, v121);
								v166 = add_r(splat(v165 as u32), v104);
								v168 = (((v118.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
								v170 = add_r(splat(v168 as u32), mul_r(splat(4u32 as u32), v166));
								v173 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v170), 1);
								(v151, v152, v153) = (v173, splat(0u32 as u32), splat(0u32 as u32));
								break 'b12;
							} else {
								'b27: {
									v176 = (((v118.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
									v177 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
									v179 = (((v118.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
									v181 = add_r(splat(v179 as u32), mul_r(splat(4u32 as u32), v177));
									v184 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v113, v181), 1);
									v186 = (((v121.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
									if ((v186 != 0u32)) {
										v190 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v191 = icf4e1a1928d3c175(cx, fp.wrapping_add(23040), v113, v63, v190);
										v194 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
										v197 = ldg_u32_o((0u64.wrapping_add((v191 as u64))) as *const u8, ix_on(v113, v194), 1);
										v201 = v197;
										break 'b27;
									} else {
										v199 = bsl_r(v113, { let w0 = words1(v104); let w1 = words1(splat(v176 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
										v201 = v199;
										break 'b27;
									}
								}
								v205 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v201), splat(1u32 as u32))));
								v208 = ldg_u32_o((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v113, v205), 1);
								(v151, v152, v153) = (v184, v201, v208);
								break 'b12;
							}
						}
					}
				}
				'b21: {
					if v114 {
						if ((0u32 < v128)) {
							v210 = 0u32;
							'l24: loop {
								v211 = 4u32.wrapping_mul(v210);
								v212 = add_r(v133, splat(v211 as u32));
								{ let i = words1(v212); stj_u32(v113, splat(0u32 as u32), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v114 {
									v236 = v210.wrapping_add(1u32);
									if v114 {
										if ((v236 < v128)) {
											v210 = v236;
											continue 'l24;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								} else {
									break 'b21;
								}
							}
						} else {
							break 'b21;
						}
					} else {
						break 'b21;
					}
				}
				v217 = add_r(v133, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v217, 1, v113, v151);
				v221 = add_r(v133, splat(4u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v221, 1, v113, v152);
				v225 = add_r(v133, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v225, 1, v113, splat(1u32 as u32));
				if ((v128 > 4u32)) {
					v244 = add_r(v133, splat(16u32 as u32));
					stg_u32_o((0u64.wrapping_add((v124 as u64))) as *mut u8, v244, 1, v113, v153);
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

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71850855403f92ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = iefc38b70d628906a(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i13f4098c0e7fe519(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(2u32 as u32));
					v34 = i13f4098c0e7fe519(cx, fp.wrapping_add(16384), v29, a0, splat(v15 as u32), v20, splat(3u32 as u32));
					v35 = i859d877f81dd17f6(cx, fp.wrapping_add(8704), v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v39 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v39, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `wv_group_work`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7188eb08e8120609(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v93: u64;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b8: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			'b9: {
				v54 = fla((fp as u64).wrapping_add(8704), 4);
				v93 = (fp as u64).wrapping_add(8704);
				{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v51, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v56 = fla((fp as u64).wrapping_add(8960), 4);
				{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(8960)) as *mut u32).add(16 * r), v.0[r], v51.0[r]); } }
				v58 = fla((fp as u64).wrapping_add(27136), 280);
				v59 = (l64(a0)[first(&v51) & 15] as u64);
				v61 = eq64(a0, splat64(v59 as u64));
				v62 = bic_r(v51, v61);
				v63 = any(&v62);
				if v63 {
					v68 = (fp as u64).wrapping_add(27136);
					v69 = (fp as u64).wrapping_add(64512);
					i367eb4a41a6a0acc(cx, fp.wrapping_add(45568), v51, a0, splat64(a1 as u64), splat64(a2 as u64), splat64(a4 as u64), splat64(a3 as u64), splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v68.wrapping_sub(v69));
					break 'b9;
				} else {
					v73 = (fp as u64).wrapping_add(27136);
					v74 = (fp as u64).wrapping_add(64512);
					i2470114e5faf3696(cx, fp.wrapping_add(45568), v51, v59, a1, a2, a4, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v73.wrapping_sub(v74));
					break 'b9;
				}
			}
			v78 = fla((fp as u64).wrapping_add(36352), 4);
			v80 = fla((fp as u64).wrapping_add(9472), 280);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(27136), &v51, 280);
			v82 = i0c179750f5a73fd8(cx, fp.wrapping_add(18944), v51, v80, a5, a6, v93, v56);
			v83 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(16 * r))));
			v85 = cne_r(v82, splat(4294967295u32 as u32));
			v86 = and_r(v51, v85);
			v87 = bic_r(v51, v85);
			v88 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8704)).wrapping_add(0) as *const u32).add(16 * r))));
			v91 = bsl_r(v51, add_r(v83, bsl_r(v87, splat(0u32 as u32), v88)), splat(0u32 as u32));
			v66 = v91;
			break 'b8;
		} else {
			v66 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v66;
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i718ab9ab6e6359c7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v57: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v163: u64;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u64;
	let mut v175: i64;
	let mut v176: i64;
	let mut v177: i64;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v275: i64;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v286: bool;
	let mut v662: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v313: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v373: bool;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v346: i64;
	let mut v347: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v395: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v406: R<2>;
	let mut v408: i64;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v596: i64;
	let mut v597: R<2>;
	let mut v598: i64;
	let mut v600: i64;
	let mut v601: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v605: R<1>;
	let mut v606: u32;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v459: bool;
	let mut v615: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v494: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v616: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: bool;
	let mut v472: i64;
	let mut v473: R<2>;
	let mut v474: i64;
	let mut v476: i64;
	let mut v477: R<2>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v579: i64;
	let mut v580: R<2>;
	let mut v581: i64;
	let mut v584: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v629: R<1>;
	let mut v630: bool;
	let mut v518: i64;
	let mut v519: R<2>;
	let mut v520: i64;
	let mut v522: i64;
	let mut v523: R<2>;
	let mut v632: i64;
	let mut v633: i64;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v527: R<1>;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v649: u32;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: bool;
	let mut v554: i64;
	let mut v555: i64;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v571: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v53 = ic34b2a60dcdbe56a(cx, fp.wrapping_add(6144), v1, a0, a2);
		if v53 {
			v55 = i8a29b2d3da903dc8(cx, fp.wrapping_add(6144), v1, a0, a1, a2, a3);
			v61 = v55;
			break 'b3;
		} else {
			'b6: {
				v57 = i216e478c4201253b(cx, fp.wrapping_add(7168), v1, a0, a2);
				if ((((v57 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v66, v67, v68) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v66, v67, v68) = (v1, v6, v15);
					break 'b6;
				}
			}
			v69 = any(&v66);
			if v69 {
				v71 = a0.wrapping_add(8u64);
				v72 = (((v71 as u64)) as *const u64).read_unaligned();
				v73 = a0.wrapping_add(40u64);
				v74 = (((v71 as u64)) as *const u64).read_unaligned();
				v75 = i87e2cd454c062a41(cx, fp.wrapping_add(7168), v66, v72, v73, v74, splat(a2 as u32));
				(v78, v79, v80, v81) = (v66, v75, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v82 = any(&v78);
						if v82 {
							v93 = cne_r(v79, splat(4294967295u32 as u32));
							v94 = and_r(v78, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i09cda9cee86f9e27(cx, fp.wrapping_add(7168), v94, a0, v79);
								v103 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v98, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v104 = and_r(v94, v103);
								v106 = ceq_r(v80, splat(0u32 as u32));
								v107 = bic_r(v104, v106);
								v109 = bsl_r(v104, bsl_r(v107, v81, v79), v81);
								v111 = bsl_r(v104, add_r(v80, splat(1u32 as u32)), v80);
								v112 = bic_r(v94, v67);
								v113 = any(&v112);
								if v113 {
									v116 = i30b3f28515649c0c(cx, fp.wrapping_add(6144), v112, a0, a2, v79);
									(v78, v79, v80, v81) = (v112, v116, v111, v109);
									continue 'l9;
								} else {
									(v84, v85) = (v111, v109);
									break 'b14;
								}
							} else {
								(v84, v85) = (v80, v81);
								break 'b14;
							}
						} else {
							(v84, v85) = (v80, v81);
							break 'b14;
						}
					}
					'b19: {
						v86 = bic_r(v66, v67);
						v88 = cne_r(v84, splat(1u32 as u32));
						v89 = and_r(v86, v88);
						v90 = any(&v89);
						if v90 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v120 = bsl_r(v89, splat(5u32 as u32), splat(v68 as u32));
							v121 = orr_r(v67, v89);
							(v124, v125) = (v121, v120);
							break 'b19;
						} else {
							(v124, v125) = (v67, splat(v68 as u32));
							break 'b19;
						}
					}
					v126 = bic_r(v86, v124);
					v127 = any(&v126);
					if v127 {
						'b24: {
							v129 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v126, a0, v85, 29u32);
							v131 = cne_r(v129, splat(4294967295u32 as u32));
							v132 = and_r(v126, v131);
							v133 = any(&v132);
							if v133 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v85)[last(&v132)] as u32));
								v137 = bsl_r(v132, splat(6u32 as u32), v125);
								v138 = orr_r(v124, v132);
								(v141, v142) = (v138, v137);
								break 'b24;
							} else {
								(v141, v142) = (v124, v125);
								break 'b24;
							}
						}
						v143 = bic_r(v126, v141);
						v144 = any(&v143);
						if v144 {
							'b29: {
								v146 = i592fadf29eeee40d(cx, fp.wrapping_add(6144), v143, a0, a2, 28u32);
								v148 = cne_r(v146, splat(4294967295u32 as u32));
								v149 = and_r(v143, v148);
								v150 = any(&v149);
								if v150 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v154 = bsl_r(v149, splat(7u32 as u32), v142);
									v155 = orr_r(v141, v149);
									(v158, v159) = (v155, v154);
									break 'b29;
								} else {
									(v158, v159) = (v141, v142);
									break 'b29;
								}
							}
							v160 = bic_r(v143, v158);
							v161 = any(&v160);
							if v161 {
								v163 = (fp as u64).wrapping_add(1792);
								v164 = ifee9fc8218862c96(cx, fp.wrapping_add(6144), v160, a0, v85, v163, a3);
								v166 = cne_r(v164, splat(4294967295u32 as u32));
								v167 = and_r(v160, v166);
								v168 = bsl_r(v167, v164, v159);
								v169 = orr_r(v158, v167);
								v170 = bic_r(v160, v169);
								v171 = any(&v170);
								if v171 {
									'b36: {
										v174 = a0.wrapping_add(176u64);
										v175 = (((v174 as u64)) as *const i64).read_unaligned();
										v176 = (a2 as i64);
										v177 = (((v163 as u64)) as *const i64).read_unaligned();
										if0df86184881d7c1(cx, fp.wrapping_add(6144), v170, a1, 0u32, splat64(v175 as u64), splat64(v176 as u64), splat64(v177 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v179 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v170, a0, v85, 30u32);
										v181 = cne_r(v179, splat(4294967295u32 as u32));
										v182 = and_r(v170, v181);
										v183 = any(&v182);
										if v183 {
											v186 = ie348b4b25830cc5e(cx, fp.wrapping_add(6144), v182, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), v179, a3);
											v188 = cne_r(v186, splat(4294967295u32 as u32));
											v189 = and_r(v182, v188);
											v190 = bsl_r(v189, v186, v168);
											v191 = orr_r(v169, v189);
											(v194, v195) = (v191, v190);
											break 'b36;
										} else {
											(v194, v195) = (v169, v168);
											break 'b36;
										}
									}
									v196 = bic_r(v170, v194);
									v197 = any(&v196);
									if v197 {
										v199 = i592fadf29eeee40d(cx, fp.wrapping_add(6144), v196, a0, a2, 27u32);
										v201 = ceq_r(v199, splat(4294967295u32 as u32));
										v202 = and_r(v196, v201);
										v203 = bsl_r(v202, splat(4294967295u32 as u32), v195);
										v204 = orr_r(v194, v202);
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b43: {
												v209 = i09cda9cee86f9e27(cx, fp.wrapping_add(7168), v205, a0, v199);
												v212 = cne_r(and_r(v209, splat(65535u32 as u32)), splat(23u32 as u32));
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v199)[last(&v213)] as u32));
													v218 = bsl_r(v213, splat(8u32 as u32), v203);
													v219 = orr_r(v204, v213);
													(v222, v223) = (v219, v218);
													break 'b43;
												} else {
													(v222, v223) = (v204, v203);
													break 'b43;
												}
											}
											v224 = bic_r(v205, v222);
											v225 = any(&v224);
											if v225 {
												v227 = (((v71 as u64)) as *const u64).read_unaligned();
												v228 = (((v71 as u64)) as *const u64).read_unaligned();
												v229 = i87e2cd454c062a41(cx, fp.wrapping_add(7168), v224, v227, v73, v228, v199);
												(v232, v233, v234, v235, v236) = (v224, v229, v222, splat((0i64 as i32) as u32), v223);
												'l46: loop {
													'b51: {
														v237 = any(&v232);
														if v237 {
															v245 = cne_r(v233, splat(4294967295u32 as u32));
															v246 = and_r(v232, v245);
															v247 = any(&v246);
															if v247 {
																'b56: {
																	v250 = i52283268c8b252f0(cx, fp.wrapping_add(6144), v246, a0, v233);
																	v252 = ceq_r(v250, R([vdupq_n_u32(0); 1]));
																	v253 = and_r(v246, v252);
																	v254 = bic_r(v246, v253);
																	v255 = bic_r(v254, v234);
																	v256 = any(&v255);
																	if v256 {
																		'b57: {
																			v259 = i09cda9cee86f9e27(cx, fp.wrapping_add(7168), v255, a0, v233);
																			v260 = and_r(v259, splat(65535u32 as u32));
																			v262 = ceq_r(v260, splat(25u32 as u32));
																			v263 = and_r(v255, v262);
																			v264 = bic_r(v255, v262);
																			v265 = any(&v263);
																			if v265 {
																				v275 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																				v276 = i331749f0f22c24da(cx, fp.wrapping_add(6144), v263, a0, a1, a2, v235, v275, v233, a3);
																				v278 = cne_r(v276, splat(4294967295u32 as u32));
																				v279 = and_r(v263, v278);
																				v280 = bsl_r(v279, v276, v236);
																				v281 = orr_r(v234, v279);
																				(v284, v285) = (v280, v281);
																				break 'b57;
																			} else {
																				(v284, v285) = (v236, v234);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v286 = any(&v264);
																			if v286 {
																				'b67: {
																					v289 = ceq_r(v260, splat(26u32 as u32));
																					v290 = and_r(v264, v289);
																					v291 = bic_r(v264, v289);
																					v292 = any(&v290);
																					if v292 {
																						'b68: {
																							v304 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v290, a0, v233, 33u32);
																							v306 = ceq_r(v304, splat(4294967295u32 as u32));
																							v307 = and_r(v290, v306);
																							v308 = any(&v307);
																							if v308 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v307)] as u32));
																								v316 = bsl_r(v307, splat(9u32 as u32), v284);
																								v317 = orr_r(v285, v307);
																								(v320, v321) = (v317, v316);
																								break 'b68;
																							} else {
																								(v320, v321) = (v285, v284);
																								break 'b68;
																							}
																						}
																						v322 = bic_r(v290, v253);
																						v323 = bic_r(v322, v320);
																						v324 = any(&v323);
																						if v324 {
																							'b80: {
																								v326 = i09cda9cee86f9e27(cx, fp.wrapping_add(7168), v323, a0, v304);
																								v329 = cne_r(and_r(v326, splat(65535u32 as u32)), splat(25u32 as u32));
																								v330 = and_r(v323, v329);
																								v331 = any(&v330);
																								if v331 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v304)[last(&v330)] as u32));
																									v335 = bsl_r(v330, splat(10u32 as u32), v321);
																									v336 = orr_r(v320, v330);
																									(v339, v340) = (v336, v335);
																									break 'b80;
																								} else {
																									(v339, v340) = (v320, v321);
																									break 'b80;
																								}
																							}
																							v341 = bic_r(v323, v253);
																							v342 = bic_r(v341, v339);
																							v343 = any(&v342);
																							if v343 {
																								v346 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v347 = i331749f0f22c24da(cx, fp.wrapping_add(6144), v342, a0, a1, a2, v235, v346, v304, a3);
																								v349 = cne_r(v347, splat(4294967295u32 as u32));
																								v350 = and_r(v342, v349);
																								v351 = bsl_r(v350, v347, v340);
																								v352 = orr_r(v339, v350);
																								(v311, v312) = (v351, v352);
																								break 'b67;
																							} else {
																								(v311, v312) = (v340, v339);
																								break 'b67;
																							}
																						} else {
																							(v311, v312) = (v321, v320);
																							break 'b67;
																						}
																					} else {
																						(v311, v312) = (v284, v285);
																						break 'b67;
																					}
																				}
																				v313 = any(&v291);
																				if v313 {
																					'b79: {
																						v356 = ceq_r(v260, splat(27u32 as u32));
																						v357 = and_r(v291, v356);
																						v358 = bic_r(v291, v356);
																						v359 = any(&v357);
																						if v359 {
																							'b81: {
																								v362 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v357, a0, v233, 35u32);
																								v364 = ceq_r(v362, splat(4294967295u32 as u32));
																								v365 = and_r(v357, v364);
																								v366 = any(&v365);
																								if v366 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v365)] as u32));
																									v376 = bsl_r(v365, splat(11u32 as u32), v311);
																									v377 = orr_r(v312, v365);
																									(v380, v381) = (v377, v376);
																									break 'b81;
																								} else {
																									(v380, v381) = (v312, v311);
																									break 'b81;
																								}
																							}
																							v382 = bic_r(v357, v253);
																							v383 = bic_r(v382, v380);
																							v384 = any(&v383);
																							if v384 {
																								'b90: {
																									v386 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v383, a0, v233, 36u32);
																									v388 = ceq_r(v386, splat(4294967295u32 as u32));
																									v389 = bic_r(v383, v388);
																									v390 = any(&v389);
																									if v390 {
																										v393 = i09cda9cee86f9e27(cx, fp.wrapping_add(7168), v389, a0, v386);
																										v395 = bsl_r(v389, and_r(v393, splat(65535u32 as u32)), splat(0u32 as u32));
																										v398 = v395;
																										break 'b90;
																									} else {
																										v398 = splat(0u32 as u32);
																										break 'b90;
																									}
																								}
																								'b93: {
																									v399 = ceq_r(v398, splat(31u32 as u32));
																									v401 = orr_r(v399, ceq_r(v398, splat(32u32 as u32)));
																									v402 = v401;
																									v403 = and_r(v383, v402);
																									v404 = any(&v403);
																									if v404 {
																										v406 = ice61153c146f1bc8(cx, fp.wrapping_add(6144), v403, a0, v362);
																										v408 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
																										v410 = bsl_r(v403, eq64(v406, splat64(v408 as u64)), v401);
																										v413 = v410;
																										break 'b93;
																									} else {
																										v413 = v401;
																										break 'b93;
																									}
																								}
																								'b98: {
																									v414 = v413;
																									v415 = and_r(v383, v414);
																									v416 = any(&v415);
																									if v416 {
																										'b99: {
																											v418 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v415, a0, v233, 34u32);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v415, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v421)] as u32));
																												v434 = bsl_r(v421, splat(12u32 as u32), v381);
																												v435 = orr_r(v380, v421);
																												(v438, v439) = (v435, v434);
																												break 'b99;
																											} else {
																												(v438, v439) = (v380, v381);
																												break 'b99;
																											}
																										}
																										v440 = bic_r(v415, v253);
																										v441 = bic_r(v440, v438);
																										v442 = any(&v441);
																										if v442 {
																											'b111: {
																												v444 = v399;
																												v445 = and_r(v441, v444);
																												v446 = bic_r(v441, v444);
																												v447 = any(&v445);
																												if v447 {
																													'b114: {
																														v450 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v445, a0, v386, 39u32);
																														v452 = ceq_r(v450, splat(4294967295u32 as u32));
																														v453 = and_r(v445, v452);
																														v454 = any(&v453);
																														if v454 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v453)] as u32));
																															v462 = bsl_r(v453, splat(16u32 as u32), v439);
																															v463 = orr_r(v438, v453);
																															(v466, v467) = (v463, v462);
																															break 'b114;
																														} else {
																															(v466, v467) = (v438, v439);
																															break 'b114;
																														}
																													}
																													v468 = bic_r(v445, v253);
																													v469 = bic_r(v468, v466);
																													v470 = any(&v469);
																													if v470 {
																														v472 = (((v174 as u64)) as *const i64).read_unaligned();
																														v473 = sx64(v235);
																														v474 = ((-1i64 as i32) as i64);
																														v476 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v477 = ice61153c146f1bc8(cx, fp.wrapping_add(6144), v469, a0, v450);
																														if0df86184881d7c1(cx, fp.wrapping_add(6144), v469, a1, 1u32, splat64(v472 as u64), splat64(v176 as u64), v473, splat64(v474 as u64), splat64(v476 as u64), v477);
																														v479 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v469, a0, v386, 30u32);
																														v481 = cne_r(v479, splat(4294967295u32 as u32));
																														v482 = and_r(v469, v481);
																														v483 = any(&v482);
																														if v483 {
																															v486 = ie348b4b25830cc5e(cx, fp.wrapping_add(6144), v482, a0, a1, splat(a2 as u32), v235, v479, a3);
																															v488 = cne_r(v486, splat(4294967295u32 as u32));
																															v489 = and_r(v482, v488);
																															v490 = bsl_r(v489, v486, v467);
																															v491 = orr_r(v466, v489);
																															(v457, v458) = (v490, v491);
																															break 'b111;
																														} else {
																															(v457, v458) = (v467, v466);
																															break 'b111;
																														}
																													} else {
																														(v457, v458) = (v467, v466);
																														break 'b111;
																													}
																												} else {
																													(v457, v458) = (v439, v438);
																													break 'b111;
																												}
																											}
																											'b122: {
																												v459 = any(&v446);
																												if v459 {
																													'b127: {
																														v494 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v446, a0, v386, 35u32);
																														v496 = ceq_r(v494, splat(4294967295u32 as u32));
																														v497 = and_r(v446, v496);
																														v498 = any(&v497);
																														if v498 {
																															(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v497)] as u32));
																															v508 = bsl_r(v497, splat(17u32 as u32), v457);
																															v509 = orr_r(v458, v497);
																															(v512, v513) = (v509, v508);
																															break 'b127;
																														} else {
																															(v512, v513) = (v458, v457);
																															break 'b127;
																														}
																													}
																													v514 = bic_r(v446, v253);
																													v515 = bic_r(v514, v512);
																													v516 = any(&v515);
																													if v516 {
																														v518 = (((v174 as u64)) as *const i64).read_unaligned();
																														v519 = sx64(v235);
																														v520 = ((-1i64 as i32) as i64);
																														v522 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
																														v523 = ice61153c146f1bc8(cx, fp.wrapping_add(6144), v515, a0, v494);
																														if0df86184881d7c1(cx, fp.wrapping_add(6144), v515, a1, 1u32, splat64(v518 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v522 as u64), v523);
																														if v516 {
																															(v527, v528, v529, v530) = (v515, 0u32, v513, v512);
																															'l138: loop {
																																'b145: {
																																	if ((v528 == 0u32)) {
																																		v537 = 34u32;
																																		break 'b145;
																																	} else {
																																		v537 = 36u32;
																																		break 'b145;
																																	}
																																}
																																'b150: {
																																	v538 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v527, a0, v386, v537);
																																	v540 = ceq_r(v538, splat(4294967295u32 as u32));
																																	v541 = and_r(v527, v540);
																																	v542 = any(&v541);
																																	if v542 {
																																		(((a3 as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v541)] as u32));
																																		v545 = bsl_r(v541, splat(18u32 as u32), v529);
																																		v546 = orr_r(v530, v541);
																																		(v549, v550) = (v546, v545);
																																		break 'b150;
																																	} else {
																																		(v549, v550) = (v530, v529);
																																		break 'b150;
																																	}
																																}
																																'b153: {
																																	v551 = bic_r(v527, v549);
																																	v552 = any(&v551);
																																	if v552 {
																																		v554 = (((v174 as u64)) as *const i64).read_unaligned();
																																		v555 = (v528 as i64);
																																		if0df86184881d7c1(cx, fp.wrapping_add(6144), v551, a1, 2u32, splat64(v554 as u64), splat64(v176 as u64), v519, splat64(v520 as u64), splat64(v555 as u64), cat_w(v538, R([vdupq_n_u32(0); 1])));
																																		v558 = id8fe29dc86751559(cx, fp.wrapping_add(6144), v551, a0, a1, v538, a3);
																																		v560 = cne_r(v558, splat(4294967295u32 as u32));
																																		v561 = and_r(v551, v560);
																																		v562 = bsl_r(v561, v558, v550);
																																		v563 = orr_r(v549, v561);
																																		(v566, v567) = (v563, v562);
																																		break 'b153;
																																	} else {
																																		(v566, v567) = (v549, v550);
																																		break 'b153;
																																	}
																																}
																																v568 = bic_r(v527, v566);
																																v569 = any(&v568);
																																if v569 {
																																	v571 = v528.wrapping_add(1u32);
																																	if v569 {
																																		if ((v571 < 2u32)) {
																																			(v527, v528, v529, v530) = (v568, v571, v567, v566);
																																			continue 'l138;
																																		} else {
																																			(v501, v502) = (v566, v567);
																																			break 'b122;
																																		}
																																	} else {
																																		(v501, v502) = (v566, v567);
																																		break 'b122;
																																	}
																																} else {
																																	(v501, v502) = (v566, v567);
																																	break 'b122;
																																}
																															}
																														} else {
																															(v501, v502) = (v512, v513);
																															break 'b122;
																														}
																													} else {
																														(v501, v502) = (v512, v513);
																														break 'b122;
																													}
																												} else {
																													(v501, v502) = (v458, v457);
																													break 'b122;
																												}
																											}
																											v503 = bic_r(v441, v253);
																											v504 = bic_r(v503, v501);
																											v505 = any(&v504);
																											if v505 {
																												v579 = (((v174 as u64)) as *const i64).read_unaligned();
																												v580 = sx64(v235);
																												v581 = ((-1i64 as i32) as i64);
																												if0df86184881d7c1(cx, fp.wrapping_add(6144), v504, a1, 2u32, splat64(v579 as u64), splat64(v176 as u64), v580, splat64(v581 as u64), splat64(v581 as u64), cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v584 = id8fe29dc86751559(cx, fp.wrapping_add(6144), v504, a0, a1, v418, a3);
																												v586 = cne_r(v584, splat(4294967295u32 as u32));
																												v587 = and_r(v504, v586);
																												v588 = bsl_r(v587, v584, v502);
																												v589 = orr_r(v501, v587);
																												v590 = bic_r(v504, v589);
																												v592 = bsl_r(v590, add_r(v235, splat((1i64 as i32) as u32)), v235);
																												v593 = orr_r(v253, v590);
																												(v425, v426, v427, v428) = (v593, v589, v592, v588);
																												break 'b98;
																											} else {
																												(v425, v426, v427, v428) = (v253, v501, v235, v502);
																												break 'b98;
																											}
																										} else {
																											(v425, v426, v427, v428) = (v253, v438, v235, v439);
																											break 'b98;
																										}
																									} else {
																										(v425, v426, v427, v428) = (v253, v380, v235, v381);
																										break 'b98;
																									}
																								}
																								v429 = bic_r(v383, v425);
																								v430 = bic_r(v429, v426);
																								v431 = any(&v430);
																								if v431 {
																									v596 = (((v174 as u64)) as *const i64).read_unaligned();
																									v597 = sx64(v427);
																									v598 = ((-1i64 as i32) as i64);
																									v600 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
																									v601 = ice61153c146f1bc8(cx, fp.wrapping_add(6144), v430, a0, v362);
																									if0df86184881d7c1(cx, fp.wrapping_add(6144), v430, a1, 1u32, splat64(v596 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v600 as u64), v601);
																									if v431 {
																										(v605, v606, v607, v608) = (v430, 0u32, v428, v426);
																										'l108: loop {
																											'b117: {
																												if ((v606 == 0u32)) {
																													v615 = 34u32;
																													break 'b117;
																												} else {
																													v615 = 36u32;
																													break 'b117;
																												}
																											}
																											'b130: {
																												v616 = if6344c1977c57ffb(cx, fp.wrapping_add(6144), v605, a0, v233, v615);
																												v618 = ceq_r(v616, splat(4294967295u32 as u32));
																												v619 = and_r(v605, v618);
																												v620 = any(&v619);
																												if v620 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v619)] as u32));
																													v623 = bsl_r(v619, splat(12u32 as u32), v607);
																													v624 = orr_r(v608, v619);
																													(v627, v628) = (v624, v623);
																													break 'b130;
																												} else {
																													(v627, v628) = (v608, v607);
																													break 'b130;
																												}
																											}
																											'b137: {
																												v629 = bic_r(v605, v627);
																												v630 = any(&v629);
																												if v630 {
																													v632 = (((v174 as u64)) as *const i64).read_unaligned();
																													v633 = (v606 as i64);
																													if0df86184881d7c1(cx, fp.wrapping_add(6144), v629, a1, 2u32, splat64(v632 as u64), splat64(v176 as u64), v597, splat64(v598 as u64), splat64(v633 as u64), cat_w(v616, R([vdupq_n_u32(0); 1])));
																													v636 = id8fe29dc86751559(cx, fp.wrapping_add(6144), v629, a0, a1, v616, a3);
																													v638 = cne_r(v636, splat(4294967295u32 as u32));
																													v639 = and_r(v629, v638);
																													v640 = bsl_r(v639, v636, v628);
																													v641 = orr_r(v627, v639);
																													(v644, v645) = (v641, v640);
																													break 'b137;
																												} else {
																													(v644, v645) = (v627, v628);
																													break 'b137;
																												}
																											}
																											v646 = bic_r(v605, v644);
																											v647 = any(&v646);
																											if v647 {
																												v649 = v606.wrapping_add(1u32);
																												if v647 {
																													if ((v649 < 2u32)) {
																														(v605, v606, v607, v608) = (v646, v649, v645, v644);
																														continue 'l108;
																													} else {
																														(v369, v370, v371, v372) = (v425, v645, v644, v427);
																														break 'b79;
																													}
																												} else {
																													(v369, v370, v371, v372) = (v425, v645, v644, v427);
																													break 'b79;
																												}
																											} else {
																												(v369, v370, v371, v372) = (v425, v645, v644, v427);
																												break 'b79;
																											}
																										}
																									} else {
																										(v369, v370, v371, v372) = (v425, v428, v426, v427);
																										break 'b79;
																									}
																								} else {
																									(v369, v370, v371, v372) = (v425, v428, v426, v427);
																									break 'b79;
																								}
																							} else {
																								(v369, v370, v371, v372) = (v253, v381, v380, v235);
																								break 'b79;
																							}
																						} else {
																							(v369, v370, v371, v372) = (v253, v311, v312, v235);
																							break 'b79;
																						}
																					}
																					v373 = any(&v358);
																					if v373 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v233)[last(&v358)] as u32));
																						v658 = bsl_r(v358, splat(13u32 as u32), v370);
																						v659 = orr_r(v371, v358);
																						(v295, v296, v297, v298) = (v369, v659, v372, v658);
																						break 'b64;
																					} else {
																						(v295, v296, v297, v298) = (v369, v371, v372, v370);
																						break 'b64;
																					}
																				} else {
																					(v295, v296, v297, v298) = (v253, v312, v235, v311);
																					break 'b64;
																				}
																			} else {
																				(v295, v296, v297, v298) = (v253, v285, v235, v284);
																				break 'b64;
																			}
																		}
																		v299 = bic_r(v255, v295);
																		v300 = bic_r(v299, v296);
																		v302 = bsl_r(v300, add_r(v297, splat((1i64 as i32) as u32)), v297);
																		(v268, v269, v270) = (v296, v302, v298);
																		break 'b56;
																	} else {
																		(v268, v269, v270) = (v234, v235, v236);
																		break 'b56;
																	}
																}
																v271 = bic_r(v246, v268);
																v272 = any(&v271);
																if v272 {
																	v662 = i9f378b0484a5d204(cx, fp.wrapping_add(6144), v271, a0, v199, v233);
																	(v232, v233, v234, v235, v236) = (v271, v662, v268, v269, v270);
																	continue 'l46;
																} else {
																	(v239, v240) = (v268, v270);
																	break 'b51;
																}
															} else {
																(v239, v240) = (v234, v236);
																break 'b51;
															}
														} else {
															(v239, v240) = (v234, v236);
															break 'b51;
														}
													}
													v241 = bic_r(v224, v239);
													v242 = bsl_r(v241, splat(4294967295u32 as u32), v240);
													v61 = v242;
													break 'b3;
												}
											} else {
												v61 = v223;
												break 'b3;
											}
										} else {
											v61 = v203;
											break 'b3;
										}
									} else {
										v61 = v195;
										break 'b3;
									}
								} else {
									v61 = v168;
									break 'b3;
								}
							} else {
								v61 = v159;
								break 'b3;
							}
						} else {
							v61 = v142;
							break 'b3;
						}
					} else {
						v61 = v125;
						break 'b3;
					}
				}
			} else {
				v61 = splat(v68 as u32);
				break 'b3;
			}
		}
	}
	return v61;
}

/// `k0_pass_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71bab341b7aa17a1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ic4519526b76831ea(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i71e49366a8f72fa2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 368);
	v33 = add64(splat64(a2 as u64), v32);
	v34 = add64(v33, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 368), [(v30.wrapping_add(0u64) as u64); 16], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72259e6e2b178ec3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72d8e80b9a6a11da(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i98c060592ea3a286(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72dfefae26ed1e91(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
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
		v14 = id1f6c4404291d42d(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3.wrapping_shr(10u32 as u32));
		v16 = i6f4b73abca4242f9(cx, fp.wrapping_add(4608), v2, a0, v14, ((a3 & 1023u32)), 1u32);
		v17 = (v16 as u32);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 < v22)) {
			v38 = v17;
			break 'b3;
		} else {
			v26 = i6c02ca6a3167e134(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, a3);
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

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i72e8d75ab4f60550(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = i7896aaca1c2df671(cx, fp.wrapping_add(11776), v1, a1, v28, a11);
		v30 = ie3f7eb9171c9ce1e(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = i8e68ed3782ae6988(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = i8e68ed3782ae6988(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

