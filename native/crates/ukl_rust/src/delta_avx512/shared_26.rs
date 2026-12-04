//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `house_probe`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3dd7d3e78a5e5656(cx: Cx) {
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: u64;
	let mut v131: u32;
	let mut v132: bool;
	let mut v146: R<1>;
	let mut v143: u32;
	let mut v144: bool;
	let mut v137: u32;
	let mut v138: bool;
	let mut v147: bool;
	let mut v155: R<1>;
	let mut v151: u32;
	let mut v153: R<1>;
	let mut v167: u64;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v192: u32;
	let mut v194: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: u32;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v163: u32;
	let mut v157: i32;
	let mut v159: R<1>;
	let mut v203: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v205: R<1>;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: u32;
	let mut v228: R<1>;
	let mut v231: u32;
	let mut v238: u32;
	let mut v233: u32;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v277: u64;
	let mut v278: R<1>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v287: u32;
	let mut v288: u32;
	let mut v252: bool;
	let mut v289: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v254: R<1>;
	let mut v255: u32;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v274: R<1>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v324: R<1>;
	let mut v325: u32;
	let mut v338: R<1>;
	let mut v372: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v348: R<2>;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v389: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v353: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v387: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v518: u32;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v398: u32;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v528: R<1>;
	let mut v531: R<2>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v538: u32;
	let mut v546: u32;
	let mut v581: R<2>;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v585: u32;
	let mut v434: R<1>;
	let mut v435: u32;
	let mut v448: R<1>;
	let mut v547: u32;
	let mut v548: R<2>;
	let mut v552: u64;
	let mut v553: R<1>;
	let mut v588: u32;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v446: R<1>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v499: u32;
	let mut v474: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v483: R<2>;
	let mut v487: u32;
	let mut v563: u32;
	let mut v463: u32;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v490: u32;
	let mut v491: u32;
	let mut v494: u64;
	let mut v495: u32;
	let mut v497: u32;
	let mut v510: u32;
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
		v43 = (cx.tg as u64 + 0);
		v44 = (cx.tg as u64 + 272);
		v58 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v68 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v64 >= v68)) {
				return;
			} else {
				v73 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v78 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v73 >= v78)) {
					return;
				} else {
					v82 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v87 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v82 >= v87)) {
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
	v92 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v93 = iota(cx.lid0);
	v94 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v95 = (cx.fp as u64 + 16896);
	v96 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v98 = (cx.fp as u64 + 55296);
	{ let f = [(v98 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v96 as u64) as *mut u8, 176); }
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v95 as u64) as *mut u8, 176); }
	v101 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v15, v13, v92);
	if ((v101 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v105 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v15, v13, v101);
			v109 = v11.wrapping_add((((v101.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v112 = v12.wrapping_add(((v101.wrapping_mul(v60) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = v14.wrapping_add(v118);
			v120 = v15.wrapping_add(v118);
			v121 = v92.wrapping_sub(v105);
			v123 = ceq_r(v93, splat(0u32 as u32));
			v124 = any(&v123);
			if v124 {
				'b17: {
					v126 = v43.wrapping_add(0u64);
					v131 = (((v119.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v132 = (v121 >= v131);
					if v132 {
						v146 = splat(if v132 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v143 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v144 = (v143 != 0u32);
							if v144 {
								v155 = splat(if v144 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v151 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v153 = bsl_r(v123, splat(if ((v151 != 0u32)) { u32::MAX } else { 0 }), splat(if v144 { u32::MAX } else { 0 }));
								v155 = v153;
								break 'b24;
							}
						}
						v157 = (words1(and_r(v155, splat(1)))[first(&v123)] as i32);
						v159 = bsl_r(v123, splat(if ((v157 != 0)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
						v146 = v159;
						break 'b17;
					}
				}
				'b26: {
					v147 = (words1(v146)[first(&v123)] != 0);
					if v147 {
						v163 = 1u32;
						break 'b26;
					} else {
						v163 = 0u32;
						break 'b26;
					}
				}
				(((v126 as u64)) as *mut u32).write_unaligned(v163);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v137 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v138 = (v137 != 0u32);
		if v138 {
			return;
		} else {
			v167 = (cx.fp as u64 + 29184);
			{ let f = [(v112 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v167 as u64) as *mut u8, 144); }
			v169 = (cx.fp as u64 + 38656);
			{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v169 as u64) as *mut u8, 176); }
			v172 = (((v109.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v173 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v9, v169, v172);
			v174 = (((v112 as u64)) as *const u64).read_unaligned();
			v176 = v173.wrapping_add(((v174 as u64)));
			v178 = (((v109.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v95, v178);
			v181 = (((v109.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v9, v95, v181);
			v184 = (((v176.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v186 = (((v176.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v188 = splat(if ((v184 < v186)) { u32::MAX } else { 0 });
			v189 = bic_r(v9, v188);
			v190 = if any(&v189) { v186 } else { v184 };
			v192 = (((v182.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v194 = (((v182.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			v196 = splat(if ((v192 < v194)) { u32::MAX } else { 0 });
			v197 = bic_r(v9, v196);
			v198 = if any(&v197) { v194 } else { v192 };
			(v200, v201, v202) = (v9, v93, splat(0u32 as u32));
			'l25: loop {
				'b31: {
					v203 = any(&v200);
					if v203 {
						v212 = clt_r(v201, splat(v190 as u32));
						v213 = and_r(v200, v212);
						v214 = any(&v213);
						if v214 {
							v217 = (cx.fp as u64 + 29192);
							v218 = (((v217 as u64)) as *const u32).read_unaligned();
							v219 = ie55fd7e814bd1707(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v213, splat64(v95 as u64), splat64(v179 as u64), splat64(v182 as u64), splat(v198 as u32), v218, v201);
							v220 = v219;
							v221 = bic_r(v213, v220);
							v224 = bsl_r(v213, add_r(v202, bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32))), v202);
							if v214 {
								v228 = bsl_r(v213, add_r(v201, splat(v94 as u32)), v201);
								(v200, v201, v202) = (v213, v228, v224);
								continue 'l25;
							} else {
								v205 = v224;
								break 'b31;
							}
						} else {
							v205 = v202;
							break 'b31;
						}
					} else {
						v205 = v202;
						break 'b31;
					}
				}
				'b36: {
					v206 = and_r(v93, splat(15));
					v207 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-4))));
					v208 = v94.checked_div(16u32).unwrap_or(0);
					if ((v208 <= 1u32)) {
						v231 = { let v = words1(v205); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v238 = v231;
						break 'b36;
					} else {
						'b41: {
							v233 = { let v = words1(v205); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v235 = ceq_r(v206, splat(0u32 as u32));
							v236 = any(&v235);
							if v236 {
								{ let i = words1(v207); stj_u32(v235, splat(v233 as u32), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						v247 = fla(cx.fp as u64 + 40448, 4);
						{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 40448)) as *mut u32).add(16 * r), v.0[r]); } }
						(v250, v251) = (v9, v206);
						'l43: loop {
							'b51: {
								v252 = any(&v250);
								if v252 {
									v259 = clt_r(v251, splat(v208 as u32));
									v260 = and_r(v250, v259);
									v261 = any(&v260);
									if v261 {
										v267 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v260, v251), 4);
										v268 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
										{ let i = words1(iota(0)); stj_u32(v260, add_r(v268, v267), |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v261 {
											v274 = bsl_r(v260, add_r(v251, splat(16u32 as u32)), v251);
											(v250, v251) = (v260, v274);
											continue 'l43;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								} else {
									break 'b51;
								}
							}
							v254 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
							v255 = { let v = words1(v254); let b = bits(&v9); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v238 = v255;
							break 'b36;
						}
					}
				}
				'b42: {
					if v124 {
						v277 = v44.wrapping_add(0u64);
						v278 = ic7b95621d69f7e22(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v123, splat64(v182 as u64), v238);
						(((v277 as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v123)] as u32));
						break 'b42;
					} else {
						break 'b42;
					}
				}
				v284 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(v286, v287, v288) = (v9, 0u32, 0u32);
				'l44: loop {
					v289 = any(&v286);
					if v289 {
						v292 = splat(if ((v287 < v190)) { u32::MAX } else { 0 });
						v293 = and_r(v286, v292);
						v294 = any(&v293);
						if v294 {
							'b58: {
								v297 = add_r(splat(v287 as u32), v93);
								v298 = clt_r(v297, splat(v190 as u32));
								v299 = v298;
								v300 = and_r(v293, v299);
								v301 = any(&v300);
								if v301 {
									v304 = (cx.fp as u64 + 29192);
									v305 = (((v304 as u64)) as *const u32).read_unaligned();
									v306 = ie55fd7e814bd1707(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v300, splat64(v95 as u64), splat64(v179 as u64), splat64(v182 as u64), splat(v198 as u32), v305, v297);
									v307 = bsl_r(v300, v306, v298);
									v310 = v307;
									break 'b58;
								} else {
									v310 = v298;
									break 'b58;
								}
							}
							'b69: {
								v311 = v310;
								v312 = bic_r(v293, v311);
								v313 = bsl_r(v312, splat(0u32 as u32), splat(1u32 as u32));
								v314 = fla(cx.fp as u64 + 36608, 8);
								v315 = and_r(v93, splat(15));
								v316 = R(core::array::from_fn(|r| vshlq_u32(v93.0[r], vdupq_n_s32(-4))));
								v317 = v94.checked_div(16u32).unwrap_or(0);
								if ((v317 <= 1u32)) {
									'b66: {
										v320 = fla(cx.fp as u64 + 40448, 4);
										{ let i = words1(iota(0)); stj_u32(v293, splat(0u32 as u32), |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										if v294 {
											(v324, v325) = (v313, 1u32);
											'l65: loop {
												v326 = { let v = words1(v324); let l = words1(splat(v325 as u32)); let b = bits(&v293); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
												v327 = iota(cx.lid0 % 32);
												v329 = cge_r(v327, splat(v325 as u32));
												v330 = bic_r(v293, v329);
												v331 = bsl_r(v330, v324, v326);
												v333 = cge_r(v315, splat(v325 as u32));
												v334 = and_r(v293, v333);
												v336 = bsl_r(v334, add_r(v324, v331), v324);
												if v294 {
													v353 = v325.wrapping_shl(1u32 as u32);
													if v294 {
														if ((v353 < 16u32)) {
															(v324, v325) = (v336, v353);
															continue 'l65;
														} else {
															v338 = v336;
															break 'b66;
														}
													} else {
														v338 = v336;
														break 'b66;
													}
												} else {
													v338 = v336;
													break 'b66;
												}
											}
										} else {
											v338 = v313;
											break 'b66;
										}
									}
									v339 = { let v = words1(v338); let l = words1(splat(15u32 as u32)); let b = bits(&v293); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
									{ let i = words1(iota(0)); stj_u32(v293, v339, |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v341 = fla(cx.fp as u64 + 40192, 8);
									{ let i = words1(iota(0)); stj_u32(v293, sub_r(v338, v313), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v344 = fla(cx.fp as u64 + 40196, 8);
									v345 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
									v346 = (((cx.fp as u64 + 40448).wrapping_add(first(&v293) as u64 * 4)) as *const u32).read_unaligned();
									{ let i = words1(iota(0)); stj_u32(v293, splat(v346 as u32), |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v348 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 40192), iota(0), 8), &v293, 8);
									break 'b69;
								} else {
									if v294 {
										'b73: {
											v372 = fla(cx.fp as u64 + 40448, 4);
											if v294 {
												(v375, v376) = (v313, 1u32);
												'l72: loop {
													v377 = { let v = words1(v375); let l = words1(splat(v376 as u32)); let b = bits(&v293); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v378 = iota(cx.lid0 % 32);
													v380 = cge_r(v378, splat(v376 as u32));
													v381 = bic_r(v293, v380);
													v382 = bsl_r(v381, v375, v377);
													v384 = cge_r(v315, splat(v376 as u32));
													v385 = and_r(v293, v384);
													v387 = bsl_r(v385, add_r(v375, v382), v375);
													if v294 {
														v398 = v376.wrapping_shl(1u32 as u32);
														if v294 {
															if ((v398 < 16u32)) {
																(v375, v376) = (v387, v398);
																continue 'l72;
															} else {
																v389 = v387;
																break 'b73;
															}
														} else {
															v389 = v387;
															break 'b73;
														}
													} else {
														v389 = v387;
														break 'b73;
													}
												}
											} else {
												v389 = v313;
												break 'b73;
											}
										}
										'b89: {
											{ let i = words1(iota(0)); stj_u32(v293, v389, |j| (((cx.fp as u64 + 40448)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v392 = ceq_r(v315, splat(15u32 as u32));
											v393 = and_r(v293, v392);
											v394 = any(&v393);
											if v394 {
												v408 = add64(splat64(v43 as u64), mul64(cat_w(v316, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(v316); stj_u32(v393, v409, |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b89;
											} else {
												break 'b89;
											}
										}
										'b124: {
											if ((v317 <= 16u32)) {
												'b114: {
													v417 = clt_r(v315, splat(v317 as u32));
													v418 = and_r(v293, v417);
													v419 = bic_r(v293, v417);
													v423 = ld_u32(base_on(&v418, 0u64.wrapping_add((v43 as u64))), ix_on(v418, v315), 4);
													v424 = bsl_r(v419, splat(0u32 as u32), v423);
													if v294 {
														(v434, v435) = (v424, 1u32);
														'l113: loop {
															v436 = { let v = words1(v434); let l = words1(splat(v435 as u32)); let b = bits(&v293); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v437 = iota(cx.lid0 % 32);
															v439 = cge_r(v437, splat(v435 as u32));
															v440 = bic_r(v293, v439);
															v441 = bsl_r(v440, v434, v436);
															v443 = cge_r(v315, splat(v435 as u32));
															v444 = and_r(v293, v443);
															v446 = bsl_r(v444, add_r(v434, v441), v434);
															if v294 {
																v463 = v435.wrapping_shl(1u32 as u32);
																if v294 {
																	if ((v463 < 16u32)) {
																		(v434, v435) = (v446, v463);
																		continue 'l113;
																	} else {
																		v448 = v446;
																		break 'b114;
																	}
																} else {
																	v448 = v446;
																	break 'b114;
																}
															} else {
																v448 = v446;
																break 'b114;
															}
														}
													} else {
														v448 = v424;
														break 'b114;
													}
												}
												v449 = fla(cx.fp as u64 + 40192, 8);
												v450 = sub_r(v448, v424);
												v452 = { let v = words1(v450); let l = words1(and_r(v316, splat(15u32 as u32))); let b = bits(&v293); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												v453 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v293, sub_r(add_r(v452, v453), v313), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v457 = fla(cx.fp as u64 + 40196, 8);
												v458 = { let v = words1(v448); let l = words1(splat(15u32 as u32)); let b = bits(&v293); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let i = words1(iota(0)); stj_u32(v293, v458, |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b124;
											} else {
												'b117: {
													v426 = and_r(v293, v123);
													v427 = any(&v426);
													if v427 {
														'b127: {
															if v427 {
																if ((0u32 < v317)) {
																	(v490, v491) = (0u32, 0u32);
																	'l132: loop {
																		v494 = v43.wrapping_add((((v490 as u64)).wrapping_mul(4u64)));
																		v495 = (((v494 as u64)) as *const u32).read_unaligned();
																		(((v494 as u64)) as *mut u32).write_unaligned(v491);
																		v497 = v491.wrapping_add(v495);
																		if v427 {
																			v510 = v490.wrapping_add(1u32);
																			if v427 {
																				if ((v510 < v317)) {
																					(v490, v491) = (v510, v497);
																					continue 'l132;
																				} else {
																					v499 = v497;
																					break 'b127;
																				}
																			} else {
																				v499 = v497;
																				break 'b127;
																			}
																		} else {
																			v499 = v497;
																			break 'b127;
																		}
																	}
																} else {
																	v499 = 0u32;
																	break 'b127;
																}
															} else {
																v499 = 0u32;
																break 'b127;
															}
														}
														(((v43.wrapping_add((((v317 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v499);
														break 'b117;
													} else {
														break 'b117;
													}
												}
												v474 = fla(cx.fp as u64 + 40192, 8);
												v478 = ld_u32((0u64.wrapping_add((v43 as u64))) as *const u8, ix_on(v293, v316), 4);
												v479 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 40448)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stj_u32(v293, sub_r(add_r(v478, v479), v313), |j| (((cx.fp as u64 + 40192)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v483 = fla(cx.fp as u64 + 40196, 8);
												v487 = (((v43.wrapping_add((((v317 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stj_u32(v293, splat(v487 as u32), |j| (((cx.fp as u64 + 40196)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b124;
											}
										}
										v430 = fla(cx.fp as u64 + 40192, 8);
										v431 = fla(cx.fp as u64 + 41472, 8);
										cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 40192), iota(0), 8), &v293, 8);
										break 'b69;
									} else {
										break 'b69;
									}
								}
							}
							'b84: {
								v361 = fla(cx.fp as u64 + 41472, 8);
								v362 = fla(cx.fp as u64 + 36864, 8);
								cpy(at((cx.fp as u64 + 36864), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v293, 8);
								cpy(at((cx.fp as u64 + 36608), iota(0), 8), at((cx.fp as u64 + 36864), iota(0), 8), &v293, 8);
								v365 = cne_r(v313, splat(0u32 as u32));
								v368 = and_r(v365, splat(if ((v284 != 4294967295u32)) { u32::MAX } else { 0 }));
								v369 = and_r(v293, v368);
								v370 = any(&v369);
								if v370 {
									'b91: {
										v518 = v284.wrapping_add(v288);
										v519 = ld_u32(((cx.fp as u64 + 36608)) as *const u8, iota(0), 8);
										v520 = add_r(splat(v518 as u32), v519);
										if v370 {
											v524 = 0u32;
											'l90: loop {
												v526 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v297));
												v527 = 8u32.wrapping_mul(v524);
												v528 = add_r(v526, splat(v527 as u32));
												v531 = ld_u64((0u64.wrapping_add((v179 as u64))) as *const u8, ix_on(v369, v528), 1);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v369, splat64(v182 as u64), v520, splat(v524 as u32), v531);
												if v370 {
													v538 = v524.wrapping_add(1u32);
													if v370 {
														if ((v538 < 4u32)) {
															v524 = v538;
															continue 'l90;
														} else {
															break 'b91;
														}
													} else {
														break 'b91;
													}
												} else {
													break 'b91;
												}
											}
										} else {
											break 'b91;
										}
									}
									'b110: {
										if v370 {
											v546 = 0u32;
											'l109: loop {
												v547 = 4u32.wrapping_add(v546);
												v548 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v369, splat64(v176 as u64), v297, splat(v546 as u32));
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v369, splat64(v182 as u64), v520, splat(v547 as u32), v548);
												if v370 {
													v563 = v546.wrapping_add(1u32);
													if v370 {
														if ((v563 < 3u32)) {
															v546 = v563;
															continue 'l109;
														} else {
															break 'b110;
														}
													} else {
														break 'b110;
													}
												} else {
													break 'b110;
												}
											}
										} else {
											break 'b110;
										}
									}
									v552 = (((v182.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v553 = mul_r(splat(4u32 as u32), v520);
									{ let i = words1(v553); stj_u32(v369, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v552 as u64)).wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v369, splat64(v182 as u64), v520, splat((1i64 as i32) as u32));
									break 'b84;
								} else {
									break 'b84;
								}
							}
							'b102: {
								if v301 {
									v573 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v297)), splat(32u32 as u32));
									v575 = add64(splat64(v179 as u64), cat_w(v573, R([vdupq_n_u32(0); 1])));
									v576 = bic_r(v300, v368);
									{ let i = words1(v573); stj_u32(v300, bsl_r(v576, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v179 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b102;
								} else {
									break 'b102;
								}
							}
							v581 = fla(cx.fp as u64 + 36612, 8);
							v582 = ld_u32(((cx.fp as u64 + 36612)) as *const u8, iota(0), 8);
							v583 = (((cx.fp as u64 + 36612).wrapping_add(first(&v293) as u64 * 8)) as *const u32).read_unaligned();
							v585 = if any(&v293) { v288.wrapping_add(v583) } else { v288 };
							if v294 {
								v588 = if any(&v293) { v287.wrapping_add(v94) } else { v287 };
								(v286, v287, v288) = (v293, v588, v585);
								continue 'l44;
							} else {
								return;
							}
						} else {
							return;
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e154fe1ca871755(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v35: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v92: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v67: R<1>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(v11 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(splat(a4 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(a4 as u32));
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, splat(a4 as u32)), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e6fbb8b8b4acd65(cx: Cx) {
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
	i3a36955f1c6111fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e8ff597922d090b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 42496);
	{ let f = [(v68 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 16]; core::ptr::copy(f[first(&v18)] as *const u8, (v65 as u64) as *mut u8, 176); }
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
				v143 = ib2a77883cb064055(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v123, v142);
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
																		v346 = (words1(v271)[first(&v312)] as u32);
																		v347 = (l64(v344)[first(&v312)] as u64);
																		v348 = (words1(v345)[first(&v312)] as u32);
																		v349 = i2672836aa369caa5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v312, v65, v346, v347, v348);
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

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e95ce1fd149c335(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ica378a7e573db063(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, a3);
	return v10;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ea833b1fe653b27(cx: Cx) {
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
	i4d0ff906fd953fab(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eb6e6e9a218d9c0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i38a330633297e5d2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10 as u64), a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = ibb6003859fa024e9(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, 0u32);
			v18 = i38a330633297e5d2(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v17 as u64), a1);
			v20 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(8u64) as u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, splat64(v10.wrapping_add(72u64) as u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `wv_xown`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ef1a5b4a10fc7ad(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a0, splat64(184u64 as u64));
				v19 = lda_u64(v18, v0);
				v20 = add64(a0, splat64(176u64 as u64));
				v21 = lda_u64(v20, v0);
				v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
				v26 = ie60b68e2575bb58b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v19, v25);
				v27 = ceq_r(v26, splat(4294967295u32 as u32));
				v28 = v27;
				v29 = bic_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v36 = lda_u64(v20, v29);
					v40 = lda_u32(add64(v36, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v29);
					v44 = bsl_r(v29, ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32)), v27);
					v47 = v44;
					break 'b6;
				} else {
					v47 = v27;
					break 'b6;
				}
			}
			v48 = v47;
			v49 = bic_r(v0, v48);
			v50 = any(&v49);
			if v50 {
				v52 = lda_u64(v18, v49);
				v54 = ib9ff90ecd59a6e97(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v49, v52, add64(a0, splat64(208u64 as u64)), v26);
				v56 = bsl_r(v49, cne_r(v54, splat(4294967295u32 as u32)), v47);
				v34 = v56;
				break 'b5;
			} else {
				v34 = v47;
				break 'b5;
			}
		} else {
			v32 = i928bc5b099814c59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `order_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f060eeba060ce57(cx: Cx) {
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
	ia0f8f4891d6c6a39(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f5c2e42797bc151(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: u32, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v128: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v150: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	'b5: {
		v3 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v27 = a0.wrapping_add(208u64);
		v28 = fla(cx.fp as u64 + 13312, 48);
		cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v27 as u64); 16], &v3, 48);
		v30 = fla(cx.fp as u64 + 13356, 48);
		v31 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
		v32 = ceq_r(v31, splat(2u32 as u32));
		v33 = v32;
		v34 = and_r(v3, v33);
		v35 = fla(cx.fp as u64 + 13348, 48);
		v36 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
		v38 = and_r(v32, ceq_r(v36, splat(1u32 as u32)));
		v39 = v38;
		v40 = and_r(v3, v39);
		v41 = fla(cx.fp as u64 + 13344, 48);
		v42 = ld_u32(((cx.fp as u64 + 13344)) as *const u8, iota(0), 48);
		v45 = and_r(v38, cne_r(v42, splat(0u32 as u32)));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			v50 = fla(cx.fp as u64 + 10496, 4);
			{ let i = words1(iota(0)); stj_u32(v47, splat(0u32 as u32), |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v52 = i36fdf4153b496d21(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v47, splat64(a0 as u64), a1, a2, v50);
			v54 = ceq_r(v52, splat(4294967295u32 as u32));
			v55 = and_r(v47, v54);
			v56 = orr_r(v46, v55);
			v57 = bic_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v63 = fla(cx.fp as u64 + 18944, 48);
				cpy(at((cx.fp as u64 + 18944), iota(0), 48), [(v27 as u64); 16], &v57, 48);
				v65 = ld_u64(((cx.fp as u64 + 18944)) as *const u8, iota(0), 48);
				v66 = fla(cx.fp as u64 + 18968, 48);
				v67 = ld_u32(((cx.fp as u64 + 18968)) as *const u8, iota(0), 48);
				v72 = lda_u32(add64(v65, mul64(cat_w(add_r(v67, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57);
				v73 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, a0, v72);
				v75 = lda_u32(add64(v73, splat64(344u64 as u64)), v57);
				v76 = sub_r(v75, splat(1u32 as u32));
				v77 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v57, a0);
				v80 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v57, v52), 1);
				(v83, v84, v85, v86, v87) = (v57, v80, v56, a6, a6);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v97 = cne_r(v84, splat(0u32 as u32));
							v98 = and_r(v83, v97);
							v99 = any(&v98);
							if v99 {
								'b16: {
									v102 = sub_r(v84, splat(1u32 as u32));
									v103 = i1427d75dc4cedf5c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v98, splat64(a0 as u64), a1, v73, v102);
									v104 = v103;
									v105 = and_r(v98, v104);
									v106 = any(&v105);
									if v106 {
										if ((v77 != 0u64)) {
											{ let b = bits(&v105); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v77.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v113 = lda_u64(add64(v73, splat64(600u64 as u64)), v98);
									v114 = mul_r(splat(4u32 as u32), v102);
									v119 = lda_u32(add64(v73, add64(v113, cat_w(v114, R([vdupq_n_u32(0); 1])))), v98);
									v121 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v119.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v122 = and_r(v98, v121);
									v123 = bic_r(v98, v122);
									v124 = bic_r(v123, v85);
									v125 = any(&v124);
									if v125 {
										'b22: {
											cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v27 as u64); 16], &v124, 48);
											v132 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
											v133 = ceq_r(v132, splat(4u32 as u32));
											v134 = v133;
											v135 = and_r(v124, v134);
											v136 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
											v138 = and_r(v133, ceq_r(v136, splat(1u32 as u32)));
											v139 = v138;
											v140 = and_r(v124, v139);
											v141 = any(&v140);
											if v141 {
												v150 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v140, v73, v102, v76);
												v153 = bsl_r(v140, lt64s(splat64(((v26 as i64)) as u64), v150), v138);
												v156 = v153;
												break 'b22;
											} else {
												v156 = v138;
												break 'b22;
											}
										}
										v157 = v156;
										v158 = and_r(v124, v157);
										v159 = orr_r(v122, v158);
										v160 = bic_r(v124, v159);
										v161 = bic_r(v160, v85);
										v162 = any(&v161);
										if v162 {
											v164 = i3b4e06a9f38feb98(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v161, splat64(a0 as u64), a1, v73, v102);
											v166 = ceq_r(v164, R([vdupq_n_u32(0); 1]));
											v167 = and_r(v161, v166);
											v168 = orr_r(v159, v167);
											v169 = bic_r(v161, v168);
											v170 = bic_r(v169, v85);
											v171 = any(&v170);
											if v171 {
												v175 = i975bd4cd15a67115(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v170, splat64(a0 as u64), a1, orr_r(v102, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), splat(a5 as u32), v86);
												v176 = bsl_r(v170, v175, v86);
												if a3 {
													v179 = bsl_r(v170, v175, v87);
													v180 = orr_r(v85, v170);
													(v144, v145, v146) = (v180, v176, v179);
													break 'b21;
												} else {
													(v144, v145, v146) = (v85, v176, v87);
													break 'b21;
												}
											} else {
												(v144, v145, v146) = (v85, v86, v87);
												break 'b21;
											}
										} else {
											(v144, v145, v146) = (v85, v86, v87);
											break 'b21;
										}
									} else {
										(v144, v145, v146) = (v85, v86, v87);
										break 'b21;
									}
								}
								v147 = bic_r(v98, v144);
								v148 = any(&v147);
								if v148 {
									v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 10496)) as *const u32).add(16 * r))));
									v184 = add_r(v183, v114);
									v187 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v147, v184), 1);
									v188 = bsl_r(v147, v187, v84);
									(v83, v84, v85, v86, v87) = (v147, v188, v144, v145, v146);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v144, v145, v146);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v85, v86, v87);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v85, v86, v87);
							break 'b11;
						}
					}
					v93 = bic_r(v57, v90);
					v94 = bsl_r(v93, v91, v92);
					v61 = v94;
					break 'b5;
				}
			} else {
				v61 = a6;
				break 'b5;
			}
		} else {
			v61 = a6;
			break 'b5;
		}
	}
	return v61;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f86837048e87129(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v48: R<2>;
	'b3: {
		v3 = k;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v3)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = if8c9776161fab6a4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 3u32);
			v31 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
			v36 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v31, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v29), 8u32);
			v38 = cge_r(v29, splat(8u32 as u32));
			v39 = bic_r(v3, v38);
			v40 = (!0u64);
			v46 = and_r(v36, bsl_w(v39, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v40 as u64)));
			v50 = v46;
			break 'b3;
		} else {
			v48 = ic4ce09ef4e4ca123(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, v22, a3);
			v50 = v48;
			break 'b3;
		}
	}
	return v50;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f946f9d5cc2aeb5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v31 = lda_u32(add64(v27, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v36 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v37 = and_r(v1, v36);
			v38 = bic_r(v1, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v45 = add64(a0, splat64(184u64 as u64));
					v46 = lda_u64(v45, v38);
					v47 = (a4 > (0i64 as i32));
					if v47 {
						v52 = 3u32;
						break 'b8;
					} else {
						v52 = 2u32;
						break 'b8;
					}
				}
				'b11: {
					v53 = mul_r(splat(8u32 as u32), a2);
					v59 = lda_u32(add64(v46, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v52 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v60 = lda_u64(v45, v38);
					if v47 {
						v64 = 2u32;
						break 'b11;
					} else {
						v64 = 3u32;
						break 'b11;
					}
				}
				'b14: {
					v70 = lda_u32(add64(v60, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v53, splat(v64 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
					v71 = iacef6848c72ac9ad(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, a1, a2, v59, a3, v70);
					v72 = ceq_r(v71, splat(4294967295u32 as u32));
					v73 = v72;
					v74 = and_r(v38, v73);
					v75 = any(&v74);
					if v75 {
						v77 = iacef6848c72ac9ad(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v74, a0, a1, a2, v59, a3, v59);
						v79 = bsl_r(v74, ceq_r(v77, a3), v72);
						v82 = v79;
						break 'b14;
					} else {
						v82 = v72;
						break 'b14;
					}
				}
				v83 = bsl_r(v38, v82, splat(if true { u32::MAX } else { 0 }));
				v43 = v83;
				break 'b5;
			} else {
				v43 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v41 = if88017e91c645348(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, a1, a2, a3, a4);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `i128_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fae7f4ae0ac72b6(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>) {
	let mut v5: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v5 = k;
	v8 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v9 = a1;
	v10 = mul64(v8, v9);
	v11 = { let w0 = l64(v8); let w1 = l64(v9); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v13 = lt64s(a1, splat64((0i64 as i64) as u64));
	v14 = bic_r(v5, v13);
	v16 = sub64(v11, bsl_w(v14, splat64(0u64 as u64), v8));
	v17 = fla(cx.fp as u64 + 1024, 16);
	v18 = shr64(v10, (16u64 as u32) % 64);
	{ let i = words1(iota(0)); stj_u64(v5, orr_r(v18, shl64(v16, (48u64 as u32) % 64)), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 1032, 16);
	{ let i = words1(iota(0)); stj_u64(v5, sar64(v16, ((16i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v5, 16);
	return ;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fb49aeeffbb11fb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v81: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: u64;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v131: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v202: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v272: u64;
	let mut v273: i64;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: i64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: u64;
	let mut v283: i64;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: i64;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v309: u64;
	let mut v310: u64;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v317: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v319: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v266: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v360: i64;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v36 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41) = (v3, splat(v36 as u32), v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = a0.wrapping_add(224u64);
						v57 = (((v56 as u64)) as *const u64).read_unaligned();
						v58 = a0.wrapping_add(232u64);
						v59 = (((v58 as u64)) as *const u32).read_unaligned();
						v62 = 420u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_add(1u32)));
						v63 = (((v56 as u64)) as *const u64).read_unaligned();
						v64 = (((v58 as u64)) as *const u32).read_unaligned();
						v69 = (((v63.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v64)) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = v62.wrapping_add(36u32.wrapping_mul(v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v76 = add_r(splat(v71 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32))));
						v79 = ld_u32((0u64.wrapping_add((v57 as u64))) as *const u8, ix_on(v52, v76), 1);
						v81 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
						v83 = cne_r(v79, splat(v81 as u32));
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = (((v56 as u64)) as *const u64).read_unaligned();
							v91 = (((v58 as u64)) as *const u32).read_unaligned();
							v94 = 420u32.wrapping_add(4u32.wrapping_mul(v91.wrapping_add(1u32)));
							v95 = (((v56 as u64)) as *const u64).read_unaligned();
							v96 = (((v58 as u64)) as *const u32).read_unaligned();
							v101 = (((v95.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v96)) as u64))) as u64)) as *const u32).read_unaligned();
							v103 = v94.wrapping_add(36u32.wrapping_mul(v101));
							v106 = add_r(splat(v103 as u32), mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32))));
							v109 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v86, v106), 1);
							v110 = if84c7cadf816de9d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, splat64(a0 as u64), v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, splat64(a0 as u64), v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = i39243527489973c5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v44, 26u32);
				v135 = bsl_r(v47, v134, splat(4294967295u32 as u32));
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v140 = ceq_r(v138, splat(4294967295u32 as u32));
			v141 = and_r(v3, v140);
			v142 = any(&v141);
			if v142 {
				(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v141)] as u32));
				(v147, v148) = (v141, 14u32);
				break 'b19;
			} else {
				(v147, v148) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v149 = bic_r(v3, v147);
			v150 = any(&v149);
			if v150 {
				v152 = fla(cx.fp as u64 + 1536, 8);
				v153 = ie9b2b2a6604ff264(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v149, splat64(a0 as u64), v138, v152, splat64(a3 as u64));
				v155 = cne_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v149, v155);
				v157 = bsl_r(v156, v153, splat(v148 as u32));
				v158 = orr_r(v147, v156);
				v159 = bic_r(v149, v158);
				v160 = any(&v159);
				if v160 {
					v165 = a0.wrapping_add(8u64);
					v166 = (((v165 as u64)) as *const u64).read_unaligned();
					v167 = a0.wrapping_add(32u64);
					v168 = (((v165 as u64)) as *const u64).read_unaligned();
					v169 = ie41a6a4e7e0cabee(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v159, v166, v167, v168, a2);
					(v172, v173, v174, v175, v176, v177, v178) = (v159, v169, v158, v157, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v179 = any(&v172);
							if v179 {
								v190 = cne_r(v173, splat(4294967295u32 as u32));
								v191 = and_r(v172, v190);
								v192 = any(&v191);
								if v192 {
									'b35: {
										v195 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v191, splat64(a0 as u64), v173);
										v196 = ceq_r(v195, R([vdupq_n_u32(0); 1]));
										v197 = v196;
										v198 = bic_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											v202 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v198, splat64(a0 as u64), v173);
											v207 = bsl_r(v198, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v196);
											v210 = v207;
											break 'b35;
										} else {
											v210 = v196;
											break 'b35;
										}
									}
									'b43: {
										v211 = v210;
										v212 = and_r(v191, v211);
										v213 = bic_r(v191, v212);
										v214 = bic_r(v213, v174);
										v215 = any(&v214);
										if v215 {
											'b46: {
												v217 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v214, splat64(a0 as u64), v173);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(41u32 as u32));
												v221 = and_r(v214, v220);
												v222 = any(&v221);
												if v222 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v221)] as u32));
													v234 = bsl_r(v221, splat(15u32 as u32), v175);
													v235 = orr_r(v174, v221);
													(v238, v239) = (v235, v234);
													break 'b46;
												} else {
													(v238, v239) = (v174, v175);
													break 'b46;
												}
											}
											v240 = bic_r(v214, v212);
											v241 = bic_r(v240, v238);
											v242 = any(&v241);
											if v242 {
												'b59: {
													v245 = ceq_r(v176, splat(0u32 as u32));
													v246 = and_r(v241, v245);
													v247 = any(&v246);
													if v247 {
														v250 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v246, splat64(a0 as u64), v173);
														v251 = bsl_w(v246, v250, v177);
														v254 = v251;
														break 'b59;
													} else {
														v254 = v177;
														break 'b59;
													}
												}
												'b65: {
													v256 = ceq_r(v176, splat(1u32 as u32));
													v257 = and_r(v241, v256);
													v258 = any(&v257);
													if v258 {
														v260 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v257, splat64(a0 as u64), v173);
														v261 = bsl_w(v257, v260, v178);
														v264 = v261;
														break 'b65;
													} else {
														v264 = v178;
														break 'b65;
													}
												}
												v266 = bsl_r(v241, add_r(v176, splat(1u32 as u32)), v176);
												(v225, v226, v227, v228, v229) = (v238, v239, v266, v254, v264);
												break 'b43;
											} else {
												(v225, v226, v227, v228, v229) = (v238, v239, v176, v177, v178);
												break 'b43;
											}
										} else {
											(v225, v226, v227, v228, v229) = (v174, v175, v176, v177, v178);
											break 'b43;
										}
									}
									v230 = bic_r(v191, v225);
									v231 = any(&v230);
									if v231 {
										v268 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v230, splat64(a0 as u64), a2, v173);
										v269 = bsl_r(v230, v268, v173);
										(v172, v173, v174, v175, v176, v177, v178) = (v230, v269, v225, v226, v227, v228, v229);
										continue 'l25;
									} else {
										(v181, v182, v183, v184, v185) = (v225, v229, v227, v226, v228);
										break 'b30;
									}
								} else {
									(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
									break 'b30;
								}
							} else {
								(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
								break 'b30;
							}
						}
						v186 = bic_r(v159, v181);
						v187 = any(&v186);
						if v187 {
							'b40: {
								v272 = a0.wrapping_add(208u64);
								v273 = (((v272 as u64)) as *const i64).read_unaligned();
								v274 = eq64(v182, splat64(v273 as u64));
								v275 = v274;
								v276 = and_r(v186, v275);
								v277 = (((base_on(&v276, (v272 as u64)) as u64)) as *const i64).read_unaligned();
								v279 = and_r(v274, splat(if ((v277 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v281 = and_r(v279, ceq_r(v183, splat(3u32 as u32)));
								v282 = a0.wrapping_add(216u64);
								v283 = (((v282 as u64)) as *const i64).read_unaligned();
								v284 = eq64(v182, splat64(v283 as u64));
								v285 = v284;
								v286 = and_r(v186, v285);
								v287 = (((base_on(&v286, (v282 as u64)) as u64)) as *const i64).read_unaligned();
								v289 = and_r(v284, splat(if ((v287 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v290 = clt_r(v183, splat(3u32 as u32));
								v294 = orr_r(v290, ceq_r(orr_r(v281, v289), R([vdupq_n_u32(0); 1])));
								v295 = and_r(v186, v294);
								v296 = any(&v295);
								if v296 {
									(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v295)] as u32));
									v300 = bsl_r(v295, splat(15u32 as u32), v184);
									v301 = orr_r(v181, v295);
									(v304, v305) = (v301, v300);
									break 'b40;
								} else {
									(v304, v305) = (v181, v184);
									break 'b40;
								}
							}
							v306 = bic_r(v186, v304);
							v307 = any(&v306);
							if v307 {
								v309 = (((v165 as u64)) as *const u64).read_unaligned();
								v310 = (((v165 as u64)) as *const u64).read_unaligned();
								v311 = ie41a6a4e7e0cabee(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v306, v309, v167, v310, a2);
								(v314, v315, v316) = (v306, v311, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v317 = any(&v314);
										if v317 {
											v322 = cne_r(v315, splat(4294967295u32 as u32));
											v323 = and_r(v314, v322);
											v324 = any(&v323);
											if v324 {
												'b64: {
													v327 = i5ffb5c8c1531bba7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v323, splat64(a0 as u64), v315);
													v328 = ceq_r(v327, R([vdupq_n_u32(0); 1]));
													v329 = v328;
													v330 = bic_r(v323, v329);
													v331 = any(&v330);
													if v331 {
														v334 = i6c61d9f18087fd13(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v330, splat64(a0 as u64), v315);
														v339 = bsl_r(v330, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v334, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v328);
														v342 = v339;
														break 'b64;
													} else {
														v342 = v328;
														break 'b64;
													}
												}
												'b70: {
													v343 = v342;
													v344 = and_r(v323, v343);
													v345 = bic_r(v323, v344);
													v346 = bic_r(v345, v304);
													v347 = any(&v346);
													if v347 {
														'b71: {
															v350 = cge_r(v316, splat(2u32 as u32));
															v351 = and_r(v346, v350);
															v352 = any(&v351);
															if v352 {
																v360 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
																v361 = ld64n((cx.fp as u64 + 1536) as u64);
																v362 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, splat64(a0 as u64), v315);
																i711c1763320ddfbd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, splat64(a1 as u64), 8u32, splat64(v360 as u64), v361, v185, v182, v362, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v368 = bsl_r(v346, add_r(v316, splat(1u32 as u32)), v316);
														v355 = v368;
														break 'b70;
													} else {
														v355 = v316;
														break 'b70;
													}
												}
												v356 = bic_r(v323, v304);
												v357 = any(&v356);
												if v357 {
													v370 = i884890b6f5066a4d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v356, splat64(a0 as u64), a2, v315);
													v371 = bsl_r(v356, v370, v315);
													(v314, v315, v316) = (v356, v371, v355);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v319 = bsl_r(v306, splat(4294967295u32 as u32), v305);
									v163 = v319;
									break 'b24;
								}
							} else {
								v163 = v305;
								break 'b24;
							}
						} else {
							v163 = v184;
							break 'b24;
						}
					}
				} else {
					v163 = v157;
					break 'b24;
				}
			} else {
				v163 = splat(v148 as u32);
				break 'b24;
			}
		}
		return v163;
	}
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fe9fb870f35b503(cx: Cx) {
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
	iee3a0338b9f29213(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

