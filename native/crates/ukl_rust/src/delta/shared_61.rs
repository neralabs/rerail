//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn i915b0b553718f3ca(cx: Cx) {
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
	let mut v260: R<2>;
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
						v260 = ibf68183e601ebeb9(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v119, v170, v220);
						(((v259 as u64)) as *mut u32).write_unaligned((words2(v260)[last(&v119)] as u32));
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

/// `one_level`, called.
pub(super) unsafe fn i917e9315ddedb1a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v73: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v67: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v106: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v99: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v150: R<2>;
	let mut v156: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v175: bool;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v177: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v15 = false;
	v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((a1 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v31 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v32 = v31.wrapping_sub(1u32);
	v34 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), a2));
	v37 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v3, v34), 1);
	v38 = add_r(a2, splat(1u32 as u32));
	v39 = i051497f9665e3d26(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v20, v32);
	(v41, v42) = (v3, a2);
	'l1: loop {
		'b6: {
			v43 = any(&v41);
			if v43 {
				'b7: {
					v45 = cgt_r(v42, splat(0u32 as u32));
					v46 = v45;
					v47 = and_r(v41, v46);
					v48 = any(&v47);
					if v48 {
						v53 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), sub_r(v42, splat(1u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v47, v53), 1);
						v57 = i47351e787bc3a34b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v47, a0, v39, v32, v56, v37);
						v58 = bsl_r(v47, v57, v45);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v45;
						break 'b7;
					}
				}
				v62 = v61;
				v63 = and_r(v41, v62);
				v64 = any(&v63);
				if v64 {
					v67 = bsl_r(v63, sub_r(v42, splat(1u32 as u32)), v42);
					(v41, v42) = (v63, v67);
					continue 'l1;
				} else {
					(v70, v71, v72) = (v3, v38, splat(v10 as u32));
					break 'b6;
				}
			} else {
				(v70, v71, v72) = (v3, v38, splat(v10 as u32));
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v73 = any(&v70);
				if v73 {
					'b15: {
						v76 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v77 = bsl_r(v70, splat(v76 as u32), v72);
						v78 = clt_r(v71, v77);
						v79 = v78;
						v80 = and_r(v70, v79);
						v81 = any(&v80);
						if v81 {
							v85 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v71));
							v88 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v80, v85), 1);
							v89 = i47351e787bc3a34b(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v80, a0, v39, v32, v88, v37);
							v90 = bsl_r(v80, v89, v78);
							v93 = v90;
							break 'b15;
						} else {
							v93 = v78;
							break 'b15;
						}
					}
					v94 = v93;
					v95 = and_r(v70, v94);
					v96 = any(&v95);
					if v96 {
						v99 = bsl_r(v95, add_r(v71, splat(1u32 as u32)), v71);
						(v70, v71, v72) = (v95, v99, v77);
						continue 'l6;
					} else {
						(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v102, v103, v104, v105) = (v3, v42, splat(if v15 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v106 = any(&v102);
					if v106 {
						v114 = clt_r(v103, v71);
						v115 = and_r(v102, v114);
						v116 = any(&v115);
						if v116 {
							v119 = cne_r(v103, a2);
							v120 = v119;
							v121 = and_r(v115, v120);
							v123 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v103));
							v126 = ld_u32(base_on(&v121, 0u64.wrapping_add((v21 as u64))), ix_on(v121, v123), 1);
							v129 = and_r(v119, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v115, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v104);
							v132 = orr_r(v105, v130);
							v133 = bic_r(v115, v132);
							v134 = any(&v133);
							if v134 {
								v138 = bsl_r(v133, add_r(v103, splat(1u32 as u32)), v103);
								(v102, v103, v104, v105) = (v133, v138, v131, v132);
								continue 'l14;
							} else {
								(v108, v109) = (v132, v131);
								break 'b22;
							}
						} else {
							(v108, v109) = (v105, v104);
							break 'b22;
						}
					} else {
						(v108, v109) = (v105, v104);
						break 'b22;
					}
				}
				'b28: {
					v110 = bic_r(v3, v108);
					v111 = any(&v110);
					if v111 {
						v141 = fla(cx.fp as u64 + 10240, 352);
						v142 = fla(cx.fp as u64 + 21504, 352);
						i3be17c666a13ba79(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, a0, v27, v29, v37, v39, v32);
						v144 = fla(cx.fp as u64 + 64000, 352);
						cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 64000), &v110, 352);
						cpyb((cx.fp as u64 + 10240), (cx.fp as u64 + 21504), &v110, 352);
						v147 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v110, v141);
						(v152, v153, v154, v155) = (v110, v147, v108, v109);
						'l27: loop {
							'b33: {
								v156 = any(&v152);
								if v156 {
									v164 = cne_r(v153, splat(4294967295u32 as u32));
									v165 = and_r(v152, v164);
									v166 = any(&v165);
									if v166 {
										v169 = ifef6999b6163784d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v165, a0, v27, v153, v32);
										(v172, v173, v174) = (v165, v42, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v175 = any(&v172);
												if v175 {
													v187 = clt_r(v173, v71);
													v190 = and_r(v187, ceq_r(v174, R([vdupq_n_u32(0); 2])));
													v191 = and_r(v172, v190);
													v192 = any(&v191);
													if v192 {
														'b44: {
															v195 = mul_r(splat(4u32 as u32), v173);
															v196 = add_r(splat(v25 as u32), v195);
															v199 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v191, v196), 1);
															v200 = cne_r(v199, splat(1u32 as u32));
															v201 = v200;
															v202 = and_r(v191, v201);
															v203 = any(&v202);
															if v203 {
																v206 = add_r(splat(v23 as u32), v195);
																v209 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v202, v206), 1);
																v210 = ic45e006aba286ce9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v202, a0, v209, v32);
																v212 = bsl_r(v202, eq64(v210, v169), v200);
																v215 = v212;
																break 'b44;
															} else {
																v215 = v200;
																break 'b44;
															}
														}
														v216 = bsl_r(v191, v215, v174);
														v217 = bic_r(v191, v154);
														v218 = any(&v217);
														if v218 {
															v221 = bsl_r(v217, add_r(v173, splat(1u32 as u32)), v173);
															(v172, v173, v174) = (v217, v221, v216);
															continue 'l34;
														} else {
															v177 = v216;
															break 'b39;
														}
													} else {
														v177 = v174;
														break 'b39;
													}
												} else {
													v177 = v174;
													break 'b39;
												}
											}
											v178 = bic_r(v165, v154);
											v180 = ceq_r(v177, R([vdupq_n_u32(0); 2]));
											v181 = and_r(v178, v180);
											v182 = bsl_r(v181, splat(if false { u32::MAX } else { 0 }), v155);
											v183 = orr_r(v154, v181);
											v184 = bic_r(v165, v183);
											v185 = any(&v184);
											if v185 {
												v224 = i65b6e6e44dd1f16a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v184, v141);
												v225 = bsl_r(v184, v224, v153);
												(v152, v153, v154, v155) = (v184, v225, v183, v182);
												continue 'l27;
											} else {
												(v158, v159) = (v183, v182);
												break 'b33;
											}
										}
									} else {
										(v158, v159) = (v154, v155);
										break 'b33;
									}
								} else {
									(v158, v159) = (v154, v155);
									break 'b33;
								}
							}
							v160 = bic_r(v110, v158);
							v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v159);
							v150 = v161;
							break 'b28;
						}
					} else {
						v150 = v109;
						break 'b28;
					}
				}
				return v150;
			}
		}
	}
}

