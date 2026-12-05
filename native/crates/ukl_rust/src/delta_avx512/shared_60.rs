//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie92cedcf686b2726(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v60: bool;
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
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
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
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v231: u64;
	let mut v232: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v286: u64;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v297: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	let mut v277: R<1>;
	let mut v322: u64;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v331: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v442: u32;
	let mut v446: R<1>;
	let mut v341: R<1>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v362: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v440: R<1>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v408: R<1>;
	let mut v410: R<2>;
	let mut v416: R<1>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	v16 = k;
	v46 = 0u32;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(50176);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(16u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v16, v110);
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
		v121 = and_r(v16, v120);
		v122 = bic_r(v16, v121);
		v123 = any(&v122);
		if v123 {
			v135 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v135);
			v138 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v138);
			v141 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v141);
			v144 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v144);
			v147 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v147);
			v150 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v122, v75, v150);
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
				v170 = (((v92 as u64)) as *const u32).read_unaligned();
				v172 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v173 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
				v174 = (((v152 as u64)) as *const u32).read_unaligned();
				v178 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v174 as u32), v103), splat(0u32 as u32))));
				v181 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v178), 1);
				v182 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v181, v170);
				v184 = (((v151.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v185 = v184.wrapping_sub(1u32);
				v186 = (cx.fp as u64).wrapping_add(22784);
				v188 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v189 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v188);
				v191 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v192 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v191);
				v193 = (cx.fp as u64).wrapping_add(24320);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v89, v189, v192, 5u32, v172, 2u32);
				v195 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 48);
				core::ptr::copy((v193 as u64) as *const u8, (v186 as u64) as *mut u8, 48);
				v198 = (((v152 as u64)) as *const u32).read_unaligned();
				v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v198 as u32), v103), splat(2u32 as u32))));
				v205 = ld_u32((0u64.wrapping_add((v148 as u64))) as *const u8, ix_on(v166, v202), 1);
				v206 = v205;
				v207 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170);
				v208 = cne_r(v207, splat(4294967295u32 as u32));
				v209 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v136, v145, v148, v103, v170, v172);
				v210 = iab3e68d49395f3cc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v166, v75, v136, v139, v142, v145, v186, v148, v103, v182, v209);
				v211 = and_r(v210, splat(v185 as u32));
				(v214, v215, v216, v217, v218, v219) = (v166, splat(0u32 as u32), v211, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v48);
				'l13: loop {
					'b18: {
						v220 = any(&v214);
						if v220 {
							v226 = cle_r(v215, splat(v185 as u32));
							v227 = and_r(v214, v226);
							v228 = any(&v227);
							if v228 {
								'b23: {
									v231 = v151.wrapping_add(384u64);
									v232 = mul_r(splat(16u32 as u32), v216);
									v234 = add64(splat64(v231 as u64), cat_w(v232, R([vdupq_n_u32(0); 1])));
									v235 = { let a = at(0u64.wrapping_add((v231 as u64)), v232, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v227); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v236 = bsl_r(v227, v235, v217);
									v238 = ceq_r(v236, splat(0u32 as u32));
									v239 = and_r(v227, v238);
									v240 = any(&v239);
									if v240 {
										v244 = { let a = at(0u64.wrapping_add((v231 as u64)), v232, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v103, splat(1u32 as u32))); let b = bits(&v239); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v245 = bsl_r(v239, v244, v236);
										v248 = v245;
										break 'b23;
									} else {
										v248 = v236;
										break 'b23;
									}
								}
								'b29: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v227, v250);
									v252 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v218);
									v253 = orr_r(v219, v251);
									v254 = bic_r(v227, v253);
									v255 = bic_r(v254, v165);
									v256 = any(&v255);
									if v256 {
										v259 = i18d05b04a22d4e0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v255, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v209, sub_r(v248, splat(1u32 as u32)), v170, v172);
										v260 = v259;
										v261 = and_r(v255, v260);
										v262 = orr_r(v253, v261);
										v263 = bic_r(v255, v262);
										v264 = bic_r(v263, v165);
										v267 = bsl_r(v264, and_r(add_r(v216, splat(1u32 as u32)), splat(v185 as u32)), v216);
										(v270, v271) = (v262, v267);
										break 'b29;
									} else {
										(v270, v271) = (v253, v216);
										break 'b29;
									}
								}
								v272 = bic_r(v227, v270);
								v273 = bic_r(v272, v165);
								v274 = any(&v273);
								if v274 {
									v277 = bsl_r(v273, add_r(v215, splat(1u32 as u32)), v215);
									(v214, v215, v216, v217, v218, v219) = (v273, v277, v271, v236, v252, v270);
									continue 'l13;
								} else {
									(v222, v223) = (v271, v252);
									break 'b18;
								}
							} else {
								(v222, v223) = (v216, v218);
								break 'b18;
							}
						} else {
							(v222, v223) = (v216, v218);
							break 'b18;
						}
					}
					if v167 {
						'b28: {
							v280 = v208;
							v281 = and_r(v166, v280);
							v282 = bic_r(v166, v280);
							v283 = any(&v281);
							if v283 {
								v286 = v151.wrapping_add(384u64);
								v289 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v222), splat(1u32 as u32)));
								v291 = add64(splat64(v286 as u64), cat_w(v289, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v286 as u64)), v289, 1); let xs = words1(v206); let ys = [0; 16]; let b = bits(&v281); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v296 = v223;
								break 'b28;
							} else {
								v296 = splat(if v60 { u32::MAX } else { 0 });
								break 'b28;
							}
						}
						'b36: {
							v297 = any(&v282);
							if v297 {
								'b37: {
									v299 = and_r(v209, splat(2147483647u32 as u32));
									v301 = add_r(splat(v172.wrapping_mul(8u32) as u32), v299);
									v303 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v306 = add_r(add_r(splat(v303 as u32), mul_r(splat(128u32 as u32), v301)), splat(8u32 as u32));
									v309 = ld_u32((0u64.wrapping_add((v145 as u64))) as *const u8, ix_on(v282, v306), 1);
									v310 = cne_r(v309, splat(0u32 as u32));
									v311 = v310;
									v312 = and_r(v282, v311);
									v313 = any(&v312);
									if v313 {
										v322 = v151.wrapping_add(384u64);
										v325 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v222), splat(2u32 as u32)));
										v327 = add64(splat64(v322 as u64), cat_w(v325, R([vdupq_n_u32(0); 1])));
										v328 = i401e3b07aa37fc04(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v312, v75, v136, v145, v186, v148, v103);
										{ let a = at(0u64.wrapping_add((v322 as u64)), v325, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v328)))); let ys = [0; 16]; let b = bits(&v312); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b37;
									} else {
										break 'b37;
									}
								}
								v335 = ceq_r(v223, R([vdupq_n_u32(0); 1]));
								v336 = and_r(v282, v335);
								v337 = bic_r(v282, v335);
								v338 = bsl_r(v336, splat(if false { u32::MAX } else { 0 }), v296);
								v339 = any(&v337);
								if v339 {
									'b46: {
										v341 = and_r(v337, v311);
										v342 = (cx.fp as u64).wrapping_add(22816);
										v343 = (((base_on(&v341, (v342 as u64)) as u64)) as *const u32).read_unaligned();
										v346 = and_r(v310, splat(if ((v343 != 0u32)) { u32::MAX } else { 0 }));
										v347 = and_r(v337, v346);
										v348 = bic_r(v337, v346);
										v349 = any(&v347);
										if v349 {
											'b47: {
												v352 = fla((cx.fp as u64).wrapping_add(27904), 128);
												v353 = i337b3fcc930ce593(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, splat64(v75 as u64), splat64(v136 as u64), splat64(v139 as u64), splat64(v142 as u64), splat64(v145 as u64), splat64(v186 as u64), splat64(v148 as u64), v103, v182, v352);
												v354 = ifc5aa4a65f43d867(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v347, splat64(v75 as u64), splat64(v145 as u64), splat64(v186 as u64), v299, v352, v353);
												v355 = cne_r(v173, splat(4294967295u32 as u32));
												v356 = v355;
												v357 = and_r(v347, v356);
												v358 = any(&v357);
												if v358 {
													v364 = i970220260d1350c5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v357, v75, v136, v139, v142, v145, v186, v148, v103, v182, v173);
													v366 = bsl_r(v357, cne_r(v364, splat(4294967295u32 as u32)), v355);
													v369 = v366;
													break 'b47;
												} else {
													v369 = v355;
													break 'b47;
												}
											}
											v371 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v372 = and_r(v347, v371);
											v373 = bic_r(v347, v371);
											v374 = ceq_r(v354, splat(0u32 as u32));
											v376 = bsl_r(v372, and_r(v374, v369), v338);
											v377 = any(&v373);
											if v377 {
												v379 = v374;
												v380 = and_r(v373, v379);
												v381 = bic_r(v373, v379);
												v383 = bsl_r(v380, ceq_r(v369, R([vdupq_n_u32(0); 1])), v376);
												v384 = any(&v381);
												if v384 {
													'b59: {
														v388 = ceq_r(and_r(v354, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v389 = v388;
														v390 = and_r(v381, v389);
														v391 = any(&v390);
														if v391 {
															v394 = fla((cx.fp as u64).wrapping_add(33280), 176);
															cpy(at((cx.fp as u64).wrapping_add(33280), iota(0), 176), [(v75 as u64); 16], &v390, 176);
															v396 = fla((cx.fp as u64).wrapping_add(38912), 48);
															cpy(at((cx.fp as u64).wrapping_add(38912), iota(0), 48), [(v186 as u64); 16], &v390, 48);
															v398 = ld_u64(((cx.fp as u64).wrapping_add(38912)) as *const u8, iota(0), 48);
															v399 = fla((cx.fp as u64).wrapping_add(38936), 48);
															v400 = ld_u32(((cx.fp as u64).wrapping_add(38936)) as *const u8, iota(0), 48);
															v405 = lda_u32(add64(v398, mul64(cat_w(add_r(v400, v299), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v390);
															v406 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v390, v394, v405);
															v408 = sub_r(and_r(v354, splat(268435455u32 as u32)), splat(1u32 as u32));
															v410 = lda_u64(add64(v406, splat64(600u64 as u64)), v390);
															v416 = lda_u32(add64(v406, add64(v410, cat_w(mul_r(splat(4u32 as u32), v408), R([vdupq_n_u32(0); 1])))), v390);
															v418 = bsl_r(v390, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v416.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v388);
															v421 = v418;
															break 'b59;
														} else {
															v421 = v388;
															break 'b59;
														}
													}
													v422 = bsl_r(v381, v421, v383);
													v361 = v422;
													break 'b46;
												} else {
													v361 = v383;
													break 'b46;
												}
											} else {
												v361 = v376;
												break 'b46;
											}
										} else {
											v361 = v338;
											break 'b46;
										}
									}
									v362 = any(&v348);
									if v362 {
										'b56: {
											v424 = ceq_r(v173, splat(4294967295u32 as u32));
											v425 = v424;
											v426 = bic_r(v348, v425);
											v427 = any(&v426);
											if v427 {
												v430 = i970220260d1350c5(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v426, v75, v136, v139, v142, v145, v186, v148, v103, v182, v173);
												v431 = cne_r(v430, splat(4294967295u32 as u32));
												v432 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v433 = and_r(v431, splat(1));
												v436 = bsl_r(v426, ceq_r(v433, and_r(v432, splat(1))), v424);
												v439 = v436;
												break 'b56;
											} else {
												v439 = v424;
												break 'b56;
											}
										}
										v440 = bsl_r(v348, v439, v361);
										v316 = v440;
										break 'b36;
									} else {
										v316 = v361;
										break 'b36;
									}
								} else {
									v316 = v338;
									break 'b36;
								}
							} else {
								v316 = v296;
								break 'b36;
							}
						}
						v318 = ceq_r(v316, R([vdupq_n_u32(0); 1]));
						v319 = and_r(v166, v318);
						v320 = any(&v319);
						if v320 {
							v442 = (((v152 as u64)) as *const u32).read_unaligned();
							v446 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v442 as u32), v103), splat(3u32 as u32))));
							{ let i = words1(v446); stj_u32(v319, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ch_view_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie94a4b1d71b02baf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v15: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v63: R<1>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v15 = 0i64;
		v17 = (l64(a0)[first(&v1) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v1, splat(0u32 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), v5);
			'l3: loop {
				'b9: {
					v37 = any(&v28);
					if v37 {
						v45 = clt_r(v29, splat(7u32 as u32));
						v46 = and_r(v28, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v53 = add64(a0, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v29)), R([vdupq_n_u32(0); 1])));
								v54 = lda_u32(v53, v46);
								v56 = bsl_w(v46, cat_w(v54, R([vdupq_n_u32(0); 1])), v30);
								v57 = ne64(v56, splat64((0i64 as i64) as u64));
								v58 = v57;
								v59 = and_r(v46, v58);
								v60 = any(&v59);
								if v60 {
									v63 = lda_u32(v53, v59);
									v65 = bsl_w(v59, cat_w(v63, R([vdupq_n_u32(0); 1])), v31);
									v67 = bsl_r(v59, eq64(v65, a1), v57);
									(v70, v71) = (v67, v65);
									break 'b12;
								} else {
									(v70, v71) = (v57, v31);
									break 'b12;
								}
							}
							'b15: {
								v72 = v70;
								v73 = and_r(v46, v72);
								v74 = any(&v73);
								if v74 {
									v77 = ceq_r(v29, splat(0u32 as u32));
									v78 = and_r(v73, v77);
									v79 = bic_r(v73, v77);
									v80 = bsl_r(v78, splat(5u32 as u32), v32);
									v81 = ceq_r(v29, splat(2u32 as u32));
									v84 = orr_r(v81, ceq_r(v29, splat(3u32 as u32)));
									v85 = and_r(v79, v84);
									v86 = bic_r(v79, v84);
									v88 = bsl_r(v86, splat(3u32 as u32), bsl_r(v85, splat(4u32 as u32), v33));
									v89 = bsl_r(v79, v88, v80);
									v90 = bsl_r(v73, v89, v34);
									v92 = bsl_r(v73, ceq_r(v90, a2), v70);
									(v95, v96, v97, v98) = (v92, v89, v88, v90);
									break 'b15;
								} else {
									(v95, v96, v97, v98) = (v70, v32, v33, v34);
									break 'b15;
								}
							}
							v99 = v95;
							v100 = and_r(v46, v99);
							v101 = bsl_r(v100, v29, v35);
							v102 = orr_r(v36, v100);
							v103 = bic_r(v46, v102);
							v104 = any(&v103);
							if v104 {
								v107 = bsl_r(v103, add_r(v29, splat(1u32 as u32)), v29);
								(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v103, v107, v56, v71, v96, v97, v98, v101, v102);
								continue 'l3;
							} else {
								(v39, v40) = (v102, v101);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v1, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v26 = v42;
				break 'b4;
			}
		} else {
			v24 = i64bb8c7be52631c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, a1, a2);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie95f3c4727440152(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 208);
	v10 = fla((cx.fp as u64).wrapping_add(14080), 208);
	i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(51712), 208);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v2, 208);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v2, 208);
	v15 = fla((cx.fp as u64).wrapping_add(20736), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7628), 208);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
	v21 = fla((cx.fp as u64).wrapping_add(22784), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35328), 64);
	cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25088), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32256), 64);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28416), 104);
	i8368182775b64609(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(57856), 104);
	cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25164), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25164)) as *const u8, iota(0), 104);
	v51 = mul_r(splat(2u32 as u32), v50);
	v52 = fla((cx.fp as u64).wrapping_add(25180), 104);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(25180)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(v51, v53), splat(0u32 as u32));
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie96efede03781a9e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(splat(v14.wrapping_add(a1).wrapping_mul(v16) as u32), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `wv_end_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie99c940142d1e730(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
			v35 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v36 = i9d2a64d1873fe541(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v35);
			v38 = ceq_r(v36, splat(0u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = if767742d7f7ac2e8(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a0, v35, splat(a4 as u32));
				v50 = lda_u32(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v39);
				v51 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a1, v50);
				v52 = bsl_r(v39, v51, splat(4294967295u32 as u32));
				v44 = v52;
				break 'b5;
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3, a4);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea383d8a83d234dc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v16: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v141: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v16 = 0i64;
		v17 = (l64(a0)[first(&v1) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(240u64 as u64)), v1);
			v30 = add64(a1, splat64(20u64 as u64));
			v31 = lda_u32(v30, v1);
			v34 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v31, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
			(v40, v41, v42) = (v1, v34, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v40);
					if v43 {
						v70 = cgt_r(sub_r(v41, v42), splat(1u32 as u32));
						v71 = and_r(v40, v70);
						v72 = any(&v71);
						if v72 {
							v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v41).0[r], vdupq_n_s32(-1))));
							v78 = lda_u32(add64(a1, splat64(24u64 as u64)), v71);
							v80 = lda_u32(add64(a1, splat64(28u64 as u64)), v71);
							v86 = lda_u32(add64(v29, cat_w(add_r(add_r(v78, mul_r(v76, v80)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
							v88 = cle_r(v86, a2);
							v89 = and_r(v71, v88);
							v90 = bic_r(v71, v88);
							v91 = bsl_r(v89, v76, v42);
							v92 = bsl_r(v90, v76, v41);
							(v40, v41, v42) = (v71, v92, v91);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v45 = mul_r(v42, splat(128u32 as u32));
					v46 = lda_u32(v30, v1);
					v47 = add_r(v45, splat(128u32 as u32));
					v49 = clt_r(v46, v47);
					v50 = bic_r(v1, v49);
					v51 = bsl_r(v50, v47, v46);
					v53 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
					v55 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
					v61 = lda_u32(add64(v29, cat_w(add_r(add_r(v53, mul_r(v42, v55)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
					v63 = cgt_r(v45, splat(0u32 as u32));
					v64 = and_r(v1, v63);
					v65 = bic_r(v1, v63);
					v66 = any(&v64);
					if v66 {
						v96 = icb5e2ad0e89ddf30(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v64, a0, a1, sub_r(v45, splat(1u32 as u32)));
						v99 = v96;
						break 'b12;
					} else {
						v99 = splat64(v16 as u64);
						break 'b12;
					}
				}
				v100 = bsl_w(v65, splat64((0i64 as i64) as u64), v99);
				(v102, v103, v104, v105, v106, v107) = (v1, v45, v100, v61, splat(v8 as u32), v5);
				'l13: loop {
					'b18: {
						v108 = any(&v102);
						if v108 {
							v116 = clt_r(v103, v51);
							v117 = and_r(v102, v116);
							v118 = any(&v117);
							if v118 {
								v121 = icb5e2ad0e89ddf30(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, a0, a1, v103);
								v122 = ceq_r(v103, splat(0u32 as u32));
								v125 = orr_r(v122, ne64(v121, v104));
								v126 = and_r(v117, v125);
								v128 = ceq_r(v105, a2);
								v129 = and_r(v126, v128);
								v130 = bsl_r(v129, v103, v106);
								v131 = orr_r(v107, v129);
								v132 = bic_r(v126, v131);
								v134 = bsl_r(v132, add_r(v105, splat(1u32 as u32)), v105);
								v135 = bic_r(v117, v131);
								v136 = bsl_w(v135, v121, v104);
								v137 = any(&v135);
								if v137 {
									v141 = bsl_r(v135, add_r(v103, splat(1u32 as u32)), v103);
									(v102, v103, v104, v105, v106, v107) = (v135, v141, v136, v134, v130, v131);
									continue 'l13;
								} else {
									(v110, v111) = (v131, v130);
									break 'b18;
								}
							} else {
								(v110, v111) = (v107, v106);
								break 'b18;
							}
						} else {
							(v110, v111) = (v107, v106);
							break 'b18;
						}
					}
					v112 = bic_r(v1, v110);
					v113 = bsl_r(v112, v51, v111);
					v38 = v113;
					break 'b4;
				}
			}
		} else {
			v36 = i0002434917b9f10e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea79e477cc9ee416(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<1>, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v11: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	'b5: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b8: {
				v24 = (a4 as u32);
				v28 = lda_u64(add64(a0, splat64(((a1.wrapping_add(144u32) as u64)) as u64)), v3);
				v32 = cne_r(and_r(ne64(v28, splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
				v33 = and_r(v3, v32);
				v34 = bic_r(v3, v32);
				v35 = any(&v33);
				if v35 {
					'b10: {
						v41 = bsl_r(v33, splat(a1 as u32), splat(0u32 as u32));
						if v35 {
							(v47, v48, v49, v50, v51, v52, v53, v54) = (v33, v41, splat64(0u64 as u64), splat(v11 as u32), splat(v11 as u32), splat(0u32 as u32), splat(0u32 as u32), v9);
							'l9: loop {
								'b17: {
									v58 = lda_u32(add64(a0, cat_w(add_r(v48, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v62 = lda_u64(add64(a0, cat_w(add_r(v48, splat(144u32 as u32)), R([vdupq_n_u32(0); 1]))), v47);
									v63 = bsl_w(v47, v62, v49);
									v65 = and_r(clt_r(a2, v58), splat(1));
									v72 = cne_r(and_r(and_r(v65, and_r(ne64(v63, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
									v73 = and_r(v47, v72);
									v74 = bic_r(v47, v72);
									v75 = any(&v73);
									if v75 {
										v85 = lda_u32(add64(a0, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v88 = cne_r(and_r(v85, splat(64u32 as u32)), splat(0u32 as u32));
										v89 = and_r(v73, v88);
										v90 = bic_r(v73, v88);
										v92 = bsl_r(v90, v48, bsl_r(v89, splat(v24 as u32), v50));
										v94 = add_r(v92, (lo::<1, 2>(v63)));
										v98 = lda_u64(add64(a0, cat_w(add_r(v48, splat(152u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v102 = lda_u32(add64(a0, cat_w(add_r(v48, splat(160u32 as u32)), R([vdupq_n_u32(0); 1]))), v73);
										v104 = and_r(ne64(v98, splat64(0u64 as u64)), splat(1));
										v108 = and_r(and_r(v104, and_r(clt_r(a2, v102), splat(1))), splat(0xff));
										v110 = add_r(v48, (lo::<1, 2>(v98)));
										v113 = cne_r(v108, splat((0i64 as i32) as u32));
										v114 = and_r(v73, v113);
										v115 = bic_r(v73, v113);
										v117 = bsl_r(v115, v94, bsl_r(v114, v110, v51));
										v118 = bsl_r(v73, v117, v48);
										(v121, v122, v123) = (v118, v92, v117);
										break 'b17;
									} else {
										(v121, v122, v123) = (v48, v50, v51);
										break 'b17;
									}
								}
								v124 = bsl_r(v74, v121, v52);
								v125 = bsl_r(v74, v58, v53);
								v126 = orr_r(v54, v74);
								v127 = bic_r(v47, v126);
								v128 = any(&v127);
								if v128 {
									(v47, v48, v49, v50, v51, v52, v53, v54) = (v127, v121, v63, v122, v123, v124, v125, v126);
									continue 'l9;
								} else {
									(v77, v78) = (v125, v124);
									break 'b10;
								}
							}
						} else {
							(v77, v78) = (splat(0u32 as u32), splat(0u32 as u32));
							break 'b10;
						}
					}
					if v35 {
						v132 = sub_r(a2, v77);
						v134 = i9139fec58ed4dc0a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v33, a0, add_r(v78, splat(40u32 as u32)), v132, a3);
						v135 = bsl_w(v33, v134, splat64(0u64 as u64));
						v44 = v135;
						break 'b8;
					} else {
						v44 = splat64(0u64 as u64);
						break 'b8;
					}
				} else {
					v44 = splat64(0u64 as u64);
					break 'b8;
				}
			}
			v45 = any(&v34);
			if v45 {
				v141 = lda_u32(add64(a0, splat64(((a1.wrapping_add(8u32) as u64)) as u64)), v34);
				v142 = sub_r(a2, v141);
				v144 = i9139fec58ed4dc0a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v34, a0, splat(a1.wrapping_add(40u32) as u32), v142, a3);
				v145 = bsl_w(v34, v144, v44);
				v39 = v145;
				break 'b5;
			} else {
				v39 = v44;
				break 'b5;
			}
		} else {
			v37 = i77ab6283cb959622(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa3bf6f3526a2dd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v299: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v446: u32;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v358: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v366: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v477: u32;
	let mut v478: u64;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v501: R<1>;
	let mut v507: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v515: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v372: R<2>;
	let mut v377: R<2>;
	let mut v378: i32;
	let mut v382: R<1>;
	let mut v407: bool;
	let mut v403: R<1>;
	let mut v549: R<1>;
	let mut v551: R<2>;
	let mut v556: R<1>;
	let mut v562: R<1>;
	let mut v579: R<1>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v398: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v567: u32;
	let mut v568: u64;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v589: bool;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v409: R<1>;
	let mut v412: R<2>;
	let mut v577: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v435: R<1>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v631: R<1>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v646: u64;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v662: u32;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v667: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v13, v122);
		v124 = bic_r(v13, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = if833a8fff13ccf5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v199, v172);
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = (cx.fp as u64).wrapping_add(23552);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = (cx.fp as u64).wrapping_add(25088);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
						v215 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 48);
						core::ptr::copy((v213 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
						v219 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v221 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(add_r(splat(v221 as u32), mul_r(splat(128u32 as u32), v219)), splat(8u32 as u32));
						v227 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v224), 1);
						v228 = cne_r(v227, splat(0u32 as u32));
						v229 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v147, v150, v105, v172);
						v231 = cne_r(v229, splat(4294967295u32 as u32));
						v232 = and_r(v188, v231);
						v233 = any(&v232);
						if v233 {
							v236 = i64a52b08b7040ed2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v232, v77, v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v238 = ceq_r(v236, splat(4294967295u32 as u32));
							v239 = and_r(v232, v238);
							v240 = orr_r(v187, v239);
							v241 = bic_r(v232, v240);
							v242 = any(&v241);
							if v242 {
								'b25: {
									v249 = mul_r(splat(4u32 as u32), v236);
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
									v255 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v252), 1);
									v256 = cat_w(v255, R([vdupq_n_u32(0); 1]));
									v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(1u32 as u32))));
									v262 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v259), 1);
									v265 = add64(v256, sx64(v262));
									v266 = cne_r(v201, splat(268435455u32 as u32));
									v269 = and_r(v266, cne_r(v201, splat(268435454u32 as u32)));
									v270 = and_r(v241, v269);
									v271 = any(&v270);
									if v271 {
										v274 = add_r(splat(5u32 as u32), v176);
										v278 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v270, v274), 4);
										v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v270, v77, v278);
										(v297, v298) = (v270, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v299 = any(&v297);
												if v299 {
													v307 = clt_r(v298, v205);
													v308 = and_r(v297, v307);
													v309 = any(&v308);
													if v309 {
														v312 = (words1(v298)[first(&v308) & 15] as u32);
														v313 = i0bd45b97d35062db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v312);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v279, v201, v298, v313);
														v315 = bic_r(v308, v240);
														v316 = any(&v315);
														if v316 {
															v320 = bsl_r(v315, add_r(v298, splat(1u32 as u32)), v298);
															(v297, v298) = (v315, v320);
															continue 'l24;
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
											'b48: {
												v301 = bic_r(v270, v240);
												v302 = v228;
												v303 = and_r(v301, v302);
												v304 = any(&v303);
												if v304 {
													v323 = i401e3b07aa37fc04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v77, v138, v147, v206, v150, v105);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v279, v201, v205, v323);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v328 = eq64(v256, splat64((0i64 as i64) as u64));
											v329 = bic_r(v301, v328);
											v331 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v333 = lda_u64(add64(v279, splat64(600u64 as u64)), v301);
											v338 = add64(v279, add64(v333, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v339 = v331;
											sta_u32(v338, v301, v339);
											i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v301, v279, v201, v339);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v284 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
								v287 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v284), 1);
								v288 = eq64(v256, v265);
								v291 = orr_r(v288, ceq_r(v287, splat(268435455u32 as u32)));
								v292 = and_r(v241, v291);
								v293 = orr_r(v240, v292);
								v294 = bic_r(v241, v293);
								v295 = any(&v294);
								if v295 {
									'b45: {
										v343 = i9ee9949d1c85ce47(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, v138, v147, v150, v105, v172);
										v344 = add_r(splat(5u32 as u32), v343);
										v348 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v294, v344), 4);
										v349 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, v77, v348);
										v351 = lt64s(splat64((0i64 as i64) as u64), v256);
										v352 = and_r(v294, v351);
										v353 = any(&v352);
										if v353 {
											(v364, v365) = (v352, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v366 = any(&v364);
													if v366 {
														v385 = clt_r(v365, v205);
														v386 = and_r(v364, v385);
														v387 = any(&v386);
														if v387 {
															v390 = (words1(v365)[first(&v386) & 15] as u32);
															v391 = i0bd45b97d35062db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v390);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v349, v287, v365, v391);
															v393 = bic_r(v386, v293);
															v394 = any(&v393);
															if v394 {
																v398 = bsl_r(v393, add_r(v365, splat(1u32 as u32)), v365);
																(v364, v365) = (v393, v398);
																continue 'l44;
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
												v368 = bic_r(v352, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v368, v349, v287, v205, v256);
												v370 = ((-1i64 as i32) as u32);
												v372 = lda_u64(add64(v349, splat64(600u64 as u64)), v368);
												v377 = add64(v349, add64(v372, cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))));
												v378 = (v370 as i32);
												sta_u32(v377, v368, splat(v378 as u32));
												i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v368, v349, v287, splat(v378 as u32));
												v382 = bsl_r(v368, add_r(v287, splat(1u32 as u32)), v287);
												v358 = v382;
												break 'b45;
											}
										} else {
											v358 = v287;
											break 'b45;
										}
									}
									'b60: {
										v360 = lt64s(splat64((0i64 as i64) as u64), v265);
										v361 = and_r(v294, v360);
										v362 = any(&v361);
										if v362 {
											(v405, v406) = (v361, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v407 = any(&v405);
													if v407 {
														v422 = clt_r(v406, v205);
														v423 = and_r(v405, v422);
														v424 = any(&v423);
														if v424 {
															v427 = (words1(v406)[first(&v423) & 15] as u32);
															v428 = i0bd45b97d35062db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v427);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v349, v358, v406, v428);
															v430 = bic_r(v423, v293);
															v431 = any(&v430);
															if v431 {
																v435 = bsl_r(v430, add_r(v406, splat(1u32 as u32)), v406);
																(v405, v406) = (v430, v435);
																continue 'l59;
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
												v409 = bic_r(v361, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v349, v358, v205, v265);
												v412 = lda_u64(add64(v349, splat64(600u64 as u64)), v409);
												sta_u32(add64(v349, add64(v412, cat_w(mul_r(splat(4u32 as u32), v358), R([vdupq_n_u32(0); 1])))), v409, splat((1i64 as i32) as u32));
												i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v349, v358, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v403 = orr_r(v293, v294);
									v245 = v403;
									break 'b19;
								} else {
									v245 = v293;
									break 'b19;
								}
							} else {
								v245 = v240;
								break 'b19;
							}
						} else {
							v245 = v187;
							break 'b19;
						}
					}
					v246 = bic_r(v188, v245);
					v247 = any(&v246);
					if v247 {
						v439 = ceq_r(v201, splat(268435455u32 as u32));
						v440 = and_r(v246, v439);
						v441 = orr_r(v245, v440);
						v442 = bic_r(v246, v441);
						v443 = any(&v442);
						if v443 {
							'b39: {
								v446 = (((v154 as u64)) as *const u32).read_unaligned();
								v450 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v446 as u32), v105), splat(2u32 as u32))));
								v453 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v442, v450), 1);
								v455 = v453;
								v456 = v228;
								v457 = and_r(v442, v456);
								v458 = (cx.fp as u64).wrapping_add(23584);
								v459 = (((base_on(&v457, (v458 as u64)) as u64)) as *const u32).read_unaligned();
								v461 = and_r(v228, splat(if ((v459 != 0u32)) { u32::MAX } else { 0 }));
								v462 = v461;
								v463 = and_r(v442, v462);
								v464 = any(&v463);
								if v464 {
									v467 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v468 = i337b3fcc930ce593(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v467);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v471 = v455;
								v473 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v474 = and_r(v442, v473);
								v475 = any(&v474);
								if v475 {
									'b61: {
										v477 = (((v207 as u64)) as *const u32).read_unaligned();
										v478 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, v77, v477);
										v479 = i970220260d1350c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
										v480 = mul_r(splat(8u32 as u32), v201);
										v483 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(0u32 as u32))));
										{ let i = words1(v483); stj_u32(v474, v175, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v489 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
										{ let i = words1(v489); stj_u32(v474, v479, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v495 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
										{ let i = words1(v495); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v501 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(3u32 as u32))));
										{ let i = words1(v501); stj_u32(v474, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v507 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(4u32 as u32))));
										v509 = add64(splat64(v478 as u64), cat_w(v507, R([vdupq_n_u32(0); 1])));
										v510 = and_r(v474, v462);
										v511 = bic_r(v474, v462);
										v512 = any(&v510);
										if v512 {
											v519 = mul_r(splat(8u32 as u32), v175);
											v522 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(2u32 as u32))));
											v525 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v522), 1);
											v528 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(1u32 as u32))));
											v531 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v528), 1);
											v532 = sub_r(v531, splat(1u32 as u32));
											v533 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v77 as u64); 16], &v510, 176);
											v535 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v525, v479);
											v536 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v535);
											v538 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v510, 80);
											v540 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v536, v479, v532);
											v541 = lo::<1, 2>(v540);
											v544 = v541;
											break 'b61;
										} else {
											v544 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v507); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), v544), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(5u32 as u32))));
										v551 = add64(splat64(v478 as u64), cat_w(v549, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v549); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v556 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(6u32 as u32))));
										{ let i = words1(v556); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(7u32 as u32))));
										{ let i = words1(v562); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v512 {
											v567 = (((v210 as u64)) as *const u32).read_unaligned();
											v568 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, v77, v567);
											v569 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v571 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i6320653ccf2bc4d0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v568 as u64), v176, v569, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v571, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v577 = orr_r(v441, v474);
									v515 = v577;
									break 'b55;
								} else {
									v515 = v441;
									break 'b55;
								}
							}
							v516 = bic_r(v442, v515);
							v517 = any(&v516);
							if v517 {
								v579 = add_r(splat(5u32 as u32), v176);
								v583 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v516, v579), 4);
								v584 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v77, v583);
								(v587, v588) = (v516, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v589 = any(&v587);
										if v589 {
											v596 = clt_r(v588, v205);
											v597 = and_r(v587, v596);
											v598 = any(&v597);
											if v598 {
												v601 = (words1(v588)[first(&v597) & 15] as u32);
												v602 = i0bd45b97d35062db(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v150 as u64), v105, v200, v601);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v584, v201, v588, v602);
												v604 = bic_r(v597, v515);
												v605 = any(&v604);
												if v605 {
													v609 = bsl_r(v604, add_r(v588, splat(1u32 as u32)), v588);
													(v587, v588) = (v604, v609);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v591 = and_r(v516, v456);
										v592 = bic_r(v516, v456);
										v593 = any(&v591);
										if v593 {
											v612 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v138, v147, v150, v105, v172, v174);
											v613 = i72947beec3399778(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v77, v138, v141, v144, v147, v206, v150, v153, v105, v200, v612, v172, v174);
											v616 = v613;
											break 'b86;
										} else {
											v616 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v617 = bsl_r(v592, splat(4294967295u32 as u32), v616);
										if v593 {
											v622 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v617), splat(2u32 as u32))));
											v625 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v591, v622), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v584, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v625), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v631 = v471;
										v633 = lda_u64(add64(v584, splat64(600u64 as u64)), v516);
										v638 = add64(v584, add64(v633, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v639 = v631;
										sta_u32(v638, v516, v639);
										i574ac517d3e85929(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v516, v584, v201, v639);
										v642 = and_r(v516, v462);
										v643 = any(&v642);
										if v643 {
											v645 = (((v210 as u64)) as *const u32).read_unaligned();
											v646 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v645);
											v647 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v648 = i970220260d1350c5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
											v649 = cne_r(v648, splat(4294967295u32 as u32));
											v650 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i6320653ccf2bc4d0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, splat64(v77 as u64), splat64(v147 as u64), splat64(v206 as u64), splat64(v646 as u64), v176, v647, v205, v649, orr_r(v650, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v658 = and_r(v461, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v659 = and_r(v516, v658);
									v660 = any(&v659);
									if v660 {
										v662 = (((v210 as u64)) as *const u32).read_unaligned();
										v663 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v662);
										v664 = (((v207 as u64)) as *const u32).read_unaligned();
										v665 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v664);
										v667 = (((v665.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i334aa10390115afc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, splat64(v663 as u64), splat(v667 as u32), v176, v584, v201);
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
					return ;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa481cc22af1dfe(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v21: bool;
	let mut v22: u32;
	let mut v26: bool;
	let mut v23: u32;
	let mut v24: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: bool;
	let mut v37: bool;
	let mut v38: u32;
	let mut v47: u32;
	let mut v90: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v71: bool;
	let mut v74: bool;
	let mut v75: u32;
	let mut v77: u32;
	let mut v80: u32;
	let mut v85: u32;
	'b4: {
		v2 = k;
		v7 = 0u32;
		v16 = a0.wrapping_add(240u64);
		v17 = (((v16 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v20, v21, v22) = (0u32, false, v7);
			'l3: loop {
				'b9: {
					v23 = v20.checked_div(128u32).unwrap_or(0);
					v24 = any(&v2);
					if v24 {
						'b10: {
							v40 = v23.wrapping_mul(128u32);
							v41 = v20.wrapping_add(256u32);
							v42 = (v41 < a2);
							if v42 {
								v47 = v41;
								break 'b10;
							} else {
								v47 = a2;
								break 'b10;
							}
						}
						if ((v40 < v47)) {
							(v30, v31, v32) = (v21, v23, v22);
							'l17: loop {
								'b22: {
									v33 = splat(if v30 { u32::MAX } else { 0 });
									v34 = bic_r(v2, v33);
									v35 = any(&v34);
									if v35 {
										v52 = (cx.fp as u64).wrapping_add(13312);
										core::ptr::copy((v16 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
										v54 = (cx.fp as u64).wrapping_add(13348);
										v55 = (((v54 as u64)) as *const u32).read_unaligned();
										v56 = (cx.fp as u64).wrapping_add(13400);
										v57 = (((v56 as u64)) as *const u32).read_unaligned();
										v64 = if any(&v34) { v55.wrapping_add(a1.wrapping_mul(v57).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)) } else { v32 };
										v68 = (((v17.wrapping_add(((v64.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
										v71 = if any(&v34) { ((v68.wrapping_shr(16u32 as u32) != 0u32)) } else { v30 };
										(v74, v75) = (v71, v64);
										break 'b22;
									} else {
										(v74, v75) = (v30, v32);
										break 'b22;
									}
								}
								if v24 {
									v77 = v31.wrapping_add(1u32);
									if v24 {
										'b29: {
											v80 = v77.wrapping_mul(128u32);
											if v42 {
												v85 = v41;
												break 'b29;
											} else {
												v85 = a2;
												break 'b29;
											}
										}
										if ((v80 < v85)) {
											(v30, v31, v32) = (v74, v77, v75);
											continue 'l17;
										} else {
											(v37, v38) = (v74, v75);
											break 'b9;
										}
									} else {
										(v37, v38) = (v74, v75);
										break 'b9;
									}
								} else {
									(v37, v38) = (v74, v75);
									break 'b9;
								}
							}
						} else {
							(v37, v38) = (v21, v22);
							break 'b9;
						}
					} else {
						(v37, v38) = (v21, v22);
						break 'b9;
					}
				}
				if v24 {
					v90 = v20.wrapping_add(2048u32);
					if v24 {
						if ((v90 < a2)) {
							(v20, v21, v22) = (v90, v37, v38);
							continue 'l3;
						} else {
							v26 = v37;
							break 'b4;
						}
					} else {
						v26 = v37;
						break 'b4;
					}
				} else {
					v26 = v37;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieabe41f0388f5b70(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v11: i64;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v48: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = 0i64;
		v18 = (l64(a0)[first(&v4) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = ia211e2d140ad8982(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v4, v29, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v11 as u64), splat64(v11 as u64), v9, splat64(v11 as u64), splat(if v10 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v48 = any(&v35);
					if v48 {
						v57 = cne_r(v36, splat(4294967295u32 as u32));
						v58 = and_r(v35, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ic67422563658cb59(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, a0, v36);
								v63 = bsl_w(v58, v62, v37);
								v64 = i5a5b9427b9e84a36(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v58, a0, v36);
								v65 = bsl_w(v58, v64, v38);
								v66 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v39);
								v67 = add64(a0, splat64(180u64 as u64));
								v68 = lda_u32(v67, v58);
								v69 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v58, a0, v68, v36);
								v70 = fla((cx.fp as u64).wrapping_add(16640), 80);
								v71 = (l64(a0)[first(&v58) & 15] as u64);
								v73 = eq64(a0, splat64(v71 as u64));
								v74 = bic_r(v58, v73);
								v75 = any(&v74);
								if v75 {
									i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v58, a0, v69);
									v79 = fla((cx.fp as u64).wrapping_add(28672), 80);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v58, 80);
									break 'b12;
								} else {
									idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v58, v71, v69);
									v83 = fla((cx.fp as u64).wrapping_add(28672), 80);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v58, 80);
									break 'b12;
								}
							}
							'b17: {
								v86 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v58, v70, v36, splat(4u32 as u32));
								v87 = bsl_w(v58, v86, v40);
								v89 = lda_u32(add64(a1, splat64(412u64 as u64)), v58);
								v91 = bsl_w(v58, cat_w(v89, R([vdupq_n_u32(0); 1])), v41);
								v93 = eq64(v87, v91);
								v94 = and_r(v58, v93);
								v95 = bic_r(v58, v94);
								v96 = bic_r(v95, v42);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = lda_u32(v67, v96);
										v100 = ic161a5327536e3bb(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v96, a0, v99, v36);
										v101 = (l64(a0)[first(&v96) & 15] as u64);
										v103 = eq64(a0, splat64(v101 as u64));
										v104 = bic_r(v96, v103);
										v105 = any(&v104);
										if v105 {
											i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v96, a0, v100);
											v118 = fla((cx.fp as u64).wrapping_add(28672), 80);
											cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v96, 80);
											break 'b18;
										} else {
											idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v96, v101, v100);
											v122 = fla((cx.fp as u64).wrapping_add(28672), 80);
											cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(28672), &v96, 80);
											break 'b18;
										}
									}
									v125 = i9fd181472bd6be7b(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v96, v70, v36, splat(5u32 as u32));
									v126 = bsl_w(v96, v125, v43);
									v127 = ic024ed54bc4d68a4(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a0, a2, a3, v63, v65);
									v128 = ie94a4b1d71b02baf(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v96, a1, v126, v127);
									v130 = ceq_r(v128, splat(4294967295u32 as u32));
									v131 = and_r(v96, v130);
									v132 = bsl_r(v131, splat(if false { u32::MAX } else { 0 }), v44);
									v133 = orr_r(v42, v131);
									v134 = bic_r(v96, v94);
									v135 = bic_r(v134, v133);
									v136 = any(&v135);
									if v136 {
										v138 = i75f30c54b910f76b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v135, a0, a2, a3, v63, v65, splat(0u32 as u32));
										v140 = ceq_r(v138, splat(4294967295u32 as u32));
										v141 = and_r(v135, v140);
										v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v132);
										v143 = orr_r(v133, v141);
										v144 = bic_r(v135, v94);
										v145 = bic_r(v144, v143);
										v146 = any(&v145);
										if v146 {
											v149 = cat_w(v138, R([vdupq_n_u32(0); 1]));
											v150 = fla((cx.fp as u64).wrapping_add(9472), 8);
											v151 = ic201add96c18e3cc(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v145, a0, a2, v149, v150);
											v153 = cne_r(v151, splat(1u32 as u32));
											v154 = and_r(v145, v153);
											v155 = bsl_r(v154, splat(if false { u32::MAX } else { 0 }), v142);
											v156 = orr_r(v143, v154);
											v157 = bic_r(v145, v94);
											v158 = bic_r(v157, v156);
											v159 = v45;
											v160 = and_r(v158, v159);
											v161 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
											v164 = and_r(v45, ne64(v46, v161));
											v165 = and_r(v158, v164);
											v166 = bsl_r(v165, splat(if false { u32::MAX } else { 0 }), v155);
											v167 = orr_r(v156, v165);
											v168 = bic_r(v158, v94);
											v169 = bic_r(v168, v167);
											v170 = bsl_r(v169, splat(if true { u32::MAX } else { 0 }), v47);
											v171 = bsl_r(v169, splat(if true { u32::MAX } else { 0 }), v45);
											v172 = ld64n((cx.fp as u64).wrapping_add(9472) as u64);
											v173 = bsl_w(v169, v172, v46);
											(v108, v109, v110, v111, v112, v113) = (v167, v126, v166, v171, v173, v170);
											break 'b17;
										} else {
											(v108, v109, v110, v111, v112, v113) = (v143, v126, v142, v45, v46, v47);
											break 'b17;
										}
									} else {
										(v108, v109, v110, v111, v112, v113) = (v133, v126, v132, v45, v46, v47);
										break 'b17;
									}
								} else {
									(v108, v109, v110, v111, v112, v113) = (v42, v43, v44, v45, v46, v47);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v108);
							v115 = any(&v114);
							if v115 {
								v176 = ia211e2d140ad8982(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v114, a0, a2, a3, v66, v63, v65);
								v177 = bsl_r(v114, v176, v36);
								(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47) = (v114, v177, v63, v65, v66, v87, v91, v108, v109, v110, v111, v112, v113);
								continue 'l3;
							} else {
								(v50, v51, v52) = (v108, v113, v110);
								break 'b9;
							}
						} else {
							(v50, v51, v52) = (v42, v47, v44);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v42, v47, v44);
						break 'b9;
					}
				}
				v53 = bic_r(v4, v50);
				v54 = bsl_r(v53, v51, v52);
				v33 = v54;
				break 'b4;
			}
		} else {
			v31 = idfd1eea7b41f6e98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, a2, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb3211150c8960d2(cx: Cx) {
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
	iad81ec831e40bf25(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb64a36e99a29449(cx: Cx) {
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
	iae7b2d49bd0f0006(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb751c38f05fe2de(cx: Cx) {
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
	i9f0a5be0194fffee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb8d3f813f6ab023(cx: Cx) {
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
	i4c7af80476512454(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_seed_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb97ce723eab7d60(cx: Cx) {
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
	i32cad0c6aaadd021(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebc7ec493eb0f00c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v42: R<2>;
	let mut v48: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = mul_r(splat(8u32 as u32), a3);
	v20 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v22 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v20)));
	v28 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v34 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v36 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v34)));
	v42 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v48 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v54 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v14, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v56 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, (lo::<1, 2>(v54)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v22, v28), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, add64(v36, v42), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, v56, |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i253c10dbddb747fa(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, v48, add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}

