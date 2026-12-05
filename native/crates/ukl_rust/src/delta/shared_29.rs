//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn i5e6af03d3f90d0fc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v61: bool;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: u32;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: R<4>;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v205: R<4>;
	let mut v209: u64;
	let mut v213: u32;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v245: u64;
	let mut v246: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v311: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v291: R<2>;
	let mut v336: u64;
	let mut v339: R<2>;
	let mut v341: R<4>;
	let mut v342: R<4>;
	let mut v345: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v456: u32;
	let mut v460: R<2>;
	let mut v355: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v366: R<4>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v376: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v454: R<2>;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: R<4>;
	let mut v422: R<2>;
	let mut v424: R<4>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	v17 = k;
	v47 = 0u32;
	v49 = R([vdupq_n_u32(0); 2]);
	v61 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64 + 7936);
	v76 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64 + 50176);
	{ let f = [(v78 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v76 as u64) as *mut u8, 176); }
	{ let f = [(v76 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	v81 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v17, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v17, v120);
		v122 = bic_r(v17, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
			v152 = v148.wrapping_add(324u64);
			v153 = (((v152 as u64)) as *const u32).read_unaligned();
			v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v103), splat(3u32 as u32))));
			v160 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v122, v157), 1);
			v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v164 = and_r(v122, v163);
			v165 = orr_r(v121, v164);
			v166 = bic_r(v122, v165);
			v167 = any(&v166);
			if v167 {
				'b15: {
					v170 = (((v92 as u64)) as *const u32).read_unaligned();
					v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v173 = i8adcce25ad4c0949(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
					v174 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
					v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
					v182 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), v181, splat(v170 as u32));
					v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v185 = v184.wrapping_sub(1u32);
					v186 = fla(cx.fp as u64 + 22784, 48);
					v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
					v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
					v193 = fla(cx.fp as u64 + 24320, 48);
					v195 = splat(if ((v189 == v189)) { u32::MAX } else { 0 });
					v196 = bic_r(v166, v195);
					v198 = splat(if ((v192 == v192)) { u32::MAX } else { 0 });
					v199 = bic_r(v166, v198);
					v200 = orr_r(v196, v199);
					v201 = any(&v200);
					if v201 {
						if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, splat64(v189 as u64), splat64(v192 as u64), 5u32, v172, 2u32);
						v205 = fla(cx.fp as u64 + 36352, 48);
						cpyb((cx.fp as u64 + 24320), (cx.fp as u64 + 36352), &v166, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
						v209 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v209 as u64); 8], &v166, 48);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 24320), &v166, 48);
				v213 = (((v152 as u64)) as *const u32).read_unaligned();
				v217 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v213 as u32), v103), splat(2u32 as u32))));
				v220 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v217), 1);
				v221 = v220;
				v222 = if3f7b09633e15388(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170);
				v223 = cne_r(v222, splat(4294967295u32 as u32));
				v224 = i26a8746136a4c5f0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v136 as u64), splat64(v145 as u64), splat64(v148 as u64), v103, v170, v172);
				v225 = ieb7827dd4aefd96b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224);
				v226 = and_r(v225, splat(v185 as u32));
				(v228, v229, v230, v231, v232, v233) = (v166, splat(0u32 as u32), v226, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v49);
				'l16: loop {
					'b21: {
						v234 = any(&v228);
						if v234 {
							v240 = cle_r(v229, splat(v185 as u32));
							v241 = and_r(v228, v240);
							v242 = any(&v241);
							if v242 {
								'b26: {
									v245 = v151.wrapping_add(384u64);
									v246 = mul_r(splat(16u32 as u32), v230);
									v248 = add64(splat64(v245 as u64), cat_w(v246, R([vdupq_n_u32(0); 2])));
									v249 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v241); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v250 = bsl_r(v241, v249, v231);
									v252 = ceq_r(v250, splat(0u32 as u32));
									v253 = and_r(v241, v252);
									v254 = any(&v253);
									if v254 {
										v258 = { let a = at(0u64.wrapping_add((v245 as u64)), v246, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v103, splat(1u32 as u32))); let b = bits(&v253); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v259 = bsl_r(v253, v258, v250);
										v262 = v259;
										break 'b26;
									} else {
										v262 = v250;
										break 'b26;
									}
								}
								'b32: {
									v264 = ceq_r(v262, splat(0u32 as u32));
									v265 = and_r(v241, v264);
									v266 = bsl_r(v265, splat(if true { u32::MAX } else { 0 }), v232);
									v267 = orr_r(v233, v265);
									v268 = bic_r(v241, v267);
									v269 = bic_r(v268, v165);
									v270 = any(&v269);
									if v270 {
										v273 = i2e4a91cdb4309e94(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v269, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v224, sub_r(v262, splat(1u32 as u32)), v170, v172);
										v274 = v273;
										v275 = and_r(v269, v274);
										v276 = orr_r(v267, v275);
										v277 = bic_r(v269, v276);
										v278 = bic_r(v277, v165);
										v281 = bsl_r(v278, and_r(add_r(v230, splat(1u32 as u32)), splat(v185 as u32)), v230);
										(v284, v285) = (v276, v281);
										break 'b32;
									} else {
										(v284, v285) = (v267, v230);
										break 'b32;
									}
								}
								v286 = bic_r(v241, v284);
								v287 = bic_r(v286, v165);
								v288 = any(&v287);
								if v288 {
									v291 = bsl_r(v287, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233) = (v287, v291, v285, v250, v266, v284);
									continue 'l16;
								} else {
									(v236, v237) = (v285, v266);
									break 'b21;
								}
							} else {
								(v236, v237) = (v230, v232);
								break 'b21;
							}
						} else {
							(v236, v237) = (v230, v232);
							break 'b21;
						}
					}
					if v167 {
						'b31: {
							v294 = v223;
							v295 = and_r(v166, v294);
							v296 = bic_r(v166, v294);
							v297 = any(&v295);
							if v297 {
								v300 = v151.wrapping_add(384u64);
								v303 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(1u32 as u32)));
								v305 = add64(splat64(v300 as u64), cat_w(v303, R([vdupq_n_u32(0); 2])));
								{ let a = at(0u64.wrapping_add((v300 as u64)), v303, 1); let xs = words2(v221); let ys = [0; 8]; let b = bits(&v295); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v310 = v237;
								break 'b31;
							} else {
								v310 = splat(if v61 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b39: {
							v311 = any(&v296);
							if v311 {
								'b40: {
									v313 = and_r(v224, splat(2147483647u32 as u32));
									v315 = add_r(splat(v172.wrapping_mul(8u32) as u32), v313);
									v317 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v320 = add_r(add_r(splat(v317 as u32), mul_r(splat(128u32 as u32), v315)), splat(8u32 as u32));
									v323 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v296, v320), 1);
									v324 = cne_r(v323, splat(0u32 as u32));
									v325 = v324;
									v326 = and_r(v296, v325);
									v327 = any(&v326);
									if v327 {
										v336 = v151.wrapping_add(384u64);
										v339 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v236), splat(2u32 as u32)));
										v341 = add64(splat64(v336 as u64), cat_w(v339, R([vdupq_n_u32(0); 2])));
										v342 = i1f8971329a03215c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v326, splat64(v75 as u64), splat64(v136 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103);
										{ let a = at(0u64.wrapping_add((v336 as u64)), v339, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v342)))); let ys = [0; 8]; let b = bits(&v326); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v349 = ceq_r(v237, R([vdupq_n_u32(0); 2]));
								v350 = and_r(v296, v349);
								v351 = bic_r(v296, v349);
								v352 = bsl_r(v350, splat(if false { u32::MAX } else { 0 }), v310);
								v353 = any(&v351);
								if v353 {
									'b49: {
										v355 = and_r(v351, v325);
										v356 = fla(cx.fp as u64 + 22816, 48);
										v357 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v360 = and_r(v324, cne_r(v357, splat(0u32 as u32)));
										v361 = and_r(v351, v360);
										v362 = bic_r(v351, v360);
										v363 = any(&v361);
										if v363 {
											'b50: {
												v366 = fla(cx.fp as u64 + 27904, 128);
												v367 = i30026804e9b1d328(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v366);
												v368 = i1a20dd192a047cc3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v361, splat64(v75 as u64), splat64(v145 as u64), v186, v313, v366, v367);
												v369 = cne_r(v173, splat(4294967295u32 as u32));
												v370 = v369;
												v371 = and_r(v361, v370);
												v372 = any(&v371);
												if v372 {
													v378 = if3f6007c8f52eaa6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v371, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
													v380 = bsl_r(v371, cne_r(v378, splat(4294967295u32 as u32)), v369);
													v383 = v380;
													break 'b50;
												} else {
													v383 = v369;
													break 'b50;
												}
											}
											v385 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v386 = and_r(v361, v385);
											v387 = bic_r(v361, v385);
											v388 = ceq_r(v368, splat(0u32 as u32));
											v390 = bsl_r(v386, and_r(v388, v383), v352);
											v391 = any(&v387);
											if v391 {
												v393 = v388;
												v394 = and_r(v387, v393);
												v395 = bic_r(v387, v393);
												v397 = bsl_r(v394, ceq_r(v383, R([vdupq_n_u32(0); 2])), v390);
												v398 = any(&v395);
												if v398 {
													'b62: {
														v402 = ceq_r(and_r(v368, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v403 = v402;
														v404 = and_r(v395, v403);
														v405 = any(&v404);
														if v405 {
															v408 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v75 as u64); 8], &v404, 176);
															v410 = fla(cx.fp as u64 + 38912, 48);
															cpyb((cx.fp as u64 + 38912), (cx.fp as u64 + 22784), &v404, 48);
															v412 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v413 = fla(cx.fp as u64 + 38936, 48);
															v414 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v419 = lda_u32(add64(v412, mul64(cat_w(add_r(v414, v313), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v404);
															v420 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v404, v408, v419);
															v422 = sub_r(and_r(v368, splat(268435455u32 as u32)), splat(1u32 as u32));
															v424 = lda_u64(add64(v420, splat64(600u64 as u64)), v404);
															v430 = lda_u32(add64(v420, add64(v424, cat_w(mul_r(splat(4u32 as u32), v422), R([vdupq_n_u32(0); 2])))), v404);
															v432 = bsl_r(v404, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v430.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v402);
															v435 = v432;
															break 'b62;
														} else {
															v435 = v402;
															break 'b62;
														}
													}
													v436 = bsl_r(v395, v435, v397);
													v375 = v436;
													break 'b49;
												} else {
													v375 = v397;
													break 'b49;
												}
											} else {
												v375 = v390;
												break 'b49;
											}
										} else {
											v375 = v352;
											break 'b49;
										}
									}
									v376 = any(&v362);
									if v376 {
										'b59: {
											v438 = ceq_r(v173, splat(4294967295u32 as u32));
											v439 = v438;
											v440 = bic_r(v362, v439);
											v441 = any(&v440);
											if v441 {
												v444 = if3f6007c8f52eaa6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v440, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), v186, splat64(v148 as u64), v103, v182, v173);
												v445 = cne_r(v444, splat(4294967295u32 as u32));
												v446 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v221.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v447 = and_r(v445, splat(1));
												v450 = bsl_r(v440, ceq_r(v447, and_r(v446, splat(1))), v438);
												v453 = v450;
												break 'b59;
											} else {
												v453 = v438;
												break 'b59;
											}
										}
										v454 = bsl_r(v362, v453, v375);
										v330 = v454;
										break 'b39;
									} else {
										v330 = v375;
										break 'b39;
									}
								} else {
									v330 = v352;
									break 'b39;
								}
							} else {
								v330 = v310;
								break 'b39;
							}
						}
						v332 = ceq_r(v330, R([vdupq_n_u32(0); 2]));
						v333 = and_r(v166, v332);
						v334 = any(&v333);
						if v334 {
							v456 = (((v152 as u64)) as *const u32).read_unaligned();
							v460 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v456 as u32), v103), splat(3u32 as u32))));
							{ let i = words2(v460); stj_u32(v333, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `i128_line`, called.
pub(super) unsafe fn i5ea54790c89e3fa7(cx: Cx, k: R<2>, a0: R<2>, a1: R<4>) {
	let mut v5: R<2>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	v5 = k;
	v8 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v9 = a1;
	v10 = mul64(v8, v9);
	v11 = { let w0 = l64(v8); let w1 = l64(v9); r64(core::array::from_fn(|j| (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64))) };
	v13 = lt64s(a1, splat64((0i64 as i64) as u64));
	v14 = bic_r(v5, v13);
	v16 = sub64(v11, bsl_w(v14, splat64(0u64 as u64), v8));
	v17 = fla(cx.fp as u64 + 1024, 16);
	v18 = shr64(v10, (16u64 as u32) % 64);
	{ let i = words2(iota(0)); stj_u64(v5, orr_r(v18, shl64(v16, (48u64 as u32) % 64)), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 1032, 16);
	{ let i = words2(iota(0)); stj_u64(v5, sar64(v16, ((16i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v26 = fla(cx.fp as u64 + 1536, 16);
	cpyb((cx.fp as u64 + 1536), (cx.fp as u64 + 1024), &v5, 16);
	return ;
}

/// `text_ascii`, called.
pub(super) unsafe fn i5ee5950754263bfc(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v24: u8;
	let mut v30: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20, v21) = (v0, a1, v6, v5);
			'l6: loop {
				'b10: {
					v24 = (((base_on(&v18, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) >= 128u32)) {
						v35 = if any(&v18) { 4294967295u32 } else { v20 };
						v36 = orr_r(v21, v18);
						(v39, v40) = (v36, v35);
						break 'b10;
					} else {
						(v39, v40) = (v21, v20);
						break 'b10;
					}
				}
				v41 = bic_r(v18, v39);
				v42 = any(&v41);
				if v42 {
					v45 = if any(&v41) { v19.wrapping_add(1u32) } else { v19 };
					if v42 {
						if ((v45 < v15)) {
							(v18, v19, v20, v21) = (v41, v45, v40, v39);
							continue 'l6;
						} else {
							(v28, v29) = (v39, v40);
							break 'b7;
						}
					} else {
						(v28, v29) = (v39, v40);
						break 'b7;
					}
				} else {
					(v28, v29) = (v39, v40);
					break 'b7;
				}
			}
		} else {
			(v28, v29) = (v5, v6);
			break 'b7;
		}
	}
	v30 = bic_r(v0, v28);
	return (if any(&v30) { v15 } else { v29 });
}

/// `merge_encwords_items_inner`, called.
pub(super) unsafe fn i5f273474777f2131(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v145 = i407e119984056aa5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `cache_open_open_items_inner`, called.
pub(super) unsafe fn i5f33d0b4dfcf6264(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words2(v136)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_sizes`, called.
pub(super) unsafe fn i5f3fd14c64a5e212(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: i64;
	let mut v94: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: i64;
	let mut v104: bool;
	let mut v108: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v154: u64;
	let mut v164: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v162: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v178: u64;
	let mut v170: u64;
	let mut v171: u32;
	let mut v176: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v196: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v236: u64;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v248: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64 + 3072);
		{ let f = [(a0 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v40 as u64) as *mut u8, 88); }
		v42 = (cx.fp as u64 + 3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64 + 24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64 + 24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64 + 24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64 + 24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64 + 24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64 + 24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64 + 24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64 + 24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64 + 24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64 + 24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64 + 26112);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v75 as u64) as *mut u8, 64); }
	v77 = (cx.fp as u64 + 11008);
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v77 as u64) as *mut u8, 64); }
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v50 as u64) as *mut u8, 64); }
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v82 as u64) as *mut u8, 248); }
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64 + 13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64 + 13824);
			iaa1a8fc5fd27ffab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v86, v30);
			v89 = (cx.fp as u64 + 25088);
			{ let f = [(v89 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v87 as u64) as *mut u8, 16); }
			{ let f = [(v87 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v85 as u64) as *mut u8, 16); }
			v92 = (v31 as i64);
			v94 = (v92.wrapping_shr((63i64 as i64) as u32) == v33);
			v95 = (cx.fp as u64 + 3304);
			v96 = (!0u64);
			(((v95 as u64)) as *mut u64).write_unaligned(v96);
			v98 = (cx.fp as u64 + 3248);
			(((v98 as u64)) as *mut u32).write_unaligned(64u32);
			v100 = (cx.fp as u64 + 3256);
			(((v100 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v102 = (cx.fp as u64 + 13320);
			v103 = (((v102 as u64)) as *const i64).read_unaligned();
			v104 = (v103 == (0i64 as i64));
			if v104 {
				v108 = v94;
				break 'b11;
			} else {
				v108 = v104;
				break 'b11;
			}
		}
		'b14: {
			v109 = splat(if v108 { u32::MAX } else { 0 });
			v110 = and_r(v9, v109);
			v111 = any(&v110);
			if v111 {
				v113 = (((v85 as u64)) as *const u64).read_unaligned();
				v114 = (v113.leading_zeros() as u64);
				(((v98 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v114 as u32))));
				v118 = (v26 as u64);
				v119 = (((v98 as u64)) as *const u32).read_unaligned();
				(((v95 as u64)) as *mut u64).write_unaligned(v118.wrapping_mul(((v119 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v100 as u64)) as *mut i64).write_unaligned(v92);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b17: {
			v129 = (cx.fp as u64 + 3232);
			v130 = (v29 as u64);
			v131 = (v27 as u64);
			v133 = (v130.wrapping_sub(v131).leading_zeros() as u64);
			(((v129 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v133 as u32))));
			v137 = (cx.fp as u64 + 3264);
			v138 = (v26 as u64);
			v139 = (((v129 as u64)) as *const u32).read_unaligned();
			(((v137 as u64)) as *mut u64).write_unaligned(v138.wrapping_mul(((v139 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v146 = (cx.fp as u64 + 3236);
			v147 = (v138.leading_zeros() as u64);
			(((v146 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v147 as u32))));
			v151 = (cx.fp as u64 + 3272);
			v152 = (v35 > a1);
			if v152 {
				v154 = v96.checked_div(4u64).unwrap_or(0);
				v164 = v154;
				break 'b17;
			} else {
				v156 = (v35 as u64);
				v157 = (((v129 as u64)) as *const u32).read_unaligned();
				v162 = v156.wrapping_mul(((v157 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v164 = v162;
				break 'b17;
			}
		}
		'b20: {
			(((v151 as u64)) as *mut u64).write_unaligned(v164);
			v166 = (cx.fp as u64 + 3280);
			if v152 {
				v168 = v96.checked_div(4u64).unwrap_or(0);
				v178 = v168;
				break 'b20;
			} else {
				v170 = (v35 as u64);
				v171 = (((v146 as u64)) as *const u32).read_unaligned();
				v176 = v170.wrapping_mul(((v171 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v178 = v176;
				break 'b20;
			}
		}
		'b23: {
			(((v166 as u64)) as *mut u64).write_unaligned(v178);
			v182 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v183 = (cx.fp as u64 + 3240);
			v186 = ((((v37 as u64)).wrapping_sub(v131)).leading_zeros() as u64);
			(((v183 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v186 as u32))));
			v190 = (cx.fp as u64 + 3244);
			v191 = (v39.leading_zeros() as u64);
			(((v190 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v191 as u32)))));
			v196 = (cx.fp as u64 + 3288);
			(((v196 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v200 = (cx.fp as u64 + 3296);
			v201 = (v182 as u64);
			v202 = (((v183 as u64)) as *const u32).read_unaligned();
			v207 = v201.wrapping_mul(((v202 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v208 = (((v190 as u64)) as *const u32).read_unaligned();
			(((v200 as u64)) as *mut u64).write_unaligned(v207.wrapping_add(v201.wrapping_mul(((v208 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v216 = (((v137 as u64)) as *const u64).read_unaligned();
			v217 = (((v151 as u64)) as *const u64).read_unaligned();
			v218 = (((v166 as u64)) as *const u64).read_unaligned();
			if ((v217.wrapping_add(v218) < v216)) {
				v222 = (((v151 as u64)) as *const u64).read_unaligned();
				v223 = (((v166 as u64)) as *const u64).read_unaligned();
				v224 = v222.wrapping_add(v223);
				v227 = v224;
				break 'b23;
			} else {
				v227 = v216;
				break 'b23;
			}
		}
		v228 = (((v95 as u64)) as *const u64).read_unaligned();
		v230 = splat(if ((v228 < v227)) { u32::MAX } else { 0 });
		v231 = and_r(v9, v230);
		v232 = bic_r(v9, v230);
		v233 = (((base_on(&v231, (v95 as u64)) as u64)) as *const u64).read_unaligned();
		v234 = if any(&v232) { v227 } else { v233 };
		v235 = (((v196 as u64)) as *const u64).read_unaligned();
		v236 = (((v200 as u64)) as *const u64).read_unaligned();
		v239 = splat(if ((v235.wrapping_add(v236) < v234)) { u32::MAX } else { 0 });
		v240 = and_r(v9, v239);
		v241 = bic_r(v9, v239);
		v242 = (((base_on(&v240, (v196 as u64)) as u64)) as *const u64).read_unaligned();
		v243 = (((base_on(&v240, (v200 as u64)) as u64)) as *const u64).read_unaligned();
		v245 = if any(&v241) { v234 } else { v242.wrapping_add(v243) };
		v246 = (cx.fp as u64 + 3312);
		(((v246 as u64)) as *mut u64).write_unaligned(v245);
		v248 = (cx.fp as u64 + 15360);
		{ let f = [(v40 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v248 as u64) as *mut u8, 248); }
		return ;
	}
}

/// `wv_index`, called.
pub(super) unsafe fn i60587a5e29abfcd1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v1);
			v20 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v17, v18, v19, a1);
			(v26, v27, v28, v29) = (v1, v20, v5, splat64((0i64 as i64) as u64));
			'l3: loop {
				v30 = any(&v26);
				if v30 {
					v33 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v26, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v39 = ceq_r(v27, a2);
							v40 = and_r(v34, v39);
							v41 = orr_r(v28, v40);
							v42 = bic_r(v34, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, v27);
								v47 = v46;
								v48 = and_r(v42, v47);
								v50 = bsl_w(v48, add64(v29, splat64((1i64 as i64) as u64)), v29);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v29;
								break 'b11;
							}
						}
						if v43 {
							v55 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, a1, v27);
							v56 = bsl_r(v42, v55, v27);
							(v26, v27, v28, v29) = (v42, v56, v41, v53);
							continue 'l3;
						} else {
							v24 = v53;
							break 'b4;
						}
					} else {
						v24 = v29;
						break 'b4;
					}
				} else {
					v24 = v29;
					break 'b4;
				}
			}
		} else {
			v22 = i5aeb7e793909466e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn i608a6bcb7616946d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `replace_rows_clear_items_inner`, called.
pub(super) unsafe fn i60cf08140ae853f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v145: u32;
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
								v145 = i38ea60f592ff8f1c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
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

/// `clif_rel_group`, called.
pub(super) unsafe fn i60f67929296d798f(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i26df07c3fba1f1ee(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `merge_encruns`'s chunk of every lane.
pub(super) unsafe fn i6127948537171358(cx: Cx) {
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
	ic54b6e59ffeb037e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i6133db56c08ecc8d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_count`, called.
pub(super) unsafe fn i6138a34b74782fe1(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