/// `merge_xpasses_again`'s chunk of every lane.
pub(super) unsafe fn i919da5ea3fcc5b05(cx: Cx) {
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
	i2ed3e492ba66a392(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_columns`, called.
pub(super) unsafe fn i91ac9d308a62940d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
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
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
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
			v30 = lda_u32(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i62aec9a94da93022(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i91d0881b6bd0657c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `sort_items`, called.
pub(super) unsafe fn i9257fc8bc44d53ae(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64) -> R<2> {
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
				v29 = i239fa24b3b11a4e5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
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
				v67 = lda_u32(add64(a0, splat64(204u64 as u64)), v45);
				v68 = bsl_r(v45, v67, splat(v44 as u32));
				v37 = v68;
				break 'b5;
			} else {
				v37 = splat(v44 as u32);
				break 'b5;
			}
		} else {
			v35 = ia7cab78970294f36(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v18, v22, a2);
			v37 = splat(v35 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `sk_remove`, called.
pub(super) unsafe fn i930a3cf9add95bf9(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v50: R<2>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: u64;
	let mut v101: R<4>;
	let mut v102: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v233: R<2>;
	let mut v129: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v130: u64;
	let mut v150: bool;
	let mut v137: u32;
	let mut v152: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v164: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v176: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v186: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v230: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v201: R<2>;
	let mut v202: u64;
	let mut v204: R<4>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<2, 4>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			i6138a34b74782fe1(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				i6ae04b051136b954(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					ife830f3f4302fd7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = i4e545583fdcb949f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v137 = v129.wrapping_add(1u32);
											if v89 {
												if ((v137 < 256u32)) {
													v129 = v137;
													continue 'l24;
												} else {
													(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
													break 'b25;
												}
											} else {
												(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
												break 'b25;
											}
										} else {
											(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
											break 'b25;
										}
									}
								} else {
									(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v150 = any(&v145);
								if v150 {
									v152 = cat_w(v146, R([vdupq_n_u32(0); 2]));
									v154 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v156 = lt64(v152, splat64(v154 as u64));
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										'b39: {
											v161 = a0.wrapping_add(1360u64);
											v164 = add64(splat64(v161 as u64), mul64(cat_w(v146, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
											v166 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v146), 16);
											v168 = ge64s(splat64((0i64 as i64) as u64), v166);
											v169 = and_r(v157, v168);
											v170 = bic_r(v157, v169);
											v171 = bic_r(v170, v87);
											v172 = any(&v171);
											if v172 {
												v176 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v171, v146), 16);
												v178 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v171, 0u64, 0u32, v176);
												v179 = bsl_w(v171, v178, v147);
												v181 = v179;
												v184 = bsl_r(v171, (lo::<2, 4>(shr64(v181, (56u64 as u32) % 64))), v148);
												v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v195, v196, v197) = (v171, v186, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v198 = any(&v195);
														if v198 {
															v214 = eq64(and_r(v196, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v215 = and_r(v195, v214);
															v216 = any(&v215);
															if v216 {
																v220 = bsl_w(v215, shl64(v196, (1u64 as u32) % 64), v196);
																v222 = bsl_r(v215, add_r(v197, splat(1u32 as u32)), v197);
																(v195, v196, v197) = (v215, v220, v222);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v201 = bsl_r(v171, add_r(v197, splat(1u32 as u32)), v149);
													v202 = a0.wrapping_add(80u64);
													v204 = add64(splat64(v202 as u64), cat_w(v184, R([vdupq_n_u32(0); 2])));
													v205 = ld_u8((0u64.wrapping_add((v202 as u64))) as *const u8, ix_on(v171, v184), 1);
													v208 = cgt_r(v201, v205);
													v209 = and_r(v171, v208);
													v210 = any(&v209);
													if v210 {
														{ let i = words2(v184); stj_u8(v209, and_r(v201, splat(0xff)), |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													} else {
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													}
												}
											} else {
												(v189, v190, v191) = (v147, v148, v149);
												break 'b39;
											}
										}
										v192 = bic_r(v157, v87);
										v193 = any(&v192);
										if v193 {
											v230 = bsl_r(v192, add_r(v146, splat(1u32 as u32)), v146);
											(v145, v146, v147, v148, v149) = (v192, v230, v189, v190, v191);
											continue 'l25;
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
					} else {
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words2(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 2])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = id14e11fdca2fcf95(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words2(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `order_passes_items_inner`, called.
pub(super) unsafe fn i933539464b2d4367(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i844fcb98eb031045(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_stats`'s chunk of every lane.
pub(super) unsafe fn i936c1228fb7b37d5(cx: Cx) {
	let mut v10: R<2>;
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
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u32;
	let mut v56: i64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v105: u32;
	let mut v86: u32;
	let mut v91: u32;
	let mut v109: u32;
	let mut v113: u64;
	let mut v116: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v130: u64;
	let mut v135: u32;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v147: u32;
	let mut v148: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v155: u32;
	let mut v157: R<2>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<4>;
	let mut v177: R<4>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v167: u32;
	let mut v161: i32;
	let mut v163: R<2>;
	let mut v190: R<4>;
	let mut v194: R<4>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<4>;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v221: R<4>;
	let mut v225: R<4>;
	let mut v229: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<4>;
	let mut v241: u64;
	let mut v244: R<4>;
	let mut v246: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v267: R<4>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: R<2>;
	let mut v273: R<4>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v254: R<4>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v292: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v325: R<4>;
	let mut v326: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: bool;
	let mut v330: R<4>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: u32;
	let mut v382: R<4>;
	let mut v383: u32;
	let mut v384: R<4>;
	let mut v347: R<4>;
	let mut v348: R<4>;
	let mut v351: R<4>;
	let mut v385: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v390: R<2>;
	let mut v392: R<4>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<4>;
	let mut v402: u32;
	let mut v352: bool;
	let mut v406: bool;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v359: R<4>;
	let mut v362: R<4>;
	let mut v413: R<4>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v476: R<4>;
	let mut v477: u32;
	let mut v478: R<4>;
	let mut v417: R<2>;
	let mut v420: R<4>;
	let mut v423: R<2>;
	let mut v426: R<4>;
	let mut v379: R<2>;
	let mut v479: R<2>;
	let mut v480: u32;
	let mut v481: R<2>;
	let mut v484: R<2>;
	let mut v486: R<4>;
	let mut v488: R<4>;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v495: R<4>;
	let mut v496: u32;
	let mut v434: u32;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u64;
	let mut v443: u64;
	let mut v444: u32;
	let mut v463: u64;
	let mut v506: R<4>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v445: u32;
	let mut v450: u32;
	let mut v452: u64;
	let mut v456: u32;
	let mut v458: u64;
	let mut v459: i64;
	let mut v507: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v513: R<2>;
	let mut v516: R<4>;
	let mut v519: R<2>;
	let mut v522: R<4>;
	let mut v468: u64;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: u32;
	let mut v580: R<4>;
	let mut v581: R<2>;
	let mut v530: u32;
	let mut v532: u64;
	let mut v534: u32;
	let mut v536: u64;
	let mut v469: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v559: u64;
	let mut v541: u32;
	let mut v546: u32;
	let mut v548: u64;
	let mut v552: u32;
	let mut v554: u64;
	let mut v555: i64;
	let mut v564: u64;
	let mut v565: u32;
	'b5: {
		v10 = R([vdupq_n_u32(u32::MAX); 2]);
		v11 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(3) as u64);
		v15 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 528);
		v45 = 0u32;
		v56 = 0i64;
		v59 = 0u64;
		v62 = (((v14.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v14.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v38 != 0)) {
			v68 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v72 = (((v38.wrapping_add((((v39 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v68 >= v72)) {
				return;
			} else {
				v77 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v82 = (((v38.wrapping_add((((v39.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v77 >= v82)) {
					return;
				} else {
					v86 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v91 = (((v38.wrapping_add((((v39.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v86 >= v91)) {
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
	v96 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v97 = iota(cx.lid0);
	v98 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v99 = (cx.fp as u64 + 16896);
	v100 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v11, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37);
	v102 = (cx.fp as u64 + 79872);
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v100 as u64) as *mut u8, 176); }
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v99 as u64) as *mut u8, 176); }
	v105 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v96);
	if ((v105 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v109 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v16, v14, v105);
			v113 = v12.wrapping_add((((v105.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v116 = v13.wrapping_add(((v105.wrapping_mul(v64) as u64)));
			v122 = ((v105.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v123 = v15.wrapping_add(v122);
			v124 = v16.wrapping_add(v122);
			v125 = v96.wrapping_sub(v109);
			v127 = ceq_r(v97, splat(0u32 as u32));
			v128 = any(&v127);
			if v128 {
				'b17: {
					v130 = v43.wrapping_add(0u64);
					v135 = (((v123.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v136 = (v125 >= v135);
					if v136 {
						v150 = splat(if v136 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v147 = (((v124.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v148 = (v147 != 0u32);
							if v148 {
								v159 = splat(if v148 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v155 = (((v124.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v157 = bsl_r(v127, splat(if ((v155 != 0u32)) { u32::MAX } else { 0 }), splat(if v148 { u32::MAX } else { 0 }));
								v159 = v157;
								break 'b24;
							}
						}
						v161 = (words2(and_r(v159, splat(1)))[first(&v127)] as i32);
						v163 = bsl_r(v127, splat(if ((v161 != 0)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v150 = v163;
						break 'b17;
					}
				}
				'b27: {
					v151 = (words2(v150)[first(&v127)] != 0);
					if v151 {
						v167 = 1u32;
						break 'b27;
					} else {
						v167 = 0u32;
						break 'b27;
					}
				}
				(((v130 as u64)) as *mut u32).write_unaligned(v167);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v141 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v142 = (v141 != 0u32);
		if v142 {
			return;
		} else {
			'b28: {
				v171 = fla(cx.fp as u64 + 29184, 208);
				v172 = fla(cx.fp as u64 + 35840, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v113, v116, false);
				v174 = fla(cx.fp as u64 + 82432, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 82432), &v10, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v10, 208);
				v177 = fla(cx.fp as u64 + 42496, 64);
				v178 = v113.wrapping_add(4u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v179);
				v181 = fla(cx.fp as u64 + 29388, 208);
				v182 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v183 = fla(cx.fp as u64 + 44544, 64);
				v185 = splat(if ((v180 == v180)) { u32::MAX } else { 0 });
				v186 = bic_r(v10, v185);
				v187 = any(&v186);
				if v187 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v180 as u64), v182);
					v190 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v10, 64);
					break 'b28;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v180, v182);
					v194 = fla(cx.fp as u64 + 66048, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 66048), &v10, 64);
					break 'b28;
				}
			}
			'b31: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v10, 64);
				v198 = (((v178 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v198);
				v200 = fla(cx.fp as u64 + 46848, 104);
				v202 = (((v113.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v99, v202);
				v204 = fla(cx.fp as u64 + 62976, 64);
				cpyb((cx.fp as u64 + 62976), (cx.fp as u64 + 42496), &v10, 64);
				v206 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 64);
				v208 = lda_u32(add64(v206, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v209 = fla(cx.fp as u64 + 50176, 104);
				v211 = splat(if ((v203 == v203)) { u32::MAX } else { 0 });
				v212 = bic_r(v10, v211);
				v213 = (l64(v171)[first(&v10)] as u64);
				v215 = eq64(v171, splat64(v213 as u64));
				v216 = bic_r(v10, v215);
				v217 = orr_r(v212, v216);
				v218 = any(&v217);
				if v218 {
					i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, splat64(v203 as u64), v171, v208);
					v221 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v10, 104);
					break 'b31;
				} else {
					i06ae8b7b2a5408dd(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v203, v213, v208);
					v225 = fla(cx.fp as u64 + 88576, 104);
					cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 88576), &v10, 104);
					break 'b31;
				}
			}
			'b34: {
				cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v10, 104);
				v229 = fla(cx.fp as u64 + 53504, 280);
				v231 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v232 = bic_r(v10, v231);
				v233 = orr_r(v216, v232);
				v234 = any(&v233);
				if v234 {
					ia676fdd944c33950(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v171, splat64(v199 as u64));
					v237 = fla(cx.fp as u64 + 87040, 280);
					cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 87040), &v10, 280);
					break 'b34;
				} else {
					ifedb31f3161a479b(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v10, v213, v199);
					v241 = (cx.fp as u64 + 87040);
					cpy(at((cx.fp as u64 + 53504), iota(0), 280), [(v241 as u64); 8], &v10, 280);
					break 'b34;
				}
			}
			v244 = fla(cx.fp as u64 + 63232, 104);
			cpyb((cx.fp as u64 + 63232), (cx.fp as u64 + 46848), &v10, 104);
			v246 = fla(cx.fp as u64 + 66560, 280);
			cpyb((cx.fp as u64 + 66560), (cx.fp as u64 + 53504), &v10, 280);
			(v249, v250, v251) = (v10, splat(v125 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v252 = any(&v249);
					if v252 {
						v267 = add64(v246, splat64(12u64 as u64));
						v269 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v270 = add64(v267, v269);
						v271 = lda_u32(v270, v249);
						v273 = add64(add64(v246, splat64(24u64 as u64)), v269);
						v274 = lda_u32(v273, v249);
						v277 = cge_r(v250, mul_r(v271, v274));
						v278 = and_r(v249, v277);
						v279 = any(&v278);
						if v279 {
							v282 = lda_u32(v270, v278);
							v283 = lda_u32(v273, v278);
							v286 = bsl_r(v278, sub_r(v250, mul_r(v282, v283)), v250);
							v288 = bsl_r(v278, add_r(v251, splat(1u32 as u32)), v251);
							(v249, v250, v251) = (v278, v286, v288);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v254 = add64(v246, splat64(24u64 as u64));
					v256 = mul64(cat_w(v251, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v257 = add64(v254, v256);
					v258 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v259 = { let w0 = words2(v250); let w1 = words2(v258); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v260 = lda_u32(v257, R([vdupq_n_u32(u32::MAX); 2]));
					v261 = { let w0 = words2(v250); let w1 = words2(v260); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v263 = ceq_r(v251, splat(0u32 as u32));
					v264 = bic_r(v10, v263);
					v265 = any(&v263);
					if v265 {
						v292 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v263, add64(v246, splat64(40u64 as u64)));
						v295 = v292;
						break 'b43;
					} else {
						v295 = splat(v45 as u32);
						break 'b43;
					}
				}
				'b46: {
					v296 = any(&v264);
					if v296 {
						v299 = lda_u32(add64(v246, v256), v264);
						v301 = add_r(add_r(v299, splat(40u32 as u32)), splat(0u32 as u32));
						v304 = ld_u32((0u64.wrapping_add((v199 as u64))) as *const u8, ix_on(v264, v301), 1);
						v305 = bsl_r(v264, v304, v295);
						v308 = v305;
						break 'b46;
					} else {
						v308 = v295;
						break 'b46;
					}
				}
				v310 = mul_r(add_r(v261, splat(1u32 as u32)), splat(1024u32 as u32));
				v312 = clt_r(v310, v308);
				v313 = bic_r(v10, v312);
				v314 = bsl_r(v313, v308, v310);
				v315 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v317 = add_r(mul_r(v261, splat(1024u32 as u32)), v97);
				(v319, v320, v321, v322, v323, v324, v325) = (v10, v317, splat64(v56 as u64), splat64((9223372036854775807i64 as i64) as u64), splat64(v56 as u64), splat64(v315 as u64), splat64(v56 as u64));
				'l47: loop {
					'b52: {
						v326 = any(&v319);
						if v326 {
							v336 = clt_r(v320, v314);
							v337 = and_r(v319, v336);
							v338 = any(&v337);
							if v338 {
								'b56: {
									v341 = and_r(v337, v263);
									v342 = bic_r(v337, v263);
									v343 = any(&v341);
									if v343 {
										v347 = ie3d4d980cceee71a(Cx { fp: cx.fp.wrapping_add(79872), ..cx }, v341, add64(v246, splat64(40u64 as u64)), v320, v259);
										v348 = bsl_w(v341, v347, v321);
										v351 = v348;
										break 'b56;
									} else {
										v351 = v321;
										break 'b56;
									}
								}
								'b63: {
									v352 = any(&v342);
									if v352 {
										v355 = lda_u32(add64(v246, v256), v342);
										v357 = i1873844df6cacb3c(Cx { fp: cx.fp.wrapping_add(81408), ..cx }, v342, splat64(v199 as u64), add_r(v355, splat(40u32 as u32)), v320, v259);
										v359 = bsl_w(v342, v357, v351);
										v362 = v359;
										break 'b63;
									} else {
										v362 = v351;
										break 'b63;
									}
								}
								v364 = lt64s(v362, v322);
								v365 = and_r(v337, v364);
								v366 = bic_r(v337, v364);
								v368 = bsl_w(v366, v322, bsl_w(v365, v362, v323));
								v369 = bsl_w(v337, v368, v322);
								v371 = lt64s(v324, v362);
								v372 = and_r(v337, v371);
								v373 = bic_r(v337, v371);
								v375 = bsl_w(v373, v324, bsl_w(v372, v362, v325));
								v376 = bsl_w(v337, v375, v324);
								if v338 {
									v379 = bsl_r(v337, add_r(v320, splat(v98 as u32)), v320);
									(v319, v320, v321, v322, v323, v324, v325) = (v337, v379, v362, v369, v368, v376, v375);
									continue 'l47;
								} else {
									(v328, v329) = (v369, v376);
									break 'b52;
								}
							} else {
								(v328, v329) = (v322, v324);
								break 'b52;
							}
						} else {
							(v328, v329) = (v322, v324);
							break 'b52;
						}
					}
					v330 = v328;
					v331 = and_r(v97, splat(7));
					v332 = R(core::array::from_fn(|r| vshlq_u32(v97.0[r], vdupq_n_s32(-3))));
					v333 = v98.checked_div(8u32).unwrap_or(0);
					(v382, v383, v384) = (v330, 1u32, splat64(v59 as u64));
					'l55: loop {
						v385 = lo::<2, 4>(v382);
						v386 = (v383 & 7u32);
						v387 = { let v = words2(v385); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v390 = { let v = words2((lo::<2, 4>(shr64(v382, (32u64 as u32) % 64)))); let l = words2(splat(v386 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v392 = shl64(cat_w(v390, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v394 = orr_r(v392, cat_w(v387, R([vdupq_n_u32(0); 2])));
						v395 = v382;
						v398 = lt64s(v395, v394);
						v399 = bic_r(v10, v398);
						v401 = bsl_w(v399, v394, bsl_w(v398, v382, v384));
						v402 = v383.wrapping_shl(1u32 as u32);
						if ((v402 < 8u32)) {
							(v382, v383, v384) = (v401, v402, v401);
							continue 'l55;
						} else {
							'b64: {
								v406 = (v333 <= 1u32);
								if v406 {
									v413 = v401;
									break 'b64;
								} else {
									'b70: {
										v410 = ceq_r(v331, splat(0u32 as u32));
										v411 = any(&v410);
										if v411 {
											v417 = mul_r(splat(2u32 as u32), v332);
											v420 = add64(splat64(v44 as u64), mul64(cat_w(v417, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v417); stj_u32(v410, (lo::<2, 4>(v401)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v423 = add_r(v417, splat(1u32 as u32));
											v426 = add64(splat64(v44 as u64), mul64(cat_w(v423, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v423); stj_u32(v410, (lo::<2, 4>(shr64(v401, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v434 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v436 = ((v434 as u64)).wrapping_shl(32u64 as u32);
										v438 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v440 = (v436 | ((v438 as u64)));
										if ((1u32 < v333)) {
											(v443, v444) = (v440, 1u32);
											'l77: loop {
												'b87: {
													v445 = 2u32.wrapping_mul(v444);
													v450 = (((v44.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v452 = ((v450 as u64)).wrapping_shl(32u64 as u32);
													v456 = (((v44.wrapping_add((((v445 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v458 = (v452 | ((v456 as u64)));
													v459 = (v443 as i64);
													if ((v459 < ((v458 as i64)))) {
														v468 = v443;
														break 'b87;
													} else {
														v468 = v458;
														break 'b87;
													}
												}
												v469 = v444.wrapping_add(1u32);
												if ((v469 < v333)) {
													(v443, v444) = (v468, v469);
													continue 'l77;
												} else {
													v463 = v468;
													break 'b78;
												}
											}
										} else {
											v463 = v440;
											break 'b78;
										}
									}
									v413 = splat64(v463 as u64);
									break 'b64;
								}
							}
							v414 = v413;
							v415 = v329;
							(v476, v477, v478) = (v415, 1u32, splat64(v59 as u64));
							'l69: loop {
								v479 = lo::<2, 4>(v476);
								v480 = (v477 & 7u32);
								v481 = { let v = words2(v479); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v484 = { let v = words2((lo::<2, 4>(shr64(v476, (32u64 as u32) % 64)))); let l = words2(splat(v480 as u32)); let b = bits(&v10); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v486 = shl64(cat_w(v484, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v488 = orr_r(v486, cat_w(v481, R([vdupq_n_u32(0); 2])));
								v489 = v476;
								v492 = lt64s(v489, v488);
								v493 = bic_r(v10, v492);
								v495 = bsl_w(v493, v476, bsl_w(v492, v488, v478));
								v496 = v477.wrapping_shl(1u32 as u32);
								if ((v496 < 8u32)) {
									(v476, v477, v478) = (v495, v496, v495);
									continue 'l69;
								} else {
									'b79: {
										if v406 {
											v506 = v495;
											break 'b79;
										} else {
											'b86: {
												v503 = ceq_r(v331, splat(0u32 as u32));
												v504 = any(&v503);
												if v504 {
													v513 = mul_r(splat(2u32 as u32), v332);
													v516 = add64(splat64(v44 as u64), mul64(cat_w(v513, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v513); stj_u32(v503, (lo::<2, 4>(v495)), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v519 = add_r(v513, splat(1u32 as u32));
													v522 = add64(splat64(v44 as u64), mul64(cat_w(v519, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v519); stj_u32(v503, (lo::<2, 4>(shr64(v495, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v530 = (((v44.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v532 = ((v530 as u64)).wrapping_shl(32u64 as u32);
												v534 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v536 = (v532 | ((v534 as u64)));
												if ((1u32 < v333)) {
													(v539, v540) = (v536, 1u32);
													'l92: loop {
														'b96: {
															v541 = 2u32.wrapping_mul(v540);
															v546 = (((v44.wrapping_add((((v541.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v548 = ((v546 as u64)).wrapping_shl(32u64 as u32);
															v552 = (((v44.wrapping_add((((v541 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v554 = (v548 | ((v552 as u64)));
															v555 = (v539 as i64);
															if ((v555 < ((v554 as i64)))) {
																v564 = v554;
																break 'b96;
															} else {
																v564 = v539;
																break 'b96;
															}
														}
														v565 = v540.wrapping_add(1u32);
														if ((v565 < v333)) {
															(v539, v540) = (v564, v565);
															continue 'l92;
														} else {
															v559 = v564;
															break 'b93;
														}
													}
												} else {
													v559 = v536;
													break 'b93;
												}
											}
											v506 = splat64(v559 as u64);
											break 'b79;
										}
									}
									v507 = v506;
									v509 = cne_r(v97, splat(0u32 as u32));
									v510 = bic_r(v10, v509);
									v511 = any(&v510);
									if v511 {
										v572 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v573 = fla(cx.fp as u64 + 63248, 104);
										v574 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										v575 = 16u32.wrapping_mul(v125);
										sta_u64(add64(v572, cat_w(add_r(v574, splat(v575 as u32)), R([vdupq_n_u32(0); 2]))), v510, v414);
										v580 = ld_u64(((cx.fp as u64 + 63232)) as *const u8, iota(0), 104);
										v581 = ld_u32(((cx.fp as u64 + 63248)) as *const u8, iota(0), 104);
										sta_u64(add64(v580, cat_w(add_r(add_r(v581, splat(v575 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v510, v507);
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

/// `merge_seal_inner`, called.
pub(super) unsafe fn i938f0a7b1164db9c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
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
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: u64;
	let mut v168: u64;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: u64;
	let mut v183: R<4>;
	let mut v185: R<2>;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7936);
	v53 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 55296);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v9, v87);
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
		v98 = and_r(v9, v97);
		v99 = bic_r(v9, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v111 = fla(cx.fp as u64 + 19968, 208);
				v112 = fla(cx.fp as u64 + 26624, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v66, v69, false);
				v114 = fla(cx.fp as u64 + 57856, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 57856), &v99, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v99, 208);
				v117 = fla(cx.fp as u64 + 33280, 64);
				v118 = v66.wrapping_add(4u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v119);
				v121 = fla(cx.fp as u64 + 20172, 208);
				v122 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v123 = fla(cx.fp as u64 + 35328, 64);
				v125 = splat(if ((v120 == v120)) { u32::MAX } else { 0 });
				v126 = bic_r(v99, v125);
				v127 = any(&v126);
				if v127 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, splat64(v120 as u64), v122);
					v131 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v120, v122);
					v135 = fla(cx.fp as u64 + 41472, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 41472), &v99, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v99, 64);
				v139 = (((v118 as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v52, v139);
				v141 = fla(cx.fp as u64 + 38400, 64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v143 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(8u64 as u64)), v99);
				v148 = ceq_r(cne_r(v145, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v149 = and_r(v99, v148);
				v150 = any(&v149);
				if v150 {
					i116d73269f23a88a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v149, v111, v140);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				i85606d2e896101c6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v99, v111, v117, v140, 0u64);
				cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
				v157 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
				v159 = lda_u32(add64(v157, splat64(8u64 as u64)), v99);
				v162 = ceq_r(cne_r(v159, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
				v163 = and_r(v99, v162);
				v164 = any(&v163);
				if v164 {
					v166 = v77.wrapping_add(372u64);
					v168 = (((v140.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
					(((v166 as u64)) as *mut u32).write_unaligned(((v168 as u32)));
					break 'b19;
				} else {
					break 'b19;
				}
			}
			cpyb((cx.fp as u64 + 38400), (cx.fp as u64 + 33280), &v99, 64);
			v174 = ld_u64(((cx.fp as u64 + 38400)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(8u64 as u64)), v99);
			v178 = cne_r(v176, splat(0u32 as u32));
			v179 = and_r(v99, v178);
			v180 = any(&v179);
			if v180 {
				v182 = v77.wrapping_add(360u64);
				v183 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
				v185 = lda_u32(add64(v183, splat64(8u64 as u64)), v179);
				(((v182 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v185))[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_passes_items_n`, called.
pub(super) unsafe fn i93985919e8e7f418(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v11: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = fla(cx.fp as u64 + 45056, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		} else {
			ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 28672, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v2, 64);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
	v35 = (((v15 as u64)) as *const u32).read_unaligned();
	v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v35);
	v37 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
	v38 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
	v40 = lda_u32(add64(v37, splat64(12u64 as u64)), v2);
	v42 = clt_r(v40, v38);
	v43 = bic_r(v2, v42);
	return bsl_r(v43, splat(0u32 as u32), v38);
}

/// `wave_head_count`'s chunk of every lane.
pub(super) unsafe fn i93c3a82c2e2b5c3f(cx: Cx) {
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
	ib34098b1e7244040(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_open_inner`, called.
pub(super) unsafe fn i93e9ecb9fc6617cb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v162: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: u64;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v244: u64;
	let mut v245: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	v18 = k;
	v61 = (l64(a3)[first(&v18)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v18, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 39424);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v18)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v18, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v18, v75);
		v77 = bic_r(v18, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				'b13: {
					v142 = lda_u32(add64(v90, splat64(12u64 as u64)), v138);
					v143 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v67, v142);
					v145 = lda_u32(add64(v96, splat64(4u64 as u64)), v138);
					v147 = cne_r(v145, splat(0u32 as u32));
					v148 = and_r(v138, v147);
					v149 = any(&v148);
					if v149 {
						sta_u32(add64(v143, splat64(320u64 as u64)), v148, splat(0u32 as u32));
						sta_u32(add64(v143, splat64(324u64 as u64)), v148, splat(0u32 as u32));
						sta_u64(add64(v143, splat64(328u64 as u64)), v148, splat64(0u64 as u64));
						sta_u64(add64(v143, splat64(336u64 as u64)), v148, splat64(0u64 as u64));
						sta_u64(add64(v143, splat64(344u64 as u64)), v148, splat64(0u64 as u64));
						v162 = add64(v143, splat64(352u64 as u64));
						v164 = lda_u32(add64(v96, splat64(12u64 as u64)), v148);
						v166 = cne_r(v164, splat(0u32 as u32));
						v167 = bic_r(v148, v166);
						sta_u32(v162, v148, bsl_r(v167, splat(0u32 as u32), splat(1u32 as u32)));
						sta_u32(add64(v143, splat64(356u64 as u64)), v148, splat(0u32 as u32));
						sta_u32(add64(v143, splat64(360u64 as u64)), v148, splat(0u32 as u32));
						v174 = add64(v143, splat64(364u64 as u64));
						v176 = lda_u32(add64(v96, splat64(8u64 as u64)), v148);
						v178 = ceq_r(v176, splat(1u32 as u32));
						v179 = bic_r(v148, v178);
						sta_u32(v174, v148, bsl_r(v179, splat(1u32 as u32), splat(0u32 as u32)));
						sta_u32(add64(v143, splat64(368u64 as u64)), v148, splat(0u32 as u32));
						sta_u32(add64(v143, splat64(372u64 as u64)), v148, splat(0u32 as u32));
						(v221, v222) = (v148, splat(0u32 as u32));
						'l12: loop {
							v223 = any(&v221);
							if v223 {
								v226 = clt_r(v222, splat(16u32 as u32));
								v227 = and_r(v221, v226);
								v228 = any(&v227);
								if v228 {
									sta_u32(add64(v143, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v222)), R([vdupq_n_u32(0); 2]))), v227, splat(0u32 as u32));
									v236 = bic_r(v227, v137);
									v237 = any(&v236);
									if v237 {
										v241 = bsl_r(v236, add_r(v222, splat(1u32 as u32)), v222);
										(v221, v222) = (v236, v241);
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
				v189 = lda_u32(add64(v90, splat64(0u64 as u64)), v138);
				v190 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v67, v189);
				v192 = lda_u32(add64(v96, splat64(8u64 as u64)), v138);
				v194 = lda_u32(add64(v90, splat64(4u64 as u64)), v138);
				v195 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v67, v194);
				v197 = lda_u32(add64(v90, splat64(20u64 as u64)), v138);
				v198 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v67, v197);
				v199 = (l64(v190)[first(&v138)] as u64);
				v200 = (l64(v195)[first(&v138)] as u64);
				v201 = (l64(v143)[first(&v138)] as u64);
				v202 = (l64(v198)[first(&v138)] as u64);
				v203 = (words2(v192)[first(&v138)] as u32);
				v204 = i09604e20e3a09635(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v199, v200, v201, v202, v203);
				v206 = lda_u32(add64(v190, splat64(496u64 as u64)), v138);
				v207 = add_r(splat(4u32 as u32), v206);
				v211 = cat_w(add_r(splat(384u32 as u32), mul_r(mul_r(splat(4u32 as u32), v207), splat(v204 as u32))), R([vdupq_n_u32(0); 2]));
				v212 = (l64(v106)[first(&v138)] as u64);
				v213 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, v212, 2u32, v211);
				v215 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
				v216 = and_r(v138, v215);
				v217 = orr_r(v137, v216);
				v218 = bic_r(v138, v217);
				v219 = any(&v218);
				if v219 {
					v244 = (l64(v106)[first(&v218)] as u64);
					v245 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v218, v244, 4u32, 384u64);
					if ((!v245)) {
						return ;
					} else {
						if v219 {
							v252 = lda_u32(add64(v90, splat64(8u64 as u64)), v218);
							v253 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v218, v67, v252);
							v255 = lda_u32(add64(v90, splat64(16u64 as u64)), v218);
							v256 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v218, v67, v255);
							sta_u32(add64(v253, splat64(320u64 as u64)), v218, splat(v204 as u32));
							sta_u32(add64(v253, splat64(324u64 as u64)), v218, v207);
							sta_u32(add64(v256, splat64(320u64 as u64)), v218, splat(0u32 as u32));
							sta_u32(add64(v256, splat64(324u64 as u64)), v218, v207);
							return ;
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
	} else {
		iea2cd89851ba0f77(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

