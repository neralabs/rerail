//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn i248a0774545d4ca2(cx: Cx) {
	let mut v6: R<2>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v65: u32;
	let mut v70: u32;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v138: R<2>;
	let mut v135: u32;
	let mut v136: bool;
	let mut v129: u32;
	let mut v130: bool;
	let mut v139: bool;
	let mut v147: R<2>;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v165: R<4>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v155: u32;
	let mut v149: i32;
	let mut v151: R<2>;
	let mut v179: R<4>;
	let mut v183: R<4>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<4>;
	let mut v205: R<4>;
	let mut v206: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: bool;
	let mut v222: u32;
	let mut v229: u32;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: u32;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v271: u32;
	let mut v278: u32;
	let mut v273: u32;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v279: u32;
	let mut v280: u32;
	let mut v247: bool;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v249: R<2>;
	let mut v320: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v324: u32;
	let mut v325: u32;
	let mut v330: R<4>;
	let mut v331: u64;
	let mut v332: R<4>;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v294: bool;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v250: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v296: R<2>;
	let mut v268: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v297: u32;
	let mut v315: R<2>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 2]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v50 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v56 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v60 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 >= v60)) {
				return;
			} else {
				v65 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v70 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 >= v70)) {
					return;
				} else {
					v74 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v79 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v74 >= v79)) {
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
	v84 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v85 = iota(cx.lid0);
	v86 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v87 = (cx.fp as u64 + 16896);
	v88 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v90 = (cx.fp as u64 + 66048);
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v88 as u64) as *mut u8, 176); }
	{ let f = [(v88 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v87 as u64) as *mut u8, 176); }
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v84);
	if ((v93 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v93);
			v101 = v8.wrapping_add((((v93.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v104 = v9.wrapping_add(((v93.wrapping_mul(v52) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = v11.wrapping_add(v110);
			v112 = v12.wrapping_add(v110);
			v113 = v84.wrapping_sub(v97);
			v115 = ceq_r(v85, splat(0u32 as u32));
			v116 = any(&v115);
			if v116 {
				'b17: {
					v118 = v40.wrapping_add(0u64);
					v123 = (((v111.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v124 = (v113 >= v123);
					if v124 {
						v138 = splat(if v124 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v135 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v136 = (v135 != 0u32);
							if v136 {
								v147 = splat(if v136 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v143 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v115, splat(if ((v143 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
								v147 = v145;
								break 'b24;
							}
						}
						v149 = (words2(and_r(v147, splat(1)))[first(&v115)] as i32);
						v151 = bsl_r(v115, splat(if ((v149 != 0)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
						v138 = v151;
						break 'b17;
					}
				}
				'b27: {
					v139 = (words2(v138)[first(&v115)] != 0);
					if v139 {
						v155 = 1u32;
						break 'b27;
					} else {
						v155 = 0u32;
						break 'b27;
					}
				}
				(((v118 as u64)) as *mut u32).write_unaligned(v155);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v129 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v130 = (v129 != 0u32);
		if v130 {
			return;
		} else {
			'b28: {
				v159 = fla(cx.fp as u64 + 29184, 216);
				v160 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v101, v104, false);
				v162 = fla(cx.fp as u64 + 69120, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 69120), iota(0), 216), &v6, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v6, 216);
				v165 = fla(cx.fp as u64 + 43008, 64);
				v166 = v101.wrapping_add(4u64);
				v167 = (((v166 as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v167);
				v169 = fla(cx.fp as u64 + 29396, 216);
				v170 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v171 = (((cx.fp as u64 + 29396).wrapping_add(first(&v6) as u64 * 216)) as *const u32).read_unaligned();
				v172 = fla(cx.fp as u64 + 45056, 64);
				v174 = splat(if ((v168 == v168)) { u32::MAX } else { 0 });
				v175 = bic_r(v6, v174);
				v176 = any(&v175);
				if v176 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, splat64(v168 as u64), splat(v171 as u32));
					v179 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					i985309f64880d564(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v168, v171);
					v183 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v6, 64);
			v187 = (((v166 as u64)) as *const u32).read_unaligned();
			v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v87, v187);
			(v190, v191, v192) = (0u32, 0u32, 0u32);
			'l29: loop {
				'b32: {
					v195 = add_r(splat(v113.wrapping_mul(64u32).wrapping_add(v190) as u32), v85);
					v197 = clt_r(add_r(splat(v190 as u32), v85), splat(64u32 as u32));
					v198 = v197;
					v199 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
					v202 = and_r(v197, clt_r(v195, v199));
					v203 = bic_r(v6, v202);
					v204 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
					v205 = fla(cx.fp as u64 + 43032, 64);
					v206 = ld_u32(((cx.fp as u64 + 43032)) as *const u8, iota(0), 64);
					v211 = lda_u32(add64(v204, cat_w(add_r(v206, mul_r(splat(4u32 as u32), v195)), R([vdupq_n_u32(0); 2]))), v202);
					v212 = bsl_r(v203, splat((0i64 as i32) as u32), v211);
					v214 = cne_r(v212, splat((0i64 as i32) as u32));
					v215 = bic_r(v6, v214);
					v216 = bsl_r(v215, splat(0u32 as u32), splat(1u32 as u32));
					v217 = and_r(v85, splat(7));
					v218 = R(core::array::from_fn(|r| vshlq_u32(v85.0[r], vdupq_n_s32(-3))));
					v219 = v86.checked_div(8u32).unwrap_or(0);
					v220 = (v219 <= 1u32);
					if v220 {
						v222 = { let v = words2(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v229 = v222;
						break 'b32;
					} else {
						'b37: {
							v224 = { let v = words2(v216); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v226 = ceq_r(v217, splat(0u32 as u32));
							v227 = any(&v226);
							if v227 {
								{ let i = words2(v218); stj_u32(v226, splat(v224 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v244, v245, v246) = (v6, v217, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v247 = any(&v244);
								if v247 {
									v254 = clt_r(v245, splat(v219 as u32));
									v255 = and_r(v244, v254);
									v256 = any(&v255);
									if v256 {
										v262 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v255, v245), 4);
										v264 = bsl_r(v255, add_r(v246, v262), v246);
										if v256 {
											v268 = bsl_r(v255, add_r(v245, splat(8u32 as u32)), v245);
											(v244, v245, v246) = (v255, v268, v264);
											continue 'l41;
										} else {
											v249 = v264;
											break 'b52;
										}
									} else {
										v249 = v246;
										break 'b52;
									}
								} else {
									v249 = v246;
									break 'b52;
								}
							}
							v250 = { let v = words2(v249); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v229 = v250;
							break 'b32;
						}
					}
				}
				'b38: {
					v230 = v191.wrapping_add(v229);
					v232 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v233 = bic_r(v6, v232);
					v234 = bsl_r(v233, splat(0u32 as u32), splat(1u32 as u32));
					if v220 {
						v271 = { let v = words2(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v278 = v271;
						break 'b38;
					} else {
						'b44: {
							v273 = { let v = words2(v234); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v275 = ceq_r(v217, splat(0u32 as u32));
							v276 = any(&v275);
							if v276 {
								{ let i = words2(v218); stj_u32(v275, splat(v273 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v291, v292, v293) = (v6, v217, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v294 = any(&v291);
								if v294 {
									v301 = clt_r(v292, splat(v219 as u32));
									v302 = and_r(v291, v301);
									v303 = any(&v302);
									if v303 {
										v309 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v302, v292), 4);
										v311 = bsl_r(v302, add_r(v293, v309), v293);
										if v303 {
											v315 = bsl_r(v302, add_r(v292, splat(8u32 as u32)), v292);
											(v291, v292, v293) = (v302, v315, v311);
											continue 'l49;
										} else {
											v296 = v311;
											break 'b59;
										}
									} else {
										v296 = v293;
										break 'b59;
									}
								} else {
									v296 = v293;
									break 'b59;
								}
							}
							v297 = { let v = words2(v296); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v278 = v297;
							break 'b38;
						}
					}
				}
				v279 = v192.wrapping_add(v278);
				v280 = v190.wrapping_add(v86);
				if ((v280 < 64u32)) {
					(v190, v191, v192) = (v280, v230, v279);
					continue 'l29;
				} else {
					if v116 {
						v320 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v321 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v322 = fla(cx.fp as u64 + 43036, 64);
						v323 = ld_u32(((cx.fp as u64 + 43036)) as *const u8, iota(0), 64);
						v324 = (((cx.fp as u64 + 43036).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						v325 = 4u32.wrapping_mul(v113);
						(((v321.wrapping_add(((v324.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v230);
						v330 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v331 = (((cx.fp as u64 + 43008).wrapping_add(first(&v115) as u64 * 64)) as *const u64).read_unaligned();
						v332 = fla(cx.fp as u64 + 43040, 64);
						v333 = ld_u32(((cx.fp as u64 + 43040)) as *const u8, iota(0), 64);
						v334 = (((cx.fp as u64 + 43040).wrapping_add(first(&v115) as u64 * 64)) as *const u32).read_unaligned();
						(((v331.wrapping_add(((v334.wrapping_add(v325) as u64))) as u64)) as *mut u32).write_unaligned(v279);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `anti_rows_clear_items_n`, called.
pub(super) unsafe fn i2497cebae41db9e4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `row_blob`, called.
pub(super) unsafe fn i24a14b49a034fe97(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v20: bool;
	let mut v24: u32;
	let mut v22: R<2>;
	v0 = k;
	v12 = 0u32;
	'l1: loop {
		'b6: {
			v13 = fla(cx.fp as u64 + 6912, 32);
			v15 = ((v12 as u64)).wrapping_mul(8u64);
			v16 = add64(v13, splat64(v15 as u64));
			v18 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a2 as u64), a3, splat(a4.wrapping_add(v12) as u32));
			{ let i = words2(iota(0)); stj_u64(v0, v18, |j| (((cx.fp as u64 + 6912).wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
			v20 = any(&v0);
			if v20 {
				v24 = v12.wrapping_add(1u32);
				if v20 {
					if ((v24 < 4u32)) {
						v12 = v24;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = i2ba83dc55036c5a7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, splat64(a0 as u64), splat(a1 as u32), v13, splat64(a5 as u64));
		return v22;
	}
}

/// `perm_span`, called.
pub(super) unsafe fn i24caeff77b0647e3(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v13: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v41: R<4>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ic911d1192308f8e3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words2(iota(0)); stj_u32(v29, (lo::<2, 4>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `k0_text`, called.
pub(super) unsafe fn i24cf5332ba61b2d3(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v21: R<4>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 2]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `stats_of`, called.
pub(super) unsafe fn i24d625fa75795bec(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v30: u64;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v60: R<2>;
	let mut v70: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: R<4>;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = fla(cx.fp as u64 + 7168, 288);
	v23 = add64(v22, splat64(40u64 as u64));
	v24 = fla(cx.fp as u64 + 16640, 248);
	i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
	v26 = fla(cx.fp as u64 + 51712, 248);
	cpy(at((cx.fp as u64 + 16640), iota(0), 248), at((cx.fp as u64 + 51712), iota(0), 248), &v4, 248);
	cpy(at((cx.fp as u64 + 7168).wrapping_add(40u64), iota(0), 288), at((cx.fp as u64 + 16640), iota(0), 248), &v4, 248);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v30 as u32)) as u32), |j| (((cx.fp as u64 + 7168)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 7172, 288);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v35 as u32)) as u32), |j| (((cx.fp as u64 + 7172)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 7176, 288);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v4, splat(((v40 as u32)) as u32), |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 7180, 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(v21 as u32), |j| (((cx.fp as u64 + 7180)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 7184, 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(6u32 as u32), |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 7188, 288);
	{ let i = words2(iota(0)); stj_u32(v4, splat(2u32 as u32), |j| (((cx.fp as u64 + 7188)).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = add64(v22, splat64(24u64 as u64));
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = add64(v51, splat64(v53 as u64));
			if ((v50 == 0u32)) {
				v60 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = ld_u32(((cx.fp as u64 + 7168).wrapping_add((v53 as u64))) as *const u8, iota(0), 288);
				v65 = add_r(add_r(v63, splat(40u32 as u32)), splat(0u32 as u32));
				v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, v65), 1);
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u32(v4, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v70, splat(1024u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-10)))), |j| (((cx.fp as u64 + 7168).wrapping_add(24u64).wrapping_add((v53 as u64))).wrapping_add(i[j] as u64 * 288)) as *mut u8); }
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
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
		v57 = fla(cx.fp as u64 + 25088, 288);
		cpy(at((cx.fp as u64 + 25088), iota(0), 288), at((cx.fp as u64 + 7168), iota(0), 288), &v4, 288);
		return ;
	}
}

/// `sk_label_slot`, called.
pub(super) unsafe fn i25043b7f8aa4ed06(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `sort_items`, called.
pub(super) unsafe fn i2536f954aa1b828e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v15: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v18 = (l64(a0)[first(&v8)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v8, v20);
		v22 = (l64(a1)[first(&v8)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v8, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i427b101a67f7d078(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
				v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
				v32 = and_r(v8, v31);
				v33 = any(&v32);
				if v33 {
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
					(v43, v44) = (v32, 0u32);
					break 'b6;
				} else {
					(v43, v44) = (v12, v15);
					break 'b6;
				}
			}
			v45 = bic_r(v8, v43);
			v46 = any(&v45);
			if v46 {
				v48 = lda_u64(a1, v45);
				sta_u32(add64(v48, splat64(8u64 as u64)), v45, splat(0u32 as u32));
				v51 = lda_u64(a1, v45);
				sta_u32(add64(v51, splat64(12u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v51, splat64(16u64 as u64)), v45, splat(0u32 as u32));
				v56 = lda_u64(a1, v45);
				sta_u32(add64(v56, splat64(24u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v56, splat64(28u64 as u64)), v45, splat(0u32 as u32));
				v61 = lda_u64(a1, v45);
				sta_u32(add64(v61, splat64(32u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v61, splat64(36u64 as u64)), v45, splat(0u32 as u32));
				v67 = lda_u32(add64(a0, splat64(212u64 as u64)), v45);
				v68 = bsl_r(v45, v67, splat(v44 as u32));
				v37 = v68;
				break 'b5;
			} else {
				v37 = splat(v44 as u32);
				break 'b5;
			}
		} else {
			v35 = i59adccc6d5db5772(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v18, v22, a2);
			v37 = splat(v35 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `wave_semi_count_items_inner`, called.
pub(super) unsafe fn i255783aa844f6a0c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_settled`, called.
pub(super) unsafe fn i2567b3c28247c5c0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v42: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = (l64(a0)[first(&v0)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = (l64(a1)[first(&v0)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v0, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = mul_r(splat(8u32 as u32), a2);
			v35 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v42 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v48 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
			v49 = ceq_r(v42, splat(4294967295u32 as u32));
			v50 = v49;
			v51 = bic_r(v0, v50);
			v55 = orr_r(v49, cne_r(R(core::array::from_fn(|r| vshlq_u32(v42.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
			v56 = and_r(v0, v55);
			v57 = bic_r(v0, v56);
			v58 = any(&v57);
			if v58 {
				'b8: {
					if ((a4 == 4u32)) {
						v67 = ceq_r(v48, splat(5u32 as u32));
						v69 = orr_r(v67, ceq_r(v48, splat(6u32 as u32)));
						v72 = and_r(orr_r(v69, ceq_r(v48, splat(7u32 as u32))), splat(1));
						v76 = v72;
						break 'b8;
					} else {
						'b13: {
							v74 = (a4 == 3u32);
							if v74 {
								v84 = bsl_r(v57, ceq_r(v48, splat(0u32 as u32)), splat(if v74 { u32::MAX } else { 0 }));
								v87 = v84;
								break 'b13;
							} else {
								v87 = splat(if v74 { u32::MAX } else { 0 });
								break 'b13;
							}
						}
						v88 = v87;
						v89 = and_r(v57, v88);
						v95 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v29, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v89);
						v98 = and_r(and_r(v87, ceq_r(v95, splat(0u32 as u32))), splat(1));
						v76 = v98;
						break 'b8;
					}
				}
				'b14: {
					v78 = cne_r(v76, R([vdupq_n_u32(0); 2]));
					v79 = and_r(v57, v78);
					v80 = bic_r(v57, v78);
					v81 = any(&v79);
					if v81 {
						v100 = and_r(v42, splat(7));
						v103 = v100;
						break 'b14;
					} else {
						v103 = splat(v13 as u32);
						break 'b14;
					}
				}
				v105 = bsl_r(v57, bsl_r(v80, splat(4294967295u32 as u32), v103), splat(4294967295u32 as u32));
				v62 = v105;
				break 'b5;
			} else {
				v62 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v60 = id2a45d9a53135441(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, v22, a2, a3, a4);
			v62 = v60;
			break 'b5;
		}
	}
	return v62;
}

/// `member_kill`, called.
pub(super) unsafe fn i2570bfb7a62f4f06(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v86: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	'b3: {
		v3 = k;
		v17 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v19 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		if ((!v17)) {
			v28 = (((v19.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v30 = i3d4217c1ccc96c88(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v3, v19, 0u32, add_r(splat(v28 as u32), a2), 1u32, 0u64);
			v32 = lo::<2, 4>(v30);
			v40 = v32;
			break 'b3;
		} else {
			'b6: {
				v34 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v3, v20, a2);
				v35 = ceq_r(v34, R([vdupq_n_u32(0); 2]));
				v36 = v35;
				v37 = bic_r(v3, v36);
				v38 = any(&v37);
				if v38 {
					v42 = i51b24a23e1d5330a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v37, v20, a2);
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
				ic6ad989d1c0e9108(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a0, v22, v20, a2, v24);
				v56 = fla(cx.fp as u64 + 52224, 368);
				cpy(at((cx.fp as u64 + 20224), iota(0), 368), at((cx.fp as u64 + 52224), iota(0), 368), &v50, 368);
				cpy(at((cx.fp as u64 + 8448), iota(0), 368), at((cx.fp as u64 + 20224), iota(0), 368), &v50, 368);
				v59 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, v53);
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
												v103 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, add64(v53, splat64(184u64 as u64)), v63, v82);
												v104 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v98, v20, a2, v82);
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
										v115 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v92, v53);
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

/// `phase_open`, called.
pub(super) unsafe fn i2578f472ba3d570d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v14: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v73: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v89: u64;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<4>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v167: R<4>;
	let mut v171: R<4>;
	let mut v159: R<4>;
	let mut v160: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v204: R<4>;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v241: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: u32;
	let mut v263: R<2>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v281: u64;
	let mut v284: u64;
	let mut v287: u64;
	let mut v292: u32;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v303: u32;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v325: u64;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v331: R<2>;
	let mut v333: R<2>;
	v14 = k;
	v39 = (l64(a0)[first(&v14)] as u64);
	v41 = eq64(a0, splat64(v39 as u64));
	v42 = bic_r(v14, v41);
	v43 = (l64(a1)[first(&v14)] as u64);
	v45 = eq64(a1, splat64(v43 as u64));
	v46 = bic_r(v14, v45);
	v47 = orr_r(v42, v46);
	v48 = (l64(a3)[first(&v14)] as u64);
	v50 = eq64(a3, splat64(v48 as u64));
	v51 = bic_r(v14, v50);
	v52 = orr_r(v47, v51);
	v53 = any(&v52);
	if v53 {
		v55 = add64(a0, splat64(184u64 as u64));
		v56 = lda_u64(v55, v14);
		v58 = lda_u32(add64(v56, splat64(0u64 as u64)), v14);
		v59 = lda_u64(a1, v14);
		v61 = lda_u32(add64(v59, splat64(0u64 as u64)), v14);
		v62 = lda_u64(a1, v14);
		v64 = lda_u32(add64(v62, splat64(4u64 as u64)), v14);
		v65 = sub_r(v61, v64);
		(v69, v70) = (v14, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v71 = any(&v69);
				if v71 {
					v115 = clt_r(v70, v58);
					v116 = and_r(v69, v115);
					v117 = any(&v116);
					if v117 {
						v120 = fla(cx.fp as u64 + 14080, 64);
						v123 = add64(v120, mul64(cat_w(v70, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v124 = lda_u64(v55, v116);
						v128 = lda_u8(add64(v124, cat_w(add_r(splat(32u32 as u32), v70), R([vdupq_n_u32(0); 2]))), v116);
						v131 = ceq_r(v128, splat(1u32 as u32));
						v132 = bic_r(v116, v131);
						sta_u32(v123, v116, bsl_r(v132, splat(65540u32 as u32), splat(8u32 as u32)));
						if v117 {
							v138 = bsl_r(v116, add_r(v70, splat(1u32 as u32)), v70);
							(v69, v70) = (v116, v138);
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
			v73 = (cx.fp as u64 + 16128);
			core::ptr::write_bytes((v73 as u64) as *mut u8, 0, 24);
			(((v73 as u64)) as *mut u32).write_unaligned(65540u32);
			v76 = (cx.fp as u64 + 16132);
			(((v76 as u64)) as *mut u32).write_unaligned(8u32);
			v78 = (cx.fp as u64 + 16136);
			(((v78 as u64)) as *mut u32).write_unaligned(4u32);
			v80 = (cx.fp as u64 + 16140);
			(((v80 as u64)) as *mut u32).write_unaligned(4u32);
			v82 = (cx.fp as u64 + 16144);
			(((v82 as u64)) as *mut u32).write_unaligned(4u32);
			v84 = (cx.fp as u64 + 16148);
			(((v84 as u64)) as *mut u32).write_unaligned(4u32);
			v86 = (cx.fp as u64 + 16896);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 8);
			(((v86 as u64)) as *mut u32).write_unaligned(65540u32);
			v89 = (cx.fp as u64 + 16900);
			(((v89 as u64)) as *mut u32).write_unaligned(4u32);
			v91 = fla(cx.fp as u64 + 14080, 64);
			v92 = lda_u64(v55, v14);
			v94 = lda_u8(add64(v92, splat64(48u64 as u64)), v14);
			v95 = v94;
			v96 = (words2(v58)[first(&v14)] as u32);
			v97 = (words2(v95)[first(&v14)] as u32);
			v98 = (words2(v64)[first(&v14)] as u32);
			v99 = ic25a4b9390e41349(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v91, v96, v97, v98);
			v100 = (words2(v61)[first(&v14)] as u32);
			v101 = id38714473ee148d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v73, 6u32, 0u32, v100);
			v102 = (words2(v65)[first(&v14)] as u32);
			v103 = id38714473ee148d6(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v86, 2u32, 0u32, v102);
			v104 = ceq_r(v99, splat(4294967295u32 as u32));
			v106 = orr_r(v104, ceq_r(v101, splat(4294967295u32 as u32)));
			v109 = orr_r(v106, ceq_r(v103, splat(4294967295u32 as u32)));
			v110 = and_r(v14, v109);
			v111 = bic_r(v14, v110);
			v112 = any(&v111);
			if v112 {
				'b17: {
					v141 = add64(a0, splat64(208u64 as u64));
					v142 = lda_u32(v141, v111);
					v144 = cne_r(v142, splat(4294967295u32 as u32));
					v145 = and_r(v111, v144);
					v146 = any(&v145);
					if v146 {
						'b18: {
							v149 = fla(cx.fp as u64 + 17920, 80);
							v150 = lda_u32(v141, v145);
							v151 = fla(cx.fp as u64 + 20480, 80);
							v152 = (l64(a0)[first(&v145)] as u64);
							v154 = eq64(a0, splat64(v152 as u64));
							v155 = bic_r(v145, v154);
							v156 = any(&v155);
							if v156 {
								i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, a0, v150);
								v167 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v145, 80);
								break 'b18;
							} else {
								i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, v152, v150);
								v171 = fla(cx.fp as u64 + 34816, 80);
								cpy(at((cx.fp as u64 + 20480), iota(0), 80), at((cx.fp as u64 + 34816), iota(0), 80), &v145, 80);
								break 'b18;
							}
						}
						cpy(at((cx.fp as u64 + 17920), iota(0), 80), at((cx.fp as u64 + 20480), iota(0), 80), &v145, 80);
						v175 = lda_u32(v141, v145);
						v176 = lda_u32(v141, v145);
						v177 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v145, a0, v176);
						v179 = lda_u64(add64(v177, splat64(336u64 as u64)), v145);
						v180 = lo::<2, 4>(v179);
						v181 = fla(cx.fp as u64 + 17968, 80);
						v182 = ld_u32(((cx.fp as u64 + 17968)) as *const u8, iota(0), 80);
						v183 = add_r(v99, splat(8u32 as u32));
						{ let i = words2(v183); stj_u32(v145, v182, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v187 = add_r(v99, splat(208u32 as u32));
						{ let i = words2(v187); stj_u32(v145, v175, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v191 = add_r(v99, splat(144u32 as u32));
						v193 = add64(splat64(a2 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
						{ let i = words2(v191); stj_u64(v145, cat_w(v180, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v196 = add_r(v99, splat(4u32 as u32));
						v198 = add64(splat64(a2 as u64), cat_w(v196, R([vdupq_n_u32(0); 2])));
						v199 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v145, v196), 1);
						{ let i = words2(v196); stj_u32(v145, orr_r(v199, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b21: {
					v159 = fla(cx.fp as u64 + 17920, 216);
					v160 = (l64(a0)[first(&v111)] as u64);
					v162 = eq64(a0, splat64(v160 as u64));
					v163 = bic_r(v111, v162);
					v164 = any(&v163);
					if v164 {
						ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, a0);
						v204 = fla(cx.fp as u64 + 41984, 216);
						cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v111, 216);
						break 'b21;
					} else {
						i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, v160);
						v208 = fla(cx.fp as u64 + 41984, 216);
						cpy(at((cx.fp as u64 + 17920), iota(0), 216), at((cx.fp as u64 + 41984), iota(0), 216), &v111, 216);
						break 'b21;
					}
				}
				'b24: {
					v211 = ld_u32(((cx.fp as u64 + 17920)) as *const u8, iota(0), 216);
					v212 = (((cx.fp as u64 + 17920).wrapping_add(first(&v111) as u64 * 216)) as *const u32).read_unaligned();
					v213 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v111, a2, a5, 1u32, v99, v212, true);
					v214 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
					v215 = v214;
					v216 = bic_r(v111, v215);
					v217 = any(&v216);
					if v217 {
						v219 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v216, a2, a5, 1u32, v101, 0u32, false);
						v221 = bsl_r(v216, ceq_r(v219, R([vdupq_n_u32(0); 2])), v214);
						v224 = v221;
						break 'b24;
					} else {
						v224 = v214;
						break 'b24;
					}
				}
				'b27: {
					v225 = v224;
					v226 = bic_r(v111, v225);
					v227 = any(&v226);
					if v227 {
						v229 = i3cbe8dfef1e2d0c8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v226, a2, a5, 1u32, v103, 0u32, false);
						v231 = bsl_r(v226, ceq_r(v229, R([vdupq_n_u32(0); 2])), v224);
						v234 = v231;
						break 'b27;
					} else {
						v234 = v224;
						break 'b27;
					}
				}
				v235 = v234;
				v236 = and_r(v111, v235);
				v237 = orr_r(v110, v236);
				v238 = bic_r(v111, v237);
				v239 = any(&v238);
				if v239 {
					'b32: {
						v241 = lda_u64(v55, v238);
						v243 = lda_u32(add64(v241, splat64(12u64 as u64)), v238);
						v244 = cne_r(v243, splat(0u32 as u32));
						v245 = ceq_r(v244, R([vdupq_n_u32(0); 2]));
						v246 = v245;
						v247 = and_r(v238, v246);
						v248 = any(&v247);
						if v248 {
							v251 = (words2(v64)[first(&v247)] as u32);
							v252 = i6428164e393e5891(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v247, a2, a5, 1u32, v99, v251);
							v254 = bsl_r(v247, ceq_r(v252, R([vdupq_n_u32(0); 2])), v245);
							v257 = v254;
							break 'b32;
						} else {
							v257 = v245;
							break 'b32;
						}
					}
					'b35: {
						v258 = v257;
						v259 = bic_r(v238, v258);
						v260 = any(&v259);
						if v260 {
							v262 = (words2(v65)[first(&v259)] as u32);
							v263 = i6428164e393e5891(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v259, a2, a5, 1u32, v103, v262);
							v265 = bsl_r(v259, ceq_r(v263, R([vdupq_n_u32(0); 2])), v257);
							v268 = v265;
							break 'b35;
						} else {
							v268 = v257;
							break 'b35;
						}
					}
					v269 = v268;
					v270 = and_r(v238, v269);
					v271 = orr_r(v237, v270);
					v272 = bic_r(v238, v271);
					v273 = any(&v272);
					if v273 {
						'b41: {
							(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
							(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
							(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
							v281 = a2.wrapping_add(336u64);
							(((v281 as u64)) as *mut u64).write_unaligned((l64(cat_w(v99, R([vdupq_n_u32(0); 2])))[last(&v272)] as u64));
							v284 = a2.wrapping_add(344u64);
							(((v284 as u64)) as *mut u64).write_unaligned((l64(cat_w(v101, R([vdupq_n_u32(0); 2])))[last(&v272)] as u64));
							v287 = a2.wrapping_add(352u64);
							(((v287 as u64)) as *mut u64).write_unaligned((l64(cat_w(v103, R([vdupq_n_u32(0); 2])))[last(&v272)] as u64));
							if v273 {
								v292 = 360u32;
								'l40: loop {
									(((a2.wrapping_add(((v292 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v273 {
										v303 = v292.wrapping_add(4u32);
										if v273 {
											if ((v303 < 432u32)) {
												v292 = v303;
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
						'b50: {
							v297 = v244;
							v298 = and_r(v272, v297);
							v299 = any(&v298);
							if v299 {
								v311 = (words2(v64)[first(&v298)] as u32);
								v312 = i769f3accf630580c(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v298, a0, a2, v311, a5);
								v314 = ceq_r(v312, splat(4294967295u32 as u32));
								v315 = and_r(v298, v314);
								v316 = orr_r(v271, v315);
								v317 = bic_r(v298, v316);
								v318 = any(&v317);
								if v318 {
									v325 = a2.wrapping_add(392u64);
									(((v325 as u64)) as *mut u64).write_unaligned((l64(cat_w(v312, R([vdupq_n_u32(0); 2])))[last(&v317)] as u64));
									v321 = v316;
									break 'b50;
								} else {
									v321 = v316;
									break 'b50;
								}
							} else {
								v321 = v271;
								break 'b50;
							}
						}
						v322 = bic_r(v272, v321);
						v323 = any(&v322);
						if v323 {
							v331 = lda_u32(add64(a3, splat64(32u64 as u64)), v322);
							v333 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v322, a5, a4, cat_w(v331, R([vdupq_n_u32(0); 2])));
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
	} else {
		i527e1f50d42a3c36(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v14, v39, v43, a2, v48, a4, a5);
		return ;
	}
}

/// `wv_owner`, called.
pub(super) unsafe fn i2598ec7b571f82f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `replaced_one`, called.
pub(super) unsafe fn i25a38fe42e60ec98(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<2>, a4: u32, a5: u32, a6: R<4>, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v93: R<4>;
	let mut v97: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v192: bool;
	let mut v188: R<2>;
	let mut v236: R<4>;
	let mut v240: R<4>;
	let mut v106: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v250: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v218: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v142: bool;
	let mut v138: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v291: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v300: R<4>;
	let mut v304: R<4>;
	let mut v382: bool;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v293: R<2>;
	let mut v170: R<2>;
	let mut v313: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v402: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v413: bool;
	let mut v409: R<2>;
	let mut v445: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v475: R<2>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v460: R<4>;
	let mut v344: bool;
	let mut v340: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v433: R<2>;
	let mut v434: R<4>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<4>;
	let mut v483: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v441: R<2>;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<4>;
	let mut v372: R<2>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 2]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 368);
											v79 = fla(cx.fp as u64 + 19456, 368);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												i036e3455a4efdb30(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 62976, 368);
												cpy(at((cx.fp as u64 + 19456), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v59, 368);
												break 'b26;
											} else {
												ic6ad989d1c0e9108(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 62976, 368);
												cpy(at((cx.fp as u64 + 19456), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v59, 368);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 368), at((cx.fp as u64 + 19456), iota(0), 368), &v59, 368);
										v101 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = i865569fdf95c153a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 2])))), v144, splat((-1i64 as i32) as u32));
																			i148855b411981120(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a2, a3, v191);
												i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 2])))), v194, splat((1i64 as i32) as u32));
									i148855b411981120(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 368);
								v222 = fla(cx.fp as u64 + 19200, 368);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									i036e3455a4efdb30(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 62976, 368);
									cpy(at((cx.fp as u64 + 19200), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v68, 368);
									break 'b34;
								} else {
									ic6ad989d1c0e9108(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 62976, 368);
									cpy(at((cx.fp as u64 + 19200), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v68, 368);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 19200), iota(0), 368), &v68, 368);
							v244 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = i865569fdf95c153a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 31232, 368);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													i036e3455a4efdb30(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 62976, 368);
													cpy(at((cx.fp as u64 + 31232), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v254, 368);
													break 'b74;
												} else {
													ic6ad989d1c0e9108(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 62976, 368);
													cpy(at((cx.fp as u64 + 31232), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v254, 368);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 31232), iota(0), 368), &v254, 368);
											v308 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = i865569fdf95c153a(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 2])))), v346, splat((-1i64 as i32) as u32));
																			i148855b411981120(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i8752ad69ce110ddd(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = icfeb273f2fca7594(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 2])))), v415, splat((-1i64 as i32) as u32));
																			i148855b411981120(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v471, a2, a3, v454);
															i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 2])))), v457, splat((1i64 as i32) as u32));
												i148855b411981120(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i1e6cdc9387bbfc0b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `kept_of`, called.
pub(super) unsafe fn i263c975097de4bea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v69: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v71: u32;
	let mut v76: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v92: u32;
	let mut v112: R<2>;
	let mut v119: R<2>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla(cx.fp as u64 + 8192, 368);
	v25 = fla(cx.fp as u64 + 19968, 368);
	i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla(cx.fp as u64 + 63488, 368);
	cpy(at((cx.fp as u64 + 19968), iota(0), 368), at((cx.fp as u64 + 63488), iota(0), 368), &v2, 368);
	cpy(at((cx.fp as u64 + 8192), iota(0), 368), at((cx.fp as u64 + 19968), iota(0), 368), &v2, 368);
	v30 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 2]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(splat(a7 as u32), v34);
													v73 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a0, v22, v33, v71);
													i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, splat64(a6 as u64), v72, splat(v71 as u32), v73);
													if v60 {
														v92 = v71.wrapping_add(1u32);
														if v60 {
															if ((v92 < a3)) {
																v71 = v92;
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
									v76 = add_r(splat(a7 as u32), v34);
									v78 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v79 = mul_r(splat(4u32 as u32), v76);
									{ let i = words2(v79); stj_u32(v59, a5, |j| ((0u64.wrapping_add((v78 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i148855b411981120(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, splat64(a6 as u64), v76, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b26: {
								v69 = (a8 != 0u64);
								if v69 {
									v102 = bsl_r(v59, ceq_r(a5, splat(a10 as u32)), splat(if v69 { u32::MAX } else { 0 }));
									v105 = v102;
									break 'b26;
								} else {
									v105 = splat(if v69 { u32::MAX } else { 0 });
									break 'b26;
								}
							}
							'b33: {
								v106 = v105;
								v107 = and_r(v59, v106);
								v108 = any(&v107);
								if v108 {
									v112 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words2(v112); stj_u64(v107, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v119 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v119;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v121 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v122 = bsl_r(v41, v121, v33);
						(v32, v33, v34) = (v41, v122, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `rr_view`, called.
pub(super) unsafe fn i265d843bc3e3371d(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v24: R<2>;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: bool;
	let mut v78: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u64;
	let mut v87: u8;
	let mut v88: u32;
	let mut v90: u8;
	let mut v91: u32;
	let mut v93: u8;
	let mut v94: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v100: u8;
	let mut v103: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v148: u32;
	let mut v168: u8;
	let mut v169: u32;
	let mut v173: u32;
	let mut v150: u64;
	let mut v199: u32;
	let mut v154: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v188: u64;
	let mut v189: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v196: u32;
	let mut v207: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v137: u32;
	let mut v211: u64;
	let mut v216: u32;
	let mut v138: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v226: u32;
	let mut v236: u32;
	let mut v239: u32;
	let mut v219: u64;
	let mut v221: u32;
	let mut v224: u32;
	v24 = k;
	v47 = 0u32;
	v50 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v55 = any(&v24);
			if v55 {
				v78 = v50.wrapping_add(1u32);
				if v55 {
					if ((v78 < 34u32)) {
						v50 = v78;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v57 = a2.wrapping_add(4u64);
				v59 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v57 as u64)) as *mut u32).write_unaligned(v59);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v65 = a2.wrapping_add(92u64);
				v67 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v65 as u64)) as *mut u32).write_unaligned(v67);
				v69 = a2.wrapping_add(100u64);
				v71 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v69 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
				v75 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v75 == 1414548820u32)) {
					v106 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v106 == 927092801u32)) {
						'b17: {
							v110 = a0.wrapping_add(60u64);
							v111 = (((v110 as u64)) as *const u32).read_unaligned();
							v112 = (v111 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v115 = a2.wrapping_add(20u64);
							v117 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v115 as u64)) as *mut u32).write_unaligned(v117);
							v119 = a2.wrapping_add(24u64);
							v121 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v119 as u64)) as *mut u32).write_unaligned(v121);
							v123 = a2.wrapping_add(28u64);
							v125 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v123 as u64)) as *mut u32).write_unaligned(v125);
							v127 = a2.wrapping_add(32u64);
							v128 = (((v110 as u64)) as *const u32).read_unaligned();
							(((v127 as u64)) as *mut u32).write_unaligned(v128);
							v130 = a2.wrapping_add(36u64);
							v132 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v130 as u64)) as *mut u32).write_unaligned(v132);
							v134 = a2.wrapping_add(40u64);
							if v112 {
								v148 = 12u32;
								break 'b17;
							} else {
								v148 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v134 as u64)) as *mut u32).write_unaligned(v148);
							v150 = a2.wrapping_add(44u64);
							if v112 {
								v154 = 2863311531u32;
								break 'b25;
							} else {
								v154 = 2290649225u32;
								break 'b25;
							}
						}
						(((v150 as u64)) as *mut u32).write_unaligned(v154);
						v156 = a2.wrapping_add(96u64);
						v158 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v156 as u64)) as *mut u32).write_unaligned(v158);
						v161 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v137 = v161;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v87 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v88 = (v87 as u32);
			v90 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v91 = (v90 as u32);
			v93 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v94 = (v93 as u32);
			v96 = (v88 | v91.wrapping_shl(4u32 as u32));
			v98 = (v96 | v94.wrapping_shl(8u32 as u32));
			v100 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v103 = (v98 | (((v100 as u32)).wrapping_shl(12u32 as u32)));
			(v163, v164) = (0u32, v103);
			'l16: loop {
				'b24: {
					v168 = (((a0.wrapping_add(((32u32.wrapping_add(v163) as u64))) as u64)) as *const u8).read_unaligned();
					v169 = (v168 as u32);
					v173 = (v164 | v169.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v163)) as u32));
					if v55 {
						v199 = v163.wrapping_add(1u32);
						if v55 {
							if ((v199 < 4u32)) {
								(v163, v164) = (v199, v173);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v173);
				v179 = a2.wrapping_add(20u64);
				v181 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v179 as u64)) as *mut u32).write_unaligned(v181);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v185 = a2.wrapping_add(28u64);
				v186 = 1u32.wrapping_add(v88);
				(((v185 as u64)) as *mut u32).write_unaligned(v186);
				v188 = a2.wrapping_add(32u64);
				v189 = v186.wrapping_add(v91);
				(((v188 as u64)) as *mut u32).write_unaligned(v189);
				v191 = a2.wrapping_add(36u64);
				(((v191 as u64)) as *mut u32).write_unaligned(v189.wrapping_add(v94));
				v194 = a2.wrapping_add(40u64);
				v196 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v194 as u64)) as *mut u32).write_unaligned(v196);
				v207 = 0u32;
				'l28: loop {
					'b36: {
						v211 = a2.wrapping_add((((11u32.wrapping_add(v207) as u64)).wrapping_mul(4u64)));
						v216 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v207)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v211 as u64)) as *mut u32).write_unaligned(v216);
						if v55 {
							v226 = v207.wrapping_add(1u32);
							if v55 {
								if ((v226 < 8u32)) {
									v207 = v226;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v219 = a2.wrapping_add(96u64);
					v221 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v219 as u64)) as *mut u32).write_unaligned(v221);
					v224 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v137 = v224;
					break 'b29;
				}
			}
		}
		'b37: {
			v138 = a2.wrapping_add(120u64);
			v141 = lt64(splat64(((v137 as u64)) as u64), a1);
			v142 = and_r(v24, v141);
			v143 = bic_r(v24, v141);
			v144 = any(&v142);
			if v144 {
				v236 = v137.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v239 = v236;
				break 'b37;
			} else {
				v239 = v47;
				break 'b37;
			}
		}
		(((v138 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v143, splat(0u32 as u32), splat(v239 as u32)))[last(&v24)] as u32));
		return ;
	}
}

/// `runs_first`, called.
pub(super) unsafe fn i2671011fa54bac19(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v2);
			v29 = { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i4fcd2a7fdb73b3b8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `seq_b`, called.
pub(super) unsafe fn i269698b193afce7e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	v0 = k;
	v17 = (((a0 as u64)) as *const u64).read_unaligned();
	v19 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 3840, 32);
	v30 = ceq_r(a2, splat(0u32 as u32));
	v31 = bic_r(v0, v30);
	{ let i = words2(iota(0)); stj_u32(v0, bsl_r(v31, splat(4u32 as u32), splat(3u32 as u32)), |j| (((cx.fp as u64 + 3840)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 3844, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3844)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v36 = fla(cx.fp as u64 + 3848, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a2, |j| (((cx.fp as u64 + 3848)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v38 = fla(cx.fp as u64 + 3852, 32);
	{ let i = words2(iota(0)); stj_u32(v0, a1, |j| (((cx.fp as u64 + 3852)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v40 = fla(cx.fp as u64 + 3856, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(0u32 as u32), |j| (((cx.fp as u64 + 3856)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v42 = fla(cx.fp as u64 + 3860, 32);
	v50 = add_r(add_r(splat(v21 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v19 as u32), a1), splat(v23 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v50), 1);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(v53, a2), |j| (((cx.fp as u64 + 3860)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v56 = fla(cx.fp as u64 + 3864, 32);
	{ let i = words2(iota(0)); stj_u32(v0, add_r(splat(v25 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v27 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), |j| (((cx.fp as u64 + 3864)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v64 = fla(cx.fp as u64 + 3868, 32);
	{ let i = words2(iota(0)); stj_u32(v0, splat(64u32 as u32), |j| (((cx.fp as u64 + 3868)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v66 = fla(cx.fp as u64 + 5120, 32);
	cpy(at((cx.fp as u64 + 5120), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 32), &v0, 32);
	return ;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `wv_of_stratum`, called.
pub(super) unsafe fn i26f779de2a59e232(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = lda_u32(add64(a1, splat64(328u64 as u64)), v2);
			v22 = ceq_r(v21, splat(4294967295u32 as u32));
			v23 = v22;
			v24 = bic_r(v2, v23);
			v25 = any(&v24);
			if v25 {
				v32 = lda_u32(add64(a0, splat64(488u64 as u64)), v24);
				v37 = lda_u32(add64(a0, cat_w(add_r(v32, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v24);
				v41 = lda_u32(add64(a0, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
				v43 = bsl_r(v24, ceq_r(v41, v21), v22);
				v29 = v43;
				break 'b5;
			} else {
				v29 = v22;
				break 'b5;
			}
		} else {
			v27 = i3df1593e670bf6fd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

