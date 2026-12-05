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
pub(super) unsafe fn i50bcdb8e847c3363(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i32) {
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
	let mut v104: u64;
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
	let mut v137: i64;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: u64;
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
	v38 = i9147930c2232743f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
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
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
				v84 = i47ed2bb43e934479(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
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
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v96)[last(&v18)] as u32));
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
											v137 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v147 = v136.wrapping_add((((((((((((((((v137 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v149 = { let a = [(v147 as u64); 16]; let xs = words1(splat(a1.wrapping_add(1u32) as u32)); let ys = [0; 16]; let b = bits(&v110); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v150 = (v135 as u64);
											(((a0.wrapping_add(((v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v149)[last(&v110)] as u32));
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
										v213 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, splat64(a0 as u64), splat(a1 as u32), splat(v212 as u32));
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

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i50e92b6ac622f038(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v170: R<1>;
	let mut v176: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v178: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v239: bool;
	let mut v222: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v241: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v284: R<1>;
	let mut v291: bool;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v293: R<1>;
	let mut v382: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v327: u32;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v373: R<1>;
	let mut v378: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: u64;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v364: R<1>;
	let mut v355: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v18, v97);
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
		v108 = and_r(v18, v107);
		v109 = bic_r(v18, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v122);
			v125 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v125);
			v128 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v128);
			v131 = (((v123.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v123.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
			(v136, v137) = (v109, splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v138 = any(&v136);
					if v138 {
						v151 = clt_r(v137, splat(v133 as u32));
						v152 = and_r(v136, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v137));
							{ let i = words1(v157); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v161 = add_r(v157, splat(4u32 as u32));
							{ let i = words1(v161); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v165 = bic_r(v152, v108);
							v166 = any(&v165);
							if v166 {
								v170 = bsl_r(v165, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137) = (v165, v170);
								continue 'l11;
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v140 = v123.wrapping_add(476u64);
				v142 = (((v123.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
				v143 = iddc384dc00f13327(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v123, v142);
				(((v140 as u64)) as *mut u32).write_unaligned(v143);
				v145 = v123.wrapping_add(496u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = v123.wrapping_add(452u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				(v173, v174, v175) = (v109, splat(0u32 as u32), splat(v146 as u32));
				'l19: loop {
					'b24: {
						v176 = any(&v173);
						if v176 {
							v181 = clt_r(v174, splat(v148 as u32));
							v182 = and_r(v173, v181);
							v183 = any(&v182);
							if v183 {
								'b29: {
									v188 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v174)), splat(16u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v182, v188), 1);
									v193 = ceq_r(v191, splat(0u32 as u32));
									v194 = and_r(v182, v193);
									v195 = bic_r(v182, v194);
									v196 = bic_r(v195, v108);
									v197 = any(&v196);
									if v197 {
										v201 = (((v123.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
										v203 = add_r(splat(v201 as u32), mul_r(splat(4u32 as u32), v174));
										v206 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v203), 1);
										v207 = add_r(v206, splat(28u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v207), 1);
										v212 = cgt_r(v210, v175);
										v213 = and_r(v196, v212);
										v214 = bsl_r(v213, v210, v175);
										v217 = v214;
										break 'b29;
									} else {
										v217 = v175;
										break 'b29;
									}
								}
								v218 = bic_r(v182, v108);
								v219 = any(&v218);
								if v219 {
									v222 = bsl_r(v218, add_r(v174, splat(1u32 as u32)), v174);
									(v173, v174, v175) = (v218, v222, v217);
									continue 'l19;
								} else {
									v178 = v217;
									break 'b24;
								}
							} else {
								v178 = v175;
								break 'b24;
							}
						} else {
							v178 = v175;
							break 'b24;
						}
					}
					if v110 {
						(((v145 as u64)) as *mut u32).write_unaligned((words1(v178)[last(&v109)] as u32));
						v226 = (((v147 as u64)) as *const u32).read_unaligned();
						v228 = 336u32.wrapping_add(1704u32.wrapping_mul(v226));
						v229 = (((v147 as u64)) as *const u32).read_unaligned();
						v231 = v228.wrapping_add(4u32.wrapping_mul(v229));
						v233 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						(v236, v237, v238) = (v109, splat(0u32 as u32), splat(0u32 as u32));
						'l30: loop {
							'b37: {
								v239 = any(&v236);
								if v239 {
									v244 = clt_r(v237, splat(v233 as u32));
									v245 = and_r(v236, v244);
									v246 = any(&v245);
									if v246 {
										'b43: {
											v249 = mul_r(splat(8u32 as u32), v237);
											v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(0u32 as u32))));
											v255 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v252), 1);
											v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
											v261 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v258), 1);
											v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
											v267 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v264), 1);
											v269 = cne_r(v261, splat(4294967295u32 as u32));
											v270 = bic_r(v245, v269);
											v271 = bsl_r(v270, v267, v261);
											v272 = ceq_r(v255, splat(0u32 as u32));
											v275 = orr_r(v272, ceq_r(v271, splat(4294967295u32 as u32)));
											v276 = and_r(v245, v275);
											v277 = bic_r(v245, v276);
											v278 = bic_r(v277, v108);
											v279 = any(&v278);
											if v279 {
												(v288, v289, v290) = (v278, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l42: loop {
													'b50: {
														v291 = any(&v288);
														if v291 {
															v295 = clt_r(v289, splat(v133 as u32));
															v298 = and_r(v295, ceq_r(v290, R([vdupq_n_u32(0); 1])));
															v299 = and_r(v288, v298);
															v300 = any(&v299);
															if v300 {
																'b57: {
																	v304 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v289));
																	v307 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v299, v304), 1);
																	v309 = cne_r(v307, v255);
																	v310 = and_r(v299, v309);
																	v311 = bic_r(v299, v310);
																	v312 = bic_r(v311, v108);
																	v313 = any(&v312);
																	if v313 {
																		'b61: {
																			v316 = add_r(v304, splat(4u32 as u32));
																			v319 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v312, v316), 1);
																			v320 = R(core::array::from_fn(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
																			if v313 {
																				(v327, v328, v329) = (0u32, splat(0u32 as u32), splat64(0u64 as u64));
																				'l60: loop {
																					v333 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v327 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v334 = and_r(v312, v333);
																					v335 = (v327 as u64);
																					v340 = bsl_w(v334, orr_r(v329, shlv64(splat64(v335 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))), splat(63)))), v329);
																					v342 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v328);
																					if v313 {
																						v355 = v327.wrapping_add(1u32);
																						if v313 {
																							if ((v355 < 16u32)) {
																								(v327, v328, v329) = (v355, v342, v340);
																								continue 'l60;
																							} else {
																								(v344, v345) = (v340, v342);
																								break 'b61;
																							}
																						} else {
																							(v344, v345) = (v340, v342);
																							break 'b61;
																						}
																					} else {
																						(v344, v345) = (v340, v342);
																						break 'b61;
																					}
																				}
																			} else {
																				(v344, v345) = (splat64(0u64 as u64), splat(0u32 as u32));
																				break 'b61;
																			}
																		}
																		v346 = (words1(v271)[first(&v312) & 15] as u32);
																		v347 = (l64(v344)[first(&v312) & 15] as u64);
																		v348 = (words1(v345)[first(&v312) & 15] as u32);
																		v349 = if2392cefad479493(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v312, v65, v346, v347, v348);
																		v351 = bsl_r(v312, ceq_r(v349, R([vdupq_n_u32(0); 1])), v290);
																		v323 = v351;
																		break 'b57;
																	} else {
																		v323 = v290;
																		break 'b57;
																	}
																}
																v324 = bic_r(v299, v108);
																v325 = any(&v324);
																if v325 {
																	v364 = bsl_r(v324, add_r(v289, splat(1u32 as u32)), v289);
																	(v288, v289, v290) = (v324, v364, v323);
																	continue 'l42;
																} else {
																	v293 = v323;
																	break 'b50;
																}
															} else {
																v293 = v290;
																break 'b50;
															}
														} else {
															v293 = v290;
															break 'b50;
														}
													}
													if v279 {
														v367 = v293;
														v368 = and_r(v278, v367);
														v369 = any(&v368);
														if v369 {
															v373 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v238));
															{ let i = words1(v373); stj_u32(v368, v255, |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v378 = bsl_r(v368, add_r(v238, splat(1u32 as u32)), v238);
															v284 = v378;
															break 'b43;
														} else {
															v284 = v238;
															break 'b43;
														}
													} else {
														v284 = v238;
														break 'b43;
													}
												}
											} else {
												v284 = v238;
												break 'b43;
											}
										}
										v285 = bic_r(v245, v108);
										v286 = any(&v285);
										if v286 {
											v382 = bsl_r(v285, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237, v238) = (v285, v382, v284);
											continue 'l30;
										} else {
											v241 = v284;
											break 'b37;
										}
									} else {
										v241 = v238;
										break 'b37;
									}
								} else {
									v241 = v238;
									break 'b37;
								}
							}
							if v110 {
								(((v126.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v241)[last(&v109)] as u32));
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
		} else {
			return ;
		}
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5101d474396755d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64, a6: u32, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v14 = fla((cx.fp as u64).wrapping_add(9984), 288);
	cpy(at((cx.fp as u64).wrapping_add(9984), iota(0), 288), [(a0 as u64); 16], &v0, 176);
	v16 = fla((cx.fp as u64).wrapping_add(10160), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(10160)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(10168), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(10168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(10176), 288);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(10176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(10184), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(10184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(9984).wrapping_add(208u64), iota(0), 288), [(a5 as u64); 16], &v0, 56);
	v26 = fla((cx.fp as u64).wrapping_add(10248), 288);
	{ let i = words1(iota(0)); stj_u32(v0, splat(a6 as u32), |j| (((cx.fp as u64).wrapping_add(10248)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(10252), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a7, |j| (((cx.fp as u64).wrapping_add(10252)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(10256), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a8, |j| (((cx.fp as u64).wrapping_add(10256)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(10260), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a9, |j| (((cx.fp as u64).wrapping_add(10260)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(10264), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a10, |j| (((cx.fp as u64).wrapping_add(10264)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(10268), 288);
	{ let i = words1(iota(0)); stj_u32(v0, a11, |j| (((cx.fp as u64).wrapping_add(10268)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(19456), 288);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(9984), &v0, 288);
	return ;
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i510c719eca7a24a0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v11: R<1>;
	let mut v49: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v129: R<1>;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u32;
	let mut v142: R<1>;
	let mut v147: u64;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v154: u64;
	let mut v158: R<1>;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v160: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: u32;
	v11 = k;
	v49 = 0u32;
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7680);
	v58 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v11, v64);
	v66 = bic_r(v11, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if ((v50 == 0u32)) {
				v72 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v57 as u64); 16], &v66, 176);
				v74 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v72);
				v76 = ne64(v74, splat64(0u64 as u64));
				v77 = and_r(v66, v76);
				v78 = any(&v77);
				if v78 {
					sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
					sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
					sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v67 {
				if ((0u32 < v52)) {
					v90 = 0u32;
					'l13: loop {
						'b18: {
							v96 = ((v90.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v97 = a4.wrapping_add(v96);
							v98 = a5.wrapping_add(v96);
							v103 = (((v97.wrapping_add((((32u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								'b19: {
									v114 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v115 = (v114 != 0u32);
									if v115 {
										v129 = splat(if v115 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v125 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v127 = bsl_r(v66, splat(if ((v125 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
										v129 = v127;
										break 'b19;
									}
								}
								v131 = bsl_r(v66, ceq_r(v129, R([vdupq_n_u32(0); 1])), splat(if v104 { u32::MAX } else { 0 }));
								v118 = v131;
								break 'b18;
							} else {
								v118 = splat(if v104 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v119 = v118;
							v120 = and_r(v66, v119);
							v121 = any(&v120);
							if v121 {
								v136 = v97.wrapping_add((((160u32.wrapping_add(v50) as u64)).wrapping_mul(4u64)));
								v137 = (((v136 as u64)) as *const u32).read_unaligned();
								(((v136 as u64)) as *mut u32).write_unaligned(v137.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v142 = bic_r(v66, v119);
							if v121 {
								v147 = a1.wrapping_add((((v90.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
								v150 = a2.wrapping_add(((v90.wrapping_mul(v56) as u64)));
								v151 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v57 as u64); 16], &v120, 176);
								v154 = (((v150.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
								if ((v154 != 0u64)) {
									v164 = (((v147.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
									v165 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v120, v151, splat(v164 as u32));
									v167 = lda_u32(add64(v165, splat64(320u64 as u64)), v120);
									v158 = v167;
									break 'b27;
								} else {
									if v121 {
										v171 = (((v147.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
										v172 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v120, v151, splat(v171 as u32));
										v174 = lda_u32(add64(v172, splat64(452u64 as u64)), v120);
										v158 = v174;
										break 'b27;
									} else {
										v158 = splat(v49 as u32);
										break 'b27;
									}
								}
							} else {
								v158 = splat(v49 as u32);
								break 'b27;
							}
						}
						v160 = (words1(bsl_r(v142, splat(0u32 as u32), v158))[first(&v66) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v66, v97, a3, v160);
						if v67 {
							v177 = v90.wrapping_add(1u32);
							if v67 {
								if ((v177 < v52)) {
									v90 = v177;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v66, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5111c763bc3c6c2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(115200);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v111 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v65, v68, true);
				v113 = fla((cx.fp as u64).wrapping_add(118272), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(118272), &v98, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v98, 216);
				v116 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(101376), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(101376), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v131 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(98304), 64);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, splat64(v132 as u64), v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(124416), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(124416), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					i3a7c31292a877f76(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v148, v110, v116, v129, splat64(v128 as u64), v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33808), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(100352), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(100352)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(100360), 16);
					v172 = fla((cx.fp as u64).wrapping_add(98328), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(100360)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(100364), 16);
					v176 = fla((cx.fp as u64).wrapping_add(98348), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(100364)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(100864), 16);
					cpyb((cx.fp as u64).wrapping_add(100864), (cx.fp as u64).wrapping_add(100352), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44800), 16);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(100864), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = i41b705c0433e444b(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(45312), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(114176), 216);
			cpyb((cx.fp as u64).wrapping_add(45312), (cx.fp as u64).wrapping_add(114176), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(52224), 216);
			ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(52224), (cx.fp as u64).wrapping_add(114176), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(38144)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(68352), 480);
				ib0851de5895bdd81(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110, splat64(v128 as u64));
				v221 = fla((cx.fp as u64).wrapping_add(135680), 480);
				cpyb((cx.fp as u64).wrapping_add(68352), (cx.fp as u64).wrapping_add(135680), &v213, 480);
				v223 = fla((cx.fp as u64).wrapping_add(59136), 288);
				i86775b1721c6df19(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v129, v219, splat64(v128 as u64));
				v225 = fla((cx.fp as u64).wrapping_add(126464), 288);
				cpyb((cx.fp as u64).wrapping_add(59136), (cx.fp as u64).wrapping_add(126464), &v213, 288);
				v227 = fla((cx.fp as u64).wrapping_add(83712), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(83712), (cx.fp as u64).wrapping_add(114176), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(90624), 216);
				ia154aa1f877f39f0(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(90624), (cx.fp as u64).wrapping_add(114176), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(98304), (cx.fp as u64).wrapping_add(33792), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = ibff5435b9ec7de16(Cx { fp: cx.fp.wrapping_add(98304), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5144a709cc0a4975(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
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
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v23 = (cx.fp as u64).wrapping_add(19968);
			icd497796896c8c85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v23 as u64); 16], &v0, 368);
			v28 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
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
								v49 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v18, v33);
								v50 = fla((cx.fp as u64).wrapping_add(39168), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, a0, v49);
								v52 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v45, 80);
								v54 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v45, v50, v33, splat(2u32 as u32));
								v55 = eq64(v54, a3);
								v56 = v55;
								v57 = and_r(v45, v56);
								v58 = any(&v57);
								if v58 {
									v61 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, a0, v61);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v57, 80);
									v64 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v57, v50, v33, splat(3u32 as u32));
									v66 = bsl_r(v57, eq64(v64, a4), v55);
									v69 = v66;
									break 'b12;
								} else {
									v69 = v55;
									break 'b12;
								}
							}
							'b15: {
								v70 = v69;
								v71 = and_r(v45, v70);
								v72 = any(&v71);
								if v72 {
									v74 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v71, 80);
									v77 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v71, v50, v33, splat(4u32 as u32));
									v79 = bsl_r(v71, eq64(v77, a5), v69);
									v82 = v79;
									break 'b15;
								} else {
									v82 = v69;
									break 'b15;
								}
							}
							'b18: {
								v83 = v82;
								v84 = and_r(v45, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v18, v33);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v50, v33, splat(5u32 as u32));
									v92 = bsl_r(v84, (lo::<1, 2>(v90)), v34);
									v93 = orr_r(v35, v84);
									(v96, v97) = (v93, v92);
									break 'b18;
								} else {
									(v96, v97) = (v35, v34);
									break 'b18;
								}
							}
							v98 = bic_r(v45, v96);
							v99 = any(&v98);
							if v99 {
								v101 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v98, v22);
								v102 = bsl_r(v98, v101, v33);
								(v32, v33, v34, v35) = (v98, v102, v97, v96);
								continue 'l4;
							} else {
								(v38, v39) = (v96, v97);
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

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51467cab82ad1503(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i514c06a090089f5e(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v18 = (cx.fp as u64).wrapping_add(19968);
			icd497796896c8c85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 16], &v0, 368);
			v23 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v13, v28);
							v39 = fla((cx.fp as u64).wrapping_add(39168), 80);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v38);
							v41 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v34, 80);
							v43 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, v39, v28, splat(2u32 as u32));
							v44 = eq64(v43, splat64(a3 as u64));
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = any(&v46);
							if v47 {
								v50 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v13, v28);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v50);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v46, 80);
								v53 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, v39, v28, splat(3u32 as u32));
								v55 = bsl_r(v46, eq64(v53, splat64(a4 as u64)), v44);
								v58 = v55;
								break 'b11;
							} else {
								v58 = v44;
								break 'b11;
							}
						}
						v59 = v58;
						v60 = and_r(v34, v59);
						v62 = bsl_r(v60, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v64 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v65 = bsl_r(v34, v64, v28);
							(v27, v28, v29) = (v34, v65, v62);
							continue 'l4;
						} else {
							v25 = v62;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i517ffc871917c706(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51bb240535e77173(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i91d9f29e655dc068(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v1, v2, v3, v4, v40);
	return;
}

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51e1e6f411d53846(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: R<1>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = i41f398202c9723e9(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			if v16 {
				v20 = i9d4dd99146856f4d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
				v21 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v20.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v18 = v21;
				break 'b3;
			} else {
				v18 = splat(if v16 { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v18;
}

/// `phase_scan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i51ff74a96b5baf8e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 15] as u64);
	v19 = (words1(v15)[first(&v2) & 15] as u32);
	v20 = (words1(v17)[first(&v2) & 15] as u32);
	v21 = i2471d1de38ae689c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 15] as u64);
	v27 = (words1(v24)[first(&v2) & 15] as u32);
	v28 = (words1(v25)[first(&v2) & 15] as u32);
	v29 = i2471d1de38ae689c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 1]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 1]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i522af1cc5d1e9e2c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i523fbc6dd85233b7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v77: R<2>;
	let mut v80: R<1>;
	let mut v84: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v109: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v181: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v138: bool;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v190: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v133: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v210: u32;
	let mut v211: R<2>;
	let mut v215: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v333: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v176: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v228: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v357: bool;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v274: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v261: R<1>;
	let mut v282: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v300: R<1>;
	let mut v305: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	v6 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v28 = (l64(a0)[first(&v6) & 15] as u64);
	v30 = eq64(a0, splat64(v28 as u64));
	v31 = bic_r(v6, v30);
	v32 = (l64(a1)[first(&v6) & 15] as u64);
	v34 = eq64(a1, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = orr_r(v31, v35);
	v37 = any(&v36);
	if v37 {
		'b6: {
			v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
			v41 = a1;
			v43 = sub64(v41, v40);
			v45 = lo::<1, 2>(({ let w0 = l64(v43); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
			v46 = add_r(v45, splat(40u32 as u32));
			v50 = lda_u32(add64(v40, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v51 = add_r(v45, splat(56u32 as u32));
			v55 = lda_u32(add64(v40, cat_w(add_r(v51, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v56 = add64(a0, splat64(340u64 as u64));
			v59 = cat_w(and_r(v46, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v62 = lda_u32(add64(v40, cat_w(v46, R([vdupq_n_u32(0); 1]))), v6);
			sta_u32(v56, v6, (lo::<1, 2>(add64(v59, mul64(sx64(v62), splat64((4i64 as i64) as u64))))));
			v69 = cne_r(v55, splat(0u32 as u32));
			v70 = and_r(v6, v69);
			v71 = any(&v70);
			if v71 {
				v77 = cat_w(and_r(v51, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v80 = lda_u32(add64(v40, cat_w(v51, R([vdupq_n_u32(0); 1]))), v70);
				v84 = lo::<1, 2>(add64(v77, mul64(sx64(v80), splat64((8i64 as i64) as u64))));
				(v107, v108) = (v70, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v109 = any(&v107);
						if v109 {
							'b16: {
								v111 = clt_r(v108, v55);
								v112 = v111;
								v113 = and_r(v107, v112);
								v114 = any(&v113);
								if v114 {
									v121 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v108)), R([vdupq_n_u32(0); 1]))), v113);
									v122 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v113, a0, 0u32);
									v124 = bsl_r(v113, lt64s(v121, v122), v111);
									v127 = v124;
									break 'b16;
								} else {
									v127 = v111;
									break 'b16;
								}
							}
							v128 = v127;
							v129 = and_r(v107, v128);
							v130 = any(&v129);
							if v130 {
								v133 = bsl_r(v129, add_r(v108, splat(1u32 as u32)), v108);
								(v107, v108) = (v129, v133);
								continue 'l5;
							} else {
								(v136, v137) = (v70, v108);
								break 'b13;
							}
						} else {
							(v136, v137) = (v70, v108);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v138 = any(&v136);
							if v138 {
								'b32: {
									v154 = clt_r(v137, v55);
									v155 = v154;
									v156 = and_r(v136, v155);
									v157 = any(&v156);
									if v157 {
										v164 = lda_u64(add64(v40, cat_w(add_r(v84, mul_r(splat(8u32 as u32), v137)), R([vdupq_n_u32(0); 1]))), v156);
										v165 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v156, a0, 0u32);
										v167 = bsl_r(v156, eq64(v164, v165), v154);
										v170 = v167;
										break 'b32;
									} else {
										v170 = v154;
										break 'b32;
									}
								}
								v171 = v170;
								v172 = and_r(v136, v171);
								v173 = any(&v172);
								if v173 {
									v176 = bsl_r(v172, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137) = (v172, v176);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v141 = cgt_r(v108, splat(0u32 as u32));
						v142 = bic_r(v70, v141);
						v146 = bsl_r(v70, mul_r(bsl_r(v142, splat(0u32 as u32), sub_r(v108, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
						v147 = mul_r(v137, splat(64u32 as u32));
						v149 = clt_r(v147, v50);
						v150 = bic_r(v70, v149);
						v152 = bsl_r(v70, bsl_r(v150, v50, v147), v50);
						(v87, v88) = (v152, v146);
						break 'b6;
					}
				}
			} else {
				(v87, v88) = (v50, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v90 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
			v91 = add_r(v45, splat(72u32 as u32));
			v95 = lda_u32(add64(v40, cat_w(add_r(v91, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
			v96 = cne_r(v95, splat(0u32 as u32));
			v97 = v96;
			v98 = and_r(v6, v97);
			v99 = add64(a0, splat64(304u64 as u64));
			v100 = lda_u32(v99, v98);
			v103 = and_r(v96, cge_r(v100, v90));
			v104 = and_r(v6, v103);
			v105 = any(&v104);
			if v105 {
				(v185, v186, v187) = (v104, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v188 = any(&v185);
						if v188 {
							v205 = clt_r(v186, v90);
							v206 = and_r(v185, v205);
							v207 = any(&v206);
							if v207 {
								v210 = (words1(v186)[first(&v206) & 15] as u32);
								v211 = i0a775f564e9080ec(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v206, a0, v210);
								v215 = bsl_w(v206, mul64(eor_r(v187, v211), splat64(15485907386658061715u64 as u64)), v187);
								if v207 {
									v219 = bsl_r(v206, add_r(v186, splat(1u32 as u32)), v186);
									(v185, v186, v187) = (v206, v219, v215);
									continue 'l14;
								} else {
									v190 = v215;
									break 'b30;
								}
							} else {
								v190 = v187;
								break 'b30;
							}
						} else {
							v190 = v187;
							break 'b30;
						}
					}
					v193 = cat_w(and_r(v91, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
					v196 = lda_u32(add64(v40, cat_w(v91, R([vdupq_n_u32(0); 1]))), v104);
					v200 = lo::<1, 2>(add64(v193, mul64(sx64(v196), splat64((1i64 as i64) as u64))));
					v202 = lo::<1, 2>(shr64(v190, (56u64 as u32) % 64));
					(v222, v223, v224, v225) = (v104, v88, v87, v9);
					'l35: loop {
						'b47: {
							v226 = any(&v222);
							if v226 {
								v231 = clt_r(v223, v87);
								v232 = and_r(v222, v231);
								v233 = any(&v232);
								if v233 {
									'b57: {
										v239 = lda_u8(add64(v40, cat_w(add_r(v200, v223), R([vdupq_n_u32(0); 1]))), v232);
										v241 = ceq_r(v239, v202);
										v242 = v241;
										v243 = and_r(v232, v242);
										v244 = any(&v243);
										if v244 {
											v247 = ic92821694f49f128(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v243, a0, v223, v90);
											v249 = bsl_r(v243, ceq_r(v247, splat((0i64 as i32) as u32)), v241);
											v252 = v249;
											break 'b57;
										} else {
											v252 = v241;
											break 'b57;
										}
									}
									v253 = v252;
									v254 = and_r(v232, v253);
									v255 = bsl_r(v254, v223, v224);
									v256 = orr_r(v225, v254);
									v257 = bic_r(v232, v256);
									v258 = any(&v257);
									if v258 {
										v261 = bsl_r(v257, add_r(v223, splat(1u32 as u32)), v223);
										(v222, v223, v224, v225) = (v257, v261, v255, v256);
										continue 'l35;
									} else {
										v228 = v255;
										break 'b47;
									}
								} else {
									v228 = v224;
									break 'b47;
								}
							} else {
								v228 = v224;
								break 'b47;
							}
						}
						if v105 {
							'b64: {
								v265 = clt_r(v228, v87);
								v266 = and_r(v104, v265);
								v267 = any(&v266);
								if v267 {
									v270 = add_r(v228, splat(1u32 as u32));
									v271 = bsl_r(v266, v270, v228);
									(v280, v281) = (v266, v271);
									'l63: loop {
										'b71: {
											v282 = any(&v280);
											if v282 {
												v284 = clt_r(v281, v87);
												v285 = v284;
												v286 = and_r(v280, v285);
												v290 = lda_u8(add64(v40, cat_w(add_r(v200, v281), R([vdupq_n_u32(0); 1]))), v286);
												v294 = and_r(v284, ceq_r(v290, v202));
												v295 = and_r(v280, v294);
												v296 = any(&v295);
												if v296 {
													v300 = bsl_r(v295, add_r(v281, splat(1u32 as u32)), v281);
													(v280, v281) = (v295, v300);
													continue 'l63;
												} else {
													(v303, v304) = (v266, v281);
													break 'b71;
												}
											} else {
												(v303, v304) = (v266, v281);
												break 'b71;
											}
										}
										'l71: loop {
											v305 = any(&v303);
											if v305 {
												'b76: {
													v307 = cgt_r(v304, v270);
													v308 = v307;
													v309 = and_r(v303, v308);
													v310 = any(&v309);
													if v310 {
														v314 = ic92821694f49f128(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v309, a0, sub_r(v304, splat(1u32 as u32)), v90);
														v316 = bsl_r(v309, cne_r(v314, splat((0i64 as i32) as u32)), v307);
														v319 = v316;
														break 'b76;
													} else {
														v319 = v307;
														break 'b76;
													}
												}
												v320 = v319;
												v321 = and_r(v303, v320);
												v322 = any(&v321);
												if v322 {
													v325 = bsl_r(v321, sub_r(v304, splat(1u32 as u32)), v304);
													(v303, v304) = (v321, v325);
													continue 'l71;
												} else {
													v274 = v304;
													break 'b64;
												}
											} else {
												v274 = v304;
												break 'b64;
											}
										}
									}
								} else {
									v274 = v228;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v104, v228);
							sta_u32(add64(a0, splat64(332u64 as u64)), v104, v274);
							v181 = v104;
							break 'b15;
						} else {
							v181 = v9;
							break 'b15;
						}
					}
				}
			} else {
				v181 = v9;
				break 'b15;
			}
		}
		v182 = bic_r(v6, v181);
		v183 = any(&v182);
		if v183 {
			(v330, v331, v332) = (v182, v88, v87);
			'l31: loop {
				'b44: {
					v333 = any(&v330);
					if v333 {
						v336 = clt_r(v331, v332);
						v337 = and_r(v330, v336);
						v338 = any(&v337);
						if v338 {
							v342 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v332).0[r], vdupq_n_s32(-1))));
							v343 = lda_u32(v99, v337);
							v344 = ic92821694f49f128(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v337, a0, v342, v343);
							v346 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v344.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v347 = and_r(v337, v346);
							v348 = bic_r(v337, v346);
							v350 = bsl_r(v347, add_r(v342, splat(1u32 as u32)), v331);
							v351 = bsl_r(v348, v342, v332);
							v352 = bic_r(v337, v181);
							(v330, v331, v332) = (v352, v350, v351);
							continue 'l31;
						} else {
							(v355, v356) = (v182, v331);
							break 'b44;
						}
					} else {
						(v355, v356) = (v182, v331);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v357 = any(&v355);
						if v357 {
							'b60: {
								v364 = clt_r(v356, v50);
								v365 = v364;
								v366 = and_r(v355, v365);
								v367 = any(&v366);
								if v367 {
									v370 = lda_u32(v99, v366);
									v371 = ic92821694f49f128(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v366, a0, v356, v370);
									v373 = bsl_r(v366, ceq_r(v371, splat((0i64 as i32) as u32)), v364);
									v376 = v373;
									break 'b60;
								} else {
									v376 = v364;
									break 'b60;
								}
							}
							v377 = v376;
							v378 = and_r(v355, v377);
							v379 = any(&v378);
							if v379 {
								v382 = bsl_r(v378, add_r(v356, splat(1u32 as u32)), v356);
								v383 = bic_r(v378, v181);
								(v355, v356) = (v383, v382);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v182, v331);
					sta_u32(add64(a0, splat64(332u64 as u64)), v182, v356);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i3c603ba63e660e74(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v28, v32);
		return ;
	}
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52edb60c1ad7c5b5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: i64;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	'b5: {
		v0 = k;
		v7 = 0i64;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i3a2997579b71d529(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = idc4ac395934e7802(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i355547e97ff9aaaa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53081c6abef515d2(cx: Cx) {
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
	i363b9c59c8e6e77d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i530ae8f134d9c236(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = ((a2 as i64)).wrapping_sub(v13);
			v26 = bsl_r(v18, splat(((v22.checked_div(((a4 as i64))).unwrap_or(0) as i32)) as u32), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words1(v29)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v0)] as u32));
	return ;
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5326dccb8bb49240(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `clif_f17_side`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5336a9def41778d0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v64: u32;
	let mut v65: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	v1 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v13 = 0u32;
	v18 = (((a1.wrapping_add((((24u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = v18.wrapping_add(8u32.wrapping_mul(a3));
	v21 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 0u32, 4u32);
	v22 = (v21 as u32);
	v23 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v20, 4u32, 4u32);
	v24 = (v23 as u32);
	v26 = 4u32.wrapping_mul(a4.checked_div(1024u32).unwrap_or(0));
	v27 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26, 4u32);
	v28 = (v27 as u32);
	v30 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, v22, v26.wrapping_add(4u32), 4u32);
	v31 = (v30 as u32);
	(v33, v34, v35) = (v1, splat(v28 as u32), splat(v31 as u32));
	'l1: loop {
		'b6: {
			v36 = any(&v33);
			if v36 {
				v44 = clt_r(v34, v35);
				v45 = and_r(v33, v44);
				v46 = any(&v45);
				if v46 {
					v50 = R(core::array::from_fn(|r| vshlq_u32(add_r(v34, v35).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32)))));
					v52 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v45, a0, v24, mul_r(splat(8u32 as u32), v50), 4u32);
					v55 = clt_r((lo::<1, 2>(v52)), splat(a4 as u32));
					v56 = and_r(v45, v55);
					v57 = bic_r(v45, v55);
					v59 = bsl_r(v56, add_r(v50, splat(1u32 as u32)), v34);
					v60 = bsl_r(v57, v50, v35);
					(v33, v34, v35) = (v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v38 = clt_r(v34, splat(v31 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v64 = (words1(mul_r(splat(8u32 as u32), v34))[first(&v40) & 15] as u32);
				v65 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v40, a0, v24, v64, 4u32);
				v68 = bsl_r(v40, splat(if ((((v65 as u32)) == a4)) { u32::MAX } else { 0 }), v38);
				v71 = v68;
				break 'b9;
			} else {
				v71 = v38;
				break 'b9;
			}
		}
		'b12: {
			v72 = v71;
			v73 = and_r(v1, v72);
			v74 = any(&v73);
			if v74 {
				v78 = (words1(add_r(mul_r(splat(8u32 as u32), v34), splat(4u32 as u32)))[first(&v73) & 15] as u32);
				v79 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v73, a0, v24, v78, 4u32);
				v80 = (v79 as u32);
				(v83, v84) = (v73, v80);
				break 'b12;
			} else {
				(v83, v84) = (v11, v13);
				break 'b12;
			}
		}
		v85 = bic_r(v1, v83);
		return bsl_r(v85, splat(0u32 as u32), splat(v84 as u32));
	}
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535e3c5621f12d89(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = if98da034b24eb4b1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53fd271cf14f7baf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = and_r(a3, splat(if ((v9 == 0u32)) { u32::MAX } else { 0 }));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = i9f78d63eec066afc(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v15, a0, add_r(splat(v11 as u32), a2), 0u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v23);
}

/// `cache_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5441e29ef1e10a95(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<1>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i859a99323afa6342(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i45a43acad4dae4cf(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i544d99b02cb81c96(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i99aca7b6b107de9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

