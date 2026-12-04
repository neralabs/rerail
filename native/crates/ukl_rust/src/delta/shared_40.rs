//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn i588ce8ab9b184551(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v52: i64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<2>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<2>;
	let mut v183: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v185: R<2>;
	let mut v197: u32;
	let mut v199: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: bool;
	let mut v210: R<2>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v215: u32;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v229: R<4>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v266: u32;
	let mut v234: bool;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v272: u32;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v256: R<2>;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v310: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v308: R<4>;
	let mut v352: R<2>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: u32;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: u32;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v337: R<4>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v377: R<4>;
	let mut v378: R<2>;
	let mut v479: u32;
	let mut v481: R<2>;
	let mut v484: R<4>;
	let mut v485: R<4>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: u64;
	let mut v490: i64;
	let mut v492: R<2>;
	let mut v495: R<4>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: u32;
	let mut v499: u32;
	let mut v500: u32;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v420: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v428: R<4>;
	let mut v429: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v460: u32;
	let mut v435: R<4>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v444: R<4>;
	let mut v448: u32;
	let mut v399: R<4>;
	let mut v400: R<4>;
	let mut v451: u32;
	let mut v452: u32;
	let mut v455: u64;
	let mut v456: u32;
	let mut v458: u32;
	let mut v471: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v44 = 0u32;
		v52 = 0i64;
		v54 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v94 = (cx.fp as u64 + 216576);
	{ let f = [(v94 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v14, v12, v97);
			v105 = v10.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v11.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v13.wrapping_add(v114);
			v116 = v14.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v42.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words2(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b26: {
					v143 = (words2(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b26;
					} else {
						v159 = 0u32;
						break 'b26;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			v163 = (cx.fp as u64 + 29184);
			{ let f = [(v108 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v163 as u64) as *mut u8, 16); }
			v166 = (((v105.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v91, v166);
			v169 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, v91, v169);
			v171 = (((v163 as u64)) as *const u64).read_unaligned();
			v172 = (v171 as u32);
			v173 = fla(cx.fp as u64 + 30208, 5200);
			v174 = ia7da310d672b0554(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, splat64(v91 as u64), v172, v173);
			v176 = (((v167.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v177 = (v176 as u32);
			(v179, v180, v181, v182) = (v8, v89, splat64(v52 as u64), splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v183 = any(&v179);
					if v183 {
						v192 = clt_r(v180, splat(v177 as u32));
						v193 = and_r(v179, v192);
						v194 = any(&v193);
						if v194 {
							v197 = (words2(v174)[first(&v193)] as u32);
							v199 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v180));
							v202 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v193, v199), 1);
							v203 = bsl_w(v193, v202, v181);
							v204 = ia23c3bfa7d0d6dbe(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v193, v173, v197, v203, 0u64, splat(0u32 as u32), (0i64 as i32));
							v206 = bsl_r(v193, add_r(v182, v204), v182);
							if v194 {
								v210 = bsl_r(v193, add_r(v180, splat(v90 as u32)), v180);
								(v179, v180, v181, v182) = (v193, v210, v203, v206);
								continue 'l25;
							} else {
								v185 = v206;
								break 'b31;
							}
						} else {
							v185 = v182;
							break 'b31;
						}
					} else {
						v185 = v182;
						break 'b31;
					}
				}
				'b36: {
					v186 = and_r(v89, splat(7));
					v187 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-3))));
					v188 = v90.checked_div(8u32).unwrap_or(0);
					v189 = (v188 <= 1u32);
					if v189 {
						v213 = { let v = words2(v185); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v220 = v213;
						break 'b36;
					} else {
						'b41: {
							v215 = { let v = words2(v185); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v217 = ceq_r(v186, splat(0u32 as u32));
							v218 = any(&v217);
							if v218 {
								{ let i = words2(v187); stj_u32(v217, splat(v215 as u32), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v229 = fla(cx.fp as u64 + 201728, 4);
						{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
						(v232, v233) = (v8, v186);
						'l43: loop {
							'b52: {
								v234 = any(&v232);
								if v234 {
									v241 = clt_r(v233, splat(v188 as u32));
									v242 = and_r(v232, v241);
									v243 = any(&v242);
									if v243 {
										v249 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v242, v233), 4);
										v250 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
										{ let i = words2(iota(0)); stj_u32(v242, add_r(v250, v249), |j| (((cx.fp as u64 + 201728)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v243 {
											v256 = bsl_r(v242, add_r(v233, splat(8u32 as u32)), v233);
											(v232, v233) = (v242, v256);
											continue 'l43;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v236 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
							v237 = { let v = words2(v236); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v220 = v237;
							break 'b36;
						}
					}
				}
				'b42: {
					if v120 {
						v259 = v43.wrapping_add(0u64);
						v260 = i40c7ba385879560c(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v170, v220);
						(((v259 as u64)) as *mut u32).write_unaligned(v260);
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v266 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v266 == 4294967295u32)) {
					return;
				} else {
					if ((0u32 < v177)) {
						(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (0u32, splat64(v52 as u64), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat(v44 as u32), splat64(v52 as u64), 0u32);
						'l53: loop {
							'b58: {
								v281 = add_r(splat(v272 as u32), v89);
								v283 = clt_r(v281, splat(v177 as u32));
								v284 = bic_r(v8, v283);
								v285 = any(&v283);
								if v285 {
									v289 = (words2(v174)[first(&v283)] as u32);
									v291 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v294 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v283, v291), 1);
									v295 = bsl_w(v283, v294, v273);
									v296 = ia23c3bfa7d0d6dbe(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v283, v173, v289, v295, 0u64, splat(0u32 as u32), (0i64 as i32));
									v297 = bsl_r(v283, v296, v274);
									(v300, v301) = (v297, v295);
									break 'b58;
								} else {
									(v300, v301) = (v274, v273);
									break 'b58;
								}
							}
							'b67: {
								v302 = bsl_r(v284, splat(0u32 as u32), v300);
								v303 = fla(cx.fp as u64 + 198656, 8);
								if v189 {
									v305 = fla(cx.fp as u64 + 201728, 4);
									{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
									(v310, v311, v312) = (v302, 1u32, v275);
									'l61: loop {
										v313 = { let v = words2(v310); let l = words2(splat(v311 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v314 = iota(cx.lid0 % 32);
										v316 = cge_r(v314, splat(v311 as u32));
										v317 = bic_r(v8, v316);
										v319 = bsl_r(v317, v310, bsl_r(v316, v313, v312));
										v321 = cge_r(v186, splat(v311 as u32));
										v323 = bsl_r(v321, add_r(v310, v319), v310);
										v324 = v311.wrapping_shl(1u32 as u32);
										if ((v324 < 8u32)) {
											(v310, v311, v312) = (v323, v324, v319);
											continue 'l61;
										} else {
											v328 = { let v = words2(v323); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
											{ let v: R<2> = v328; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
											v330 = fla(cx.fp as u64 + 201472, 8);
											{ let i = words2(iota(0)); stjf_u32(sub_r(v323, v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v333 = fla(cx.fp as u64 + 201476, 8);
											v334 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
											v335 = (((cx.fp as u64 + 201728).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
											{ let i = words2(iota(0)); stjf_u32(splat(v335 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
											v337 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v8, 8);
											(v340, v341, v342, v343) = (v319, v276, v277, v278);
											break 'b67;
										}
									}
								} else {
									v308 = fla(cx.fp as u64 + 201728, 4);
									(v352, v353, v354) = (v302, 1u32, v276);
									'l62: loop {
										v355 = { let v = words2(v352); let l = words2(splat(v353 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
										v356 = iota(cx.lid0 % 32);
										v358 = cge_r(v356, splat(v353 as u32));
										v359 = bic_r(v8, v358);
										v361 = bsl_r(v359, v352, bsl_r(v358, v355, v354));
										v363 = cge_r(v186, splat(v353 as u32));
										v365 = bsl_r(v363, add_r(v352, v361), v352);
										v366 = v353.wrapping_shl(1u32 as u32);
										if ((v366 < 8u32)) {
											(v352, v353, v354) = (v365, v366, v361);
											continue 'l62;
										} else {
											'b72: {
												{ let v: R<2> = v365; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 201728)) as *mut u32).add(4 * r), v.0[r]); } }
												v372 = ceq_r(v186, splat(7u32 as u32));
												v373 = any(&v372);
												if v373 {
													v377 = add64(splat64(v42 as u64), mul64(cat_w(v187, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													v378 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
													{ let i = words2(v187); stj_u32(v372, v378, |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b72;
												} else {
													break 'b72;
												}
											}
											'b86: {
												if ((v188 <= 8u32)) {
													v386 = clt_r(v186, splat(v188 as u32));
													v387 = bic_r(v8, v386);
													v391 = ld_u32(base_on(&v386, 0u64.wrapping_add((v42 as u64))), ix_on(v386, v186), 4);
													v393 = bsl_r(v387, splat(0u32 as u32), bsl_r(v386, v391, v277));
													(v403, v404, v405) = (v393, 1u32, v278);
													'l78: loop {
														v406 = { let v = words2(v403); let l = words2(splat(v404 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
														v408 = cge_r(v356, splat(v404 as u32));
														v409 = bic_r(v8, v408);
														v411 = bsl_r(v409, v403, bsl_r(v408, v406, v405));
														v413 = cge_r(v186, splat(v404 as u32));
														v415 = bsl_r(v413, add_r(v403, v411), v403);
														v416 = v404.wrapping_shl(1u32 as u32);
														if ((v416 < 8u32)) {
															(v403, v404, v405) = (v415, v416, v411);
															continue 'l78;
														} else {
															v420 = fla(cx.fp as u64 + 201472, 8);
															v421 = sub_r(v415, v393);
															v423 = { let v = words2(v421); let l = words2(and_r(v187, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															v424 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
															{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v423, v424), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v428 = fla(cx.fp as u64 + 201476, 8);
															v429 = { let v = words2(v415); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
															{ let i = words2(iota(0)); stjf_u32(v429, |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															(v396, v397) = (v393, v411);
															break 'b86;
														}
													}
												} else {
													'b85: {
														if v120 {
															'b89: {
																if v120 {
																	if ((0u32 < v188)) {
																		(v451, v452) = (0u32, 0u32);
																		'l90: loop {
																			v455 = v42.wrapping_add((((v451 as u64)).wrapping_mul(4u64)));
																			v456 = (((v455 as u64)) as *const u32).read_unaligned();
																			(((v455 as u64)) as *mut u32).write_unaligned(v452);
																			v458 = v452.wrapping_add(v456);
																			if v120 {
																				v471 = v451.wrapping_add(1u32);
																				if v120 {
																					if ((v471 < v188)) {
																						(v451, v452) = (v471, v458);
																						continue 'l90;
																					} else {
																						v460 = v458;
																						break 'b89;
																					}
																				} else {
																					v460 = v458;
																					break 'b89;
																				}
																			} else {
																				v460 = v458;
																				break 'b89;
																			}
																		}
																	} else {
																		v460 = 0u32;
																		break 'b89;
																	}
																} else {
																	v460 = 0u32;
																	break 'b89;
																}
															}
															(((v42.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v460);
															break 'b85;
														} else {
															break 'b85;
														}
													}
													v435 = fla(cx.fp as u64 + 201472, 8);
													v439 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, v187, 4);
													v440 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 201728)) as *const u32).add(4 * r))));
													{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v439, v440), v302), |j| (((cx.fp as u64 + 201472)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v444 = fla(cx.fp as u64 + 201476, 8);
													v448 = (((v42.wrapping_add((((v188 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words2(iota(0)); stjf_u32(splat(v448 as u32), |j| (((cx.fp as u64 + 201476)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v396, v397) = (v277, v278);
													break 'b86;
												}
											}
											v399 = fla(cx.fp as u64 + 201472, 8);
											v400 = fla(cx.fp as u64 + 202752, 8);
											cpyb((cx.fp as u64 + 202752), (cx.fp as u64 + 201472), &v8, 8);
											(v340, v341, v342, v343) = (v275, v361, v396, v397);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v344 = fla(cx.fp as u64 + 202752, 8);
								v345 = fla(cx.fp as u64 + 198912, 8);
								cpyb((cx.fp as u64 + 198912), (cx.fp as u64 + 202752), &v8, 8);
								cpyb((cx.fp as u64 + 198656), (cx.fp as u64 + 198912), &v8, 8);
								v349 = cne_r(v302, splat(0u32 as u32));
								v350 = any(&v349);
								if v350 {
									v479 = (words2(v174)[first(&v349)] as u32);
									v481 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v281));
									v484 = ld_u64((0u64.wrapping_add((v167 as u64))) as *const u8, ix_on(v349, v481), 1);
									v485 = bsl_w(v349, v484, v279);
									v486 = v266.wrapping_add(v280);
									v487 = ld_u32(((cx.fp as u64 + 198656)) as *const u8, iota(0), 8);
									v488 = add_r(splat(v486 as u32), v487);
									v489 = (cx.fp as u64 + 29192);
									v490 = (((v489 as u64)) as *const i64).read_unaligned();
									v492 = ia23c3bfa7d0d6dbe(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v349, v173, v479, v485, v170, v488, ((v490 as i32)));
									v495 = v485;
									break 'b73;
								} else {
									v495 = v279;
									break 'b73;
								}
							}
							v496 = fla(cx.fp as u64 + 198660, 8);
							v497 = ld_u32(((cx.fp as u64 + 198660)) as *const u8, iota(0), 8);
							v498 = (((cx.fp as u64 + 198660).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
							v499 = v280.wrapping_add(v498);
							v500 = v272.wrapping_add(v90);
							if ((v500 < v177)) {
								(v272, v273, v274, v275, v276, v277, v278, v279, v280) = (v500, v301, v302, v340, v341, v342, v343, v495, v499);
								continue 'l53;
							} else {
								return;
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `consolidate_sketch_items_inner`, called.
pub(super) unsafe fn i58909266346e0d0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i05e495c804751f39(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i673cf6dc52a4f7d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `house_probe_items_inner`, called.
pub(super) unsafe fn i58a65b1039c091d3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: R<2>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v148: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 2])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words2(v156)[first(&v94)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i25c32a9291007f53(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `consolidate_passes_again_inner`, called.
pub(super) unsafe fn i58fa928962f253cc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v173: R<2>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 2])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i9979f5630cd81058(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words2(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words2(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = i93985919e8e7f418(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words2(v168)[first(&v120)] as u32);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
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
			if v61 {
				i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `order_passes_more`, called.
pub(super) unsafe fn i59100548089a0189(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v12: R<4>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v1 = k;
		v9 = fla(cx.fp as u64 + 7424, 144);
		v10 = fla(cx.fp as u64 + 12032, 144);
		i9a0c43d3c016a81d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v12 = fla(cx.fp as u64 + 31744, 144);
		cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v1, 144);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v1, 144);
		v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v16);
		v18 = fla(cx.fp as u64 + 7552, 144);
		v19 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
		v20 = fla(cx.fp as u64 + 7532, 144);
		v21 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
		v23 = add64(splat64(v17 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v19), 1);
		v26 = cge_r(v24, v21);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = mul_r(splat(16u32 as u32), v24);
			{ let i = words2(v19); stj_u32(v28, v31, |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v33 = add_r(v19, splat(4u32 as u32));
			v35 = add64(splat64(v17 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
			v36 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v28, v33), 1);
			{ let i = words2(v33); stj_u32(v28, eor_r(v36, splat(1u32 as u32)), |j| ((0u64.wrapping_add((v17 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v40 = bsl_r(v28, clt_r(v31, v21), splat(if false { u32::MAX } else { 0 }));
			v43 = v40;
			break 'b3;
		} else {
			v43 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v43;
}

/// `wv_xany`, called.
pub(super) unsafe fn i5910779e292e5e5b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v24 = lda_u64(add64(a0, splat64(176u64 as u64)), v3);
			v28 = lda_u32(add64(v24, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v29 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v22, v28);
			v31 = ceq_r(v29, splat(4294967295u32 as u32));
			v32 = and_r(v3, v31);
			v33 = bic_r(v3, v32);
			v34 = any(&v33);
			if v34 {
				v40 = add64(a0, splat64(192u64 as u64));
				v41 = lda_u64(v40, v33);
				v42 = lda_u64(v40, v33);
				v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v33);
				v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v33);
				v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v33);
				v55 = id03f18c1142af2b3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v33, a0, v29, splat(a2 as u32), v53);
				v57 = ceq_r(v55, splat(4294967295u32 as u32));
				v58 = and_r(v33, v57);
				v59 = orr_r(v32, v58);
				v60 = bic_r(v33, v59);
				v61 = any(&v60);
				if v61 {
					'b10: {
						v64 = fla(cx.fp as u64 + 9216, 352);
						v65 = fla(cx.fp as u64 + 20480, 352);
						v66 = (l64(a0)[first(&v60)] as u64);
						v68 = eq64(a0, splat64(v66 as u64));
						v69 = bic_r(v60, v68);
						v70 = any(&v69);
						if v70 {
							iddb8adadaf71cdba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, a0, a1, v29, v55);
							v74 = fla(cx.fp as u64 + 65536, 352);
							cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 65536), &v60, 352);
							break 'b10;
						} else {
							i0a6a05178d2de829(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v66, a1, v29, v55);
							v78 = fla(cx.fp as u64 + 65536, 352);
							cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 65536), &v60, 352);
							break 'b10;
						}
					}
					cpyb((cx.fp as u64 + 9216), (cx.fp as u64 + 20480), &v60, 352);
					v82 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v60, v64);
					(v84, v85, v86, v87) = (v60, v82, splat(if false { u32::MAX } else { 0 }), v59);
					'l11: loop {
						'b16: {
							v88 = any(&v84);
							if v88 {
								v96 = cne_r(v85, splat(4294967295u32 as u32));
								v97 = and_r(v84, v96);
								v98 = any(&v97);
								if v98 {
									v101 = if031a9c32123474a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v97, a0, a1, v29, v55, v85);
									v102 = v101;
									v103 = and_r(v97, v102);
									v104 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), v86);
									v105 = orr_r(v87, v103);
									v106 = bic_r(v97, v105);
									v107 = any(&v106);
									if v107 {
										v110 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v106, v64);
										v111 = bsl_r(v106, v110, v85);
										(v84, v85, v86, v87) = (v106, v111, v104, v105);
										continue 'l11;
									} else {
										(v90, v91) = (v105, v104);
										break 'b16;
									}
								} else {
									(v90, v91) = (v87, v86);
									break 'b16;
								}
							} else {
								(v90, v91) = (v87, v86);
								break 'b16;
							}
						}
						v92 = bic_r(v60, v90);
						v93 = bsl_r(v92, splat(if false { u32::MAX } else { 0 }), v91);
						v38 = v93;
						break 'b5;
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = if1ed11a40d2a4271(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v15, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_tape_end`, called.
pub(super) unsafe fn i596286376e127e73(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i90a2da28492cfbe4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ic49b09327cc30c13(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i5982a88ef9ac75a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `fx_wants`, called.
pub(super) unsafe fn i5967fccdd1435f2c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = add64(a0, splat64(32u64 as u64));
			v18 = lda_u32(v17, v1);
			v20 = ceq_r(v18, splat(0u32 as u32));
			v21 = and_r(v1, v20);
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v17, v22);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v22, v31);
				v33 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v34 = v33;
				v35 = bic_r(v32, v34);
				v36 = add64(a0, splat64(36u64 as u64));
				v37 = lda_u32(v36, v35);
				v39 = orr_r(v33, cne_r(v37, splat(1u32 as u32)));
				v42 = bsl_r(v32, orr_r(v39, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), splat(if true { u32::MAX } else { 0 }));
				v43 = orr_r(v21, v32);
				v44 = bic_r(v22, v43);
				v45 = a2;
				v46 = and_r(v44, v45);
				v47 = lda_u32(v36, v46);
				v49 = and_r(a2, ceq_r(v47, splat(2u32 as u32)));
				v52 = bsl_r(v44, and_r(v49, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))))), v42);
				v27 = v52;
				break 'b5;
			} else {
				v27 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v25 = id09839cecc425d95(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `clif_tape_end`, called.
pub(super) unsafe fn i5982a88ef9ac75a0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = idb91bed16771763d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i8602e02f5aa6530f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `ch_arg`, called.
pub(super) unsafe fn i59cf20e953a1790b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<2>) -> R<2> {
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
	let mut v45: R<4>;
	let mut v48: u32;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	'b5: {
		v0 = k;
		v15 = (l64(a0)[first(&v0)] as u64);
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
					v33 = fla(cx.fp as u64 + 7936, 352);
					v34 = lda_u32(v21, v26);
					v35 = fla(cx.fp as u64 + 19200, 352);
					v36 = (l64(a0)[first(&v26)] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v26, v38);
					v40 = any(&v39);
					if v40 {
						v43 = (words2(v34)[first(&v26)] as u32);
						i6a2b9e5ad80ee925(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, a0, v43, 0u32, a1, 1u32, a2);
						v45 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v26, 352);
						break 'b8;
					} else {
						v48 = (words2(v34)[first(&v26)] as u32);
						iee87dbf2a1e6c8d4(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v36, v48, 0u32, a1, 1u32, a2);
						v50 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v26, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v26, 352);
				v54 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v26, v33);
				(v56, v57, v58, v59) = (v26, v54, splat(4294967295u32 as u32), v25);
				'l9: loop {
					'b14: {
						v60 = any(&v56);
						if v60 {
							v68 = cne_r(v57, splat(4294967295u32 as u32));
							v69 = and_r(v56, v68);
							v70 = any(&v69);
							if v70 {
								'b17: {
									v73 = lda_u32(v21, v69);
									v74 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v69, a0, v73, v57, splat(2u32 as u32));
									v75 = eq64(v74, a3);
									v76 = v75;
									v77 = and_r(v69, v76);
									v78 = any(&v77);
									if v78 {
										v81 = lda_u32(v21, v77);
										v82 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v77, a0, v81, v57, splat(3u32 as u32));
										v84 = bsl_r(v77, eq64(v82, a4), v75);
										v87 = v84;
										break 'b17;
									} else {
										v87 = v75;
										break 'b17;
									}
								}
								'b20: {
									v88 = v87;
									v89 = and_r(v69, v88);
									v90 = any(&v89);
									if v90 {
										v92 = lda_u32(v21, v89);
										v93 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v89, a0, v92, v57, splat(4u32 as u32));
										v96 = bsl_r(v89, eq64(v93, cat_w(a5, R([vdupq_n_u32(0); 2]))), v87);
										v99 = v96;
										break 'b20;
									} else {
										v99 = v87;
										break 'b20;
									}
								}
								'b23: {
									v100 = v99;
									v101 = and_r(v69, v100);
									v102 = any(&v101);
									if v102 {
										v104 = lda_u32(v21, v101);
										v105 = i1d4b877d2f22e132(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v101, a0, v104, v57, splat(5u32 as u32));
										v107 = bsl_r(v101, (lo::<2, 4>(v105)), v58);
										v108 = orr_r(v59, v101);
										(v111, v112) = (v108, v107);
										break 'b23;
									} else {
										(v111, v112) = (v59, v58);
										break 'b23;
									}
								}
								v113 = bic_r(v69, v111);
								v114 = any(&v113);
								if v114 {
									v116 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v113, v33);
									v117 = bsl_r(v113, v116, v57);
									(v56, v57, v58, v59) = (v113, v117, v112, v111);
									continue 'l9;
								} else {
									(v62, v63) = (v111, v112);
									break 'b14;
								}
							} else {
								(v62, v63) = (v59, v58);
								break 'b14;
							}
						} else {
							(v62, v63) = (v59, v58);
							break 'b14;
						}
					}
					v64 = bic_r(v26, v62);
					v65 = bsl_r(v64, splat(4294967295u32 as u32), v63);
					v31 = v65;
					break 'b5;
				}
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = if6c4b22e15c40eff(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `merge_places_inner`, called.
pub(super) unsafe fn i59f2a99797d28ea8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<4>;
	let mut v195: u64;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v216: R<4>;
	let mut v220: u64;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v228: R<4>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v236: u64;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v247: u64;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v263: R<4>;
	let mut v264: u64;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v278: R<4>;
	let mut v282: u64;
	let mut v275: R<4>;
	let mut v288: R<4>;
	let mut v292: u64;
	let mut v295: R<2>;
	let mut v296: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<4>;
	let mut v308: u64;
	let mut v312: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v320: R<4>;
	let mut v321: u64;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v331: R<4>;
	let mut v335: u64;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 143360);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 145920, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 145920), &v99, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 129536, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v99, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 129536, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 129536), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 37632, 104);
				v143 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v52, v143);
				v145 = fla(cx.fp as u64 + 126464, 64);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v147 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v99);
				v150 = fla(cx.fp as u64 + 40960, 104);
				v152 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
				v153 = bic_r(v99, v152);
				v154 = (l64(v111)[first(&v99)] as u64);
				v156 = eq64(v111, splat64(v154 as u64));
				v157 = bic_r(v99, v156);
				v158 = orr_r(v153, v157);
				v159 = any(&v158);
				if v159 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, splat64(v144 as u64), v111, v149);
					v162 = fla(cx.fp as u64 + 152064, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 152064), &v99, 104);
					break 'b16;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v144, v154, v149);
					v166 = fla(cx.fp as u64 + 152064, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 152064), &v99, 104);
					break 'b16;
				}
			}
			'b21: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v99, 104);
				v170 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v171 = fla(cx.fp as u64 + 37656, 104);
				v172 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
				v173 = fla(cx.fp as u64 + 37660, 104);
				v174 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
				v176 = lda_u32(add64(v170, splat64(36u64 as u64)), v99);
				v178 = cne_r(v176, splat(0u32 as u32));
				v179 = bic_r(v99, v178);
				v180 = bsl_r(v179, v172, v174);
				v181 = fla(cx.fp as u64 + 20152, 208);
				v182 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 208);
				v183 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v182);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v185 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v187 = lda_u32(add64(v185, splat64(4u64 as u64)), v99);
				v190 = clt_r(v80, mul_r(v183, v187));
				v191 = and_r(v99, v190);
				v192 = any(&v191);
				if v192 {
					'b22: {
						v194 = fla(cx.fp as u64 + 44544, 472);
						v195 = (l64(v111)[first(&v191)] as u64);
						v197 = eq64(v111, splat64(v195 as u64));
						v198 = bic_r(v191, v197);
						v200 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v201 = bic_r(v191, v200);
						v202 = orr_r(v198, v201);
						v203 = any(&v202);
						if v203 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v111, splat64(v140 as u64));
							v216 = fla(cx.fp as u64 + 163328, 472);
							cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 163328), &v191, 472);
							break 'b22;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v195, v140);
							v220 = (cx.fp as u64 + 163328);
							cpy(at((cx.fp as u64 + 44544), iota(0), 472), [(v220 as u64); 8], &v191, 472);
							break 'b22;
						}
					}
					ic4a99927bd5dc699(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v191, v111, splat64(v140 as u64), v194, v80);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v207 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v209 = lda_u32(add64(v207, splat64(0u64 as u64)), v99);
				v211 = clt_r(v80, v209);
				v212 = and_r(v99, v211);
				v213 = any(&v212);
				if v213 {
					ia98a1e79430c4f91(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v212, v111, v117, splat64(v140 as u64), v80);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v228 = fla(cx.fp as u64 + 59648, 216);
				v229 = any(&v157);
				if v229 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v232 = fla(cx.fp as u64 + 141824, 216);
					cpyb((cx.fp as u64 + 59648), (cx.fp as u64 + 141824), &v99, 216);
					break 'b28;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v236 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 59648), iota(0), 216), [(v236 as u64); 8], &v99, 216);
					break 'b28;
				}
			}
			'b31: {
				v239 = ld_u32(((cx.fp as u64 + 59648)) as *const u8, iota(0), 216);
				v240 = fla(cx.fp as u64 + 66560, 216);
				if v229 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v243 = fla(cx.fp as u64 + 141824, 216);
					cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 141824), &v99, 216);
					break 'b31;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v247 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 66560), iota(0), 216), [(v247 as u64); 8], &v99, 216);
					break 'b31;
				}
			}
			'b36: {
				v251 = ld_u32(((cx.fp as u64 + 66560).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v252 = add_r(v239, v251);
				cpyb((cx.fp as u64 + 126464), (cx.fp as u64 + 33280), &v99, 64);
				v254 = ld_u64(((cx.fp as u64 + 126464)) as *const u8, iota(0), 64);
				v256 = lda_u32(add64(v254, splat64(4u64 as u64)), v99);
				v259 = clt_r(v80, mul_r(v252, v256));
				v260 = and_r(v99, v259);
				v261 = any(&v260);
				if v261 {
					'b37: {
						v263 = fla(cx.fp as u64 + 73472, 472);
						v264 = (l64(v111)[first(&v260)] as u64);
						v266 = eq64(v111, splat64(v264 as u64));
						v267 = bic_r(v260, v266);
						v269 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
						v270 = bic_r(v260, v269);
						v271 = orr_r(v267, v270);
						v272 = any(&v271);
						if v272 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, v111, splat64(v140 as u64));
							v278 = fla(cx.fp as u64 + 163328, 472);
							cpyb((cx.fp as u64 + 73472), (cx.fp as u64 + 163328), &v260, 472);
							break 'b37;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, v264, v140);
							v282 = (cx.fp as u64 + 163328);
							cpy(at((cx.fp as u64 + 73472), iota(0), 472), [(v282 as u64); 8], &v260, 472);
							break 'b37;
						}
					}
					ide53fe841c24a193(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v260, splat64(v140 as u64), v141, v263, v180, v80);
					break 'b36;
				} else {
					break 'b36;
				}
			}
			'b40: {
				v275 = fla(cx.fp as u64 + 88576, 216);
				if v229 {
					i7c97ff28a4228c82(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111);
					v288 = fla(cx.fp as u64 + 141824, 216);
					cpyb((cx.fp as u64 + 88576), (cx.fp as u64 + 141824), &v99, 216);
					break 'b40;
				} else {
					i12e634dfb89eae29(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154);
					v292 = (cx.fp as u64 + 141824);
					cpy(at((cx.fp as u64 + 88576), iota(0), 216), [(v292 as u64); 8], &v99, 216);
					break 'b40;
				}
			}
			'b43: {
				v295 = ld_u32(((cx.fp as u64 + 88576)) as *const u8, iota(0), 216);
				v296 = fla(cx.fp as u64 + 95488, 472);
				v298 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v299 = bic_r(v99, v298);
				v300 = orr_r(v157, v299);
				v301 = any(&v300);
				if v301 {
					i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v111, splat64(v140 as u64));
					v304 = fla(cx.fp as u64 + 163328, 472);
					cpyb((cx.fp as u64 + 95488), (cx.fp as u64 + 163328), &v99, 472);
					break 'b43;
				} else {
					i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v99, v154, v140);
					v308 = (cx.fp as u64 + 163328);
					cpy(at((cx.fp as u64 + 95488), iota(0), 472), [(v308 as u64); 8], &v99, 472);
					break 'b43;
				}
			}
			v312 = ld_u32(((cx.fp as u64 + 95488).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v316 = clt_r(v80, mul_r(v295, add_r(v312, splat(1u32 as u32))));
			v317 = and_r(v99, v316);
			v318 = any(&v317);
			if v318 {
				'b48: {
					v320 = fla(cx.fp as u64 + 110592, 472);
					v321 = (l64(v111)[first(&v317)] as u64);
					v323 = eq64(v111, splat64(v321 as u64));
					v324 = bic_r(v317, v323);
					v325 = bic_r(v317, v298);
					v326 = orr_r(v324, v325);
					v327 = any(&v326);
					if v327 {
						i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, v111, splat64(v140 as u64));
						v331 = fla(cx.fp as u64 + 163328, 472);
						cpyb((cx.fp as u64 + 110592), (cx.fp as u64 + 163328), &v317, 472);
						break 'b48;
					} else {
						i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, v321, v140);
						v335 = (cx.fp as u64 + 163328);
						cpy(at((cx.fp as u64 + 110592), iota(0), 472), [(v335 as u64); 8], &v317, 472);
						break 'b48;
					}
				}
				ifd8ab2ed61049df3(Cx { fp: cx.fp.wrapping_add(126464), ..cx }, v317, splat64(v140 as u64), v141, v320, v180, v80);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_end`, called.
pub(super) unsafe fn i59f8a4793265644b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v84: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	'b5: {
		v2 = k;
		v12 = 0u32;
		v23 = (l64(a0)[first(&v2)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v2, v25);
		v27 = (l64(a1)[first(&v2)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v2)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v40 = lda_u32(add64(a2, splat64(324u64 as u64)), v2);
			v47 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v48 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, v47, splat(a4 as u32));
			v50 = add64(a0, cat_w(v48, R([vdupq_n_u32(0); 2])));
			v51 = lda_u32(v50, v2);
			v52 = ceq_r(v51, splat(6u32 as u32));
			v56 = ceq_r(orr_r(v52, ceq_r(v51, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
			v57 = and_r(v2, v56);
			v58 = bic_r(v2, v57);
			v59 = any(&v58);
			if v59 {
				v65 = lda_u32(v50, v58);
				v67 = ceq_r(v65, splat(8u32 as u32));
				v68 = and_r(v58, v67);
				v69 = bsl_r(v68, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v70 = orr_r(v57, v68);
				v71 = bic_r(v58, v70);
				v72 = any(&v71);
				if v72 {
					'b10: {
						v75 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v71, a0, v47);
						v77 = ceq_r(v75, splat(0u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v84 = lda_u32(add64(a0, splat64(488u64 as u64)), v78);
							v89 = lda_u32(add64(a0, cat_w(add_r(v84, mul_r(splat(4u32 as u32), v47)), R([vdupq_n_u32(0); 2]))), v78);
							v93 = lda_u32(add64(a0, cat_w(add_r(v89, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v78);
							v96 = v93;
							break 'b10;
						} else {
							v96 = splat(v12 as u32);
							break 'b10;
						}
					}
					'b15: {
						v97 = any(&v79);
						if v97 {
							'b16: {
								v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v79);
								v103 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v79, a1, v102);
								v104 = bsl_r(v79, v103, splat(4294967295u32 as u32));
								v105 = ceq_r(v104, splat(4294967295u32 as u32));
								v106 = v105;
								v107 = bic_r(v79, v106);
								v108 = any(&v107);
								if v108 {
									v124 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v107);
									v126 = bsl_r(v107, ceq_r(v124, splat(4294967295u32 as u32)), v105);
									v129 = v126;
									break 'b16;
								} else {
									v129 = v105;
									break 'b16;
								}
							}
							v130 = v129;
							v131 = and_r(v79, v130);
							v132 = bsl_r(v131, splat(4294967293u32 as u32), v69);
							v133 = orr_r(v70, v131);
							v134 = bic_r(v79, v133);
							v135 = any(&v134);
							if v135 {
								v143 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v104), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v134);
								v144 = bsl_r(v134, v143, v96);
								(v111, v112, v113, v114) = (v133, v144, v132, v104);
								break 'b15;
							} else {
								(v111, v112, v113, v114) = (v133, v96, v132, v104);
								break 'b15;
							}
						} else {
							(v111, v112, v113, v114) = (v70, v96, v69, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v115 = bic_r(v71, v111);
					v116 = any(&v115);
					if v116 {
						v147 = ceq_r(v112, splat(4294967295u32 as u32));
						v148 = v147;
						v149 = bic_r(v115, v148);
						v153 = orr_r(v147, cne_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v154 = and_r(v115, v153);
						v155 = bsl_r(v154, splat(4294967295u32 as u32), v113);
						v156 = orr_r(v111, v154);
						v157 = bic_r(v115, v156);
						v158 = any(&v157);
						if v158 {
							'b25: {
								v161 = cne_r(v114, splat(4294967295u32 as u32));
								v162 = v161;
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									v170 = lda_u32(add64(a0, cat_w(add_r(v48, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v163);
									v173 = bsl_r(v163, cne_r(and_r(v170, splat(16777216u32 as u32)), splat(0u32 as u32)), v161);
									v176 = v173;
									break 'b25;
								} else {
									v176 = v161;
									break 'b25;
								}
							}
							'b30: {
								v177 = v176;
								v178 = and_r(v157, v177);
								v179 = any(&v178);
								if v179 {
									'b31: {
										v187 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v114), splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v178);
										v189 = ceq_r(v187, splat(4294967295u32 as u32));
										v190 = bic_r(v178, v189);
										v191 = any(&v190);
										if v191 {
											v205 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v187), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v190);
											v206 = bsl_r(v190, v205, splat(4294967295u32 as u32));
											v209 = v206;
											break 'b31;
										} else {
											v209 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v210 = ceq_r(v209, splat(4294967295u32 as u32));
									v211 = v210;
									v212 = bic_r(v178, v211);
									v216 = orr_r(v210, cne_r(R(core::array::from_fn(|r| vshlq_u32(v209.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v217 = and_r(v178, v216);
									v218 = bsl_r(v217, splat(4294967292u32 as u32), v155);
									v219 = orr_r(v156, v217);
									(v194, v195) = (v219, v218);
									break 'b30;
								} else {
									(v194, v195) = (v156, v155);
									break 'b30;
								}
							}
							v196 = bic_r(v157, v194);
							v197 = any(&v196);
							if v197 {
								v222 = bsl_r(v196, and_r(v112, splat(7)), v195);
								v63 = v222;
								break 'b5;
							} else {
								v63 = v195;
								break 'b5;
							}
						} else {
							v63 = v155;
							break 'b5;
						}
					} else {
						v63 = v113;
						break 'b5;
					}
				} else {
					v63 = v69;
					break 'b5;
				}
			} else {
				v63 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v61 = ie33df322426dc27b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v23, v27, v32, a3, a4, a5);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `wv_next`, called.
pub(super) unsafe fn i5a01959cdf22360c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v13 = (l64(a0)[first(&v0)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = ceq_r(a1, splat(2u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					v28 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v21, a0, a2, a3);
					(v31, v32) = (v21, v28);
					break 'b6;
				} else {
					(v31, v32) = (v5, splat(v7 as u32));
					break 'b6;
				}
			}
			v33 = bic_r(v0, v31);
			v34 = any(&v33);
			if v34 {
				'b11: {
					v37 = ceq_r(a1, splat(3u32 as u32));
					v38 = and_r(v33, v37);
					v39 = any(&v38);
					if v39 {
						v42 = add_r(a3, splat(1u32 as u32));
						v45 = lda_u32(add64(add64(a0, splat64(32u64 as u64)), splat64(4u64 as u64)), v38);
						v47 = clt_r(v42, v45);
						v48 = bic_r(v38, v47);
						v50 = bsl_r(v38, bsl_r(v48, splat(4294967295u32 as u32), v42), v32);
						v51 = orr_r(v31, v38);
						(v54, v55) = (v51, v50);
						break 'b11;
					} else {
						(v54, v55) = (v31, v32);
						break 'b11;
					}
				}
				v56 = bic_r(v33, v54);
				v57 = bsl_r(v56, splat(4294967295u32 as u32), v55);
				v26 = v57;
				break 'b5;
			} else {
				v26 = v32;
				break 'b5;
			}
		} else {
			v24 = ic7f64ede791bbb4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v13, a1, a2, a3);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `cache_index_one`, called.
pub(super) unsafe fn i5a2820131351d021(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v55: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v65: bool;
	let mut v81: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v90: u32;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v4 = k;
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
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (cx.fp as u64 + 1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v55 = v34.wrapping_add(1u32);
				if v48 {
					if ((v55 < 4u32)) {
						v34 = v55;
						continue 'l4;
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
		v50 = (((v40 as u64)) as *const u32).read_unaligned();
		v51 = i7c7fe6ff472504e4(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v4, v50, v32, v35);
		v52 = v25.wrapping_sub(1u32);
		v53 = (v51 & v52);
		(v63, v64) = (v4, v53);
		'l12: loop {
			'b17: {
				v65 = any(&v63);
				if v65 {
					v81 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
					v83 = splat(if ((v81 != 0u32)) { u32::MAX } else { 0 });
					v84 = and_r(v63, v83);
					v85 = any(&v84);
					if v85 {
						v90 = if any(&v84) { ((v64.wrapping_add(1u32) & v52)) } else { v64 };
						(v63, v64) = (v84, v90);
						continue 'l12;
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
			v72 = a0.wrapping_add(368u64);
			v73 = (((v72 as u64)) as *const u64).read_unaligned();
			(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_add(1u64));
			return ;
		}
	}
}

/// `wave_filter_write_items_inner`, called.
pub(super) unsafe fn i5a36319924cc7fb6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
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
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i5a81ffbf7c1d7aee(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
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
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = (l64(a2)[first(&v1)] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v32 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v33 = i3922d14068969d21(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v32, a3, 1u32);
			v34 = lo::<2, 4>(v33);
			v39 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
			v41 = clt_r(v34, v39);
			v42 = and_r(v1, v41);
			v43 = bic_r(v1, v42);
			v44 = any(&v43);
			if v44 {
				v50 = sub_r(v34, v39);
				v55 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v43);
				v57 = add_r(v39, mul_r(v50, v55));
				v58 = i1b2ce507b5d2f608(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v43, a0, a1, a2, 0u32, a3);
				v60 = bsl_r(v43, add_r(v57, v58), v34);
				v48 = v60;
				break 'b5;
			} else {
				v48 = v34;
				break 'b5;
			}
		} else {
			v46 = i80d3cac610327a0f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, v21, a3);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `clif_f16_start`, called.
pub(super) unsafe fn i5a84240c1be7ce5b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i942fc3050127847e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i7d4367e51831a109(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `phase_bloom_open`, called.
pub(super) unsafe fn i5a96d648e8103f87(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<4>, a3: u64) {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v7: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v94: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v7 = 0u32;
	v18 = (l64(a0)[first(&v0)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = (l64(a2)[first(&v0)] as u64);
	v24 = eq64(a2, splat64(v22 as u64));
	v25 = bic_r(v0, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		v29 = add64(a0, splat64(184u64 as u64));
		v30 = lda_u64(v29, v0);
		v31 = i7df0cbc09f811e47(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v0, v30);
		(v35, v36, v37, v38) = (v0, splat(0u32 as u32), splat(v7 as u32), v5);
		'l3: loop {
			v39 = any(&v35);
			if v39 {
				v42 = clt_r(v36, v31);
				v43 = and_r(v35, v42);
				v44 = any(&v43);
				if v44 {
					v48 = lda_u32(add64(a2, splat64(220u64 as u64)), v43);
					v51 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v48, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v54, v55) = (v43, splat(1u32 as u32));
					'l8: loop {
						'b13: {
							v56 = any(&v54);
							if v56 {
								v72 = clt_r(v55, v51);
								v73 = and_r(v54, v72);
								v74 = any(&v73);
								if v74 {
									v78 = bsl_r(v73, mul_r(v55, splat(2u32 as u32)), v55);
									(v54, v55) = (v73, v78);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b16: {
							v58 = bsl_r(v43, v55, v37);
							v59 = i87e8d71f4c4a367f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, 64u32, 64u32);
							v61 = i1e7cfce588f46ed5(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v43, a3, 1u32, mul_r(splat(8u32 as u32), v58), 64u32);
							v62 = ceq_r(v59, splat(4294967295u32 as u32));
							v65 = orr_r(v62, ceq_r(v61, splat(4294967295u32 as u32)));
							v66 = and_r(v43, v65);
							v67 = orr_r(v38, v66);
							v68 = bic_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, a1, v59, v61, v58, 8u32);
								v82 = lda_u64(v29, v68);
								v83 = id4b6e3358aab8b3f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v68, v82, v36);
								v85 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v83));
								v87 = add64(splat64(a1 as u64), cat_w(v85, R([vdupq_n_u32(0); 2])));
								{ let i = words2(v85); stj_u64(v68, cat_w(v59, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b16;
							} else {
								break 'b16;
							}
						}
						if v69 {
							v94 = bsl_r(v68, add_r(v36, splat(1u32 as u32)), v36);
							(v35, v36, v37, v38) = (v68, v94, v58, v67);
							continue 'l3;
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
	} else {
		i3906c9c7ad4f1d3a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v18, a1, v22, a3);
		return ;
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i5a9dfbd6cb330e0f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i9ea3b8bc3a96a8d1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `wv_index`, called.
pub(super) unsafe fn i5aeb7e793909466e(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i34f11e61ee891e47(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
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

/// `ukl_blocks`, called.
pub(super) unsafe fn i5afbc820de3b980c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64 + 5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64 + 5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64 + 5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64 + 5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64 + 5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64 + 5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64 + 5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64 + 5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64 + 5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64 + 5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64 + 5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64 + 5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64 + 5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64 + 5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64 + 5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64 + 5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64 + 5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64 + 5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64 + 5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64 + 5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64 + 5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64 + 10752);
	{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v64 as u64) as *mut u8, 168); }
	return ;
}

