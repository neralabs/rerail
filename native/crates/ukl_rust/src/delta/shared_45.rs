//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
pub(super) unsafe fn i74f62ded78d66c22(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v130: R<2>;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v131: R<2>;
	let mut v134: u32;
	let mut v135: u64;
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
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: R<4>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v204: R<4>;
	let mut v208: u64;
	let mut v212: u32;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v243: u64;
	let mut v244: R<2>;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v342: u64;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v352: R<2>;
	let mut v265: R<2>;
	let mut v266: u32;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v273: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v353: bool;
	let mut v284: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: u32;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v372: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v378: u64;
	let mut v381: R<2>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v387: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v300: R<2>;
	let mut v302: R<4>;
	let mut v303: u32;
	let mut v304: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v523: u32;
	let mut v527: R<2>;
	let mut v311: R<2>;
	let mut v333: R<2>;
	let mut v397: R<2>;
	let mut v398: R<4>;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<4>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: bool;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: bool;
	let mut v421: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v435: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v438: R<4>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v436: bool;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v521: R<2>;
	let mut v462: R<4>;
	let mut v464: R<4>;
	let mut v466: R<4>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v476: R<2>;
	let mut v478: R<4>;
	let mut v484: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64 + 7936);
	v75 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64 + 50176);
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v74 as u64) as *mut u8, 176); }
	v80 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v17, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v17, v119);
		v121 = bic_r(v17, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b15: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = if56df3674ff24be6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), v180, splat(v169 as u32));
					v182 = v150.wrapping_add(320u64);
					v183 = (((v182 as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = fla(cx.fp as u64 + 22784, 48);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = fla(cx.fp as u64 + 24320, 48);
					v194 = splat(if ((v188 == v188)) { u32::MAX } else { 0 });
					v195 = bic_r(v165, v194);
					v197 = splat(if ((v191 == v191)) { u32::MAX } else { 0 });
					v198 = bic_r(v165, v197);
					v199 = orr_r(v195, v198);
					v200 = any(&v199);
					if v200 {
						i9d5e398d9abab200(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, splat64(v188 as u64), splat64(v191 as u64), 5u32, v171, 2u32);
						v204 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v165, 48);
						break 'b15;
					} else {
						i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
						v208 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v208 as u64); 8], &v165, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v165, 48);
				v212 = (((v151 as u64)) as *const u32).read_unaligned();
				v216 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v212 as u32), v102), splat(2u32 as u32))));
				v219 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v216), 1);
				v220 = v219;
				v221 = ia766c9e9a1cbab0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
				v222 = cne_r(v221, splat(4294967295u32 as u32));
				v223 = i6d30cfdcc7677d7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169, v171);
				v224 = i486b6b9a30d8f0eb(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223);
				v225 = and_r(v224, splat(v184 as u32));
				(v227, v228, v229, v230, v231) = (v165, splat(0u32 as u32), v225, splat(if false { u32::MAX } else { 0 }), v48);
				'l16: loop {
					'b21: {
						v232 = any(&v227);
						if v232 {
							v238 = cle_r(v228, splat(v184 as u32));
							v239 = and_r(v227, v238);
							v240 = any(&v239);
							if v240 {
								'b26: {
									v243 = v150.wrapping_add(384u64);
									v244 = mul_r(splat(16u32 as u32), v229);
									v246 = add64(splat64(v243 as u64), cat_w(v244, R([vdupq_n_u32(0); 2])));
									v247 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v239); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v249 = ceq_r(v247, splat(0u32 as u32));
									v250 = and_r(v239, v249);
									v251 = any(&v250);
									if v251 {
										v255 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v102, splat(1u32 as u32))); let b = bits(&v250); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v256 = bsl_r(v250, v255, v247);
										v259 = v256;
										break 'b26;
									} else {
										v259 = v247;
										break 'b26;
									}
								}
								'b33: {
									v261 = ceq_r(v259, splat(0u32 as u32));
									v262 = and_r(v239, v261);
									v263 = any(&v262);
									if v263 {
										v265 = bsl_r(v262, splat(if true { u32::MAX } else { 0 }), v230);
										v266 = (((v182 as u64)) as *const u32).read_unaligned();
										v268 = 384u32.wrapping_add(16u32.wrapping_mul(v266));
										v270 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v271 = 8u32.wrapping_mul(v270);
										v273 = add_r(splat(v268 as u32), mul_r(splat(v271 as u32), v229));
										(v282, v283) = (v262, splat(0u32 as u32));
										'l32: loop {
											'b45: {
												v284 = any(&v282);
												if v284 {
													v289 = add_r(v181, splat(8u32 as u32));
													v292 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v282, v289), 1);
													v294 = clt_r(v283, v292);
													v295 = and_r(v282, v294);
													v296 = any(&v295);
													if v296 {
														v300 = add_r(v273, mul_r(splat(8u32 as u32), v283));
														v302 = add64(splat64(v150 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
														v303 = (words2(v283)[first(&v295)] as u32);
														v304 = ic01dc1c3acbe2254(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v295, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v303);
														{ let i = words2(v300); stj_u64(v295, v304, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v306 = bic_r(v295, v164);
														v307 = any(&v306);
														if v307 {
															v311 = bsl_r(v306, add_r(v283, splat(1u32 as u32)), v283);
															(v282, v283) = (v306, v311);
															continue 'l32;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v286 = bic_r(v262, v164);
											v287 = orr_r(v231, v286);
											(v276, v277) = (v287, v265);
											break 'b33;
										}
									} else {
										(v276, v277) = (v231, v230);
										break 'b33;
									}
								}
								'b46: {
									v278 = bic_r(v239, v276);
									v279 = bic_r(v278, v164);
									v280 = any(&v279);
									if v280 {
										v315 = ib61f34b8f50c893c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v279, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223, sub_r(v259, splat(1u32 as u32)), v169, v171);
										v316 = v315;
										v317 = and_r(v279, v316);
										v318 = orr_r(v276, v317);
										v319 = bic_r(v279, v318);
										v320 = bic_r(v319, v164);
										v323 = bsl_r(v320, and_r(add_r(v229, splat(1u32 as u32)), splat(v184 as u32)), v229);
										(v326, v327) = (v318, v323);
										break 'b46;
									} else {
										(v326, v327) = (v276, v229);
										break 'b46;
									}
								}
								v328 = bic_r(v239, v326);
								v329 = bic_r(v328, v164);
								v330 = any(&v329);
								if v330 {
									v333 = bsl_r(v329, add_r(v228, splat(1u32 as u32)), v228);
									(v227, v228, v229, v230, v231) = (v329, v333, v327, v277, v326);
									continue 'l16;
								} else {
									(v234, v235) = (v327, v277);
									break 'b21;
								}
							} else {
								(v234, v235) = (v229, v230);
								break 'b21;
							}
						} else {
							(v234, v235) = (v229, v230);
							break 'b21;
						}
					}
					if v166 {
						'b31: {
							v336 = v222;
							v337 = and_r(v165, v336);
							v338 = bic_r(v165, v336);
							v339 = any(&v337);
							if v339 {
								v342 = v150.wrapping_add(384u64);
								v345 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(1u32 as u32)));
								v347 = add64(splat64(v342 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
								{ let a = at(0u64.wrapping_add((v342 as u64)), v345, 1); let xs = words2(v220); let ys = [0; 8]; let b = bits(&v337); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
								v352 = v235;
								break 'b31;
							} else {
								v352 = splat(if v60 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b42: {
							v353 = any(&v338);
							if v353 {
								'b47: {
									v355 = and_r(v223, splat(2147483647u32 as u32));
									v357 = add_r(splat(v171.wrapping_mul(8u32) as u32), v355);
									v359 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v362 = add_r(add_r(splat(v359 as u32), mul_r(splat(128u32 as u32), v357)), splat(8u32 as u32));
									v365 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v338, v362), 1);
									v366 = cne_r(v365, splat(0u32 as u32));
									v367 = v366;
									v368 = and_r(v338, v367);
									v369 = any(&v368);
									if v369 {
										v378 = v150.wrapping_add(384u64);
										v381 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(2u32 as u32)));
										v383 = add64(splat64(v378 as u64), cat_w(v381, R([vdupq_n_u32(0); 2])));
										v384 = i9d25e8e5cfb9b1c3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v368, splat64(v74 as u64), splat64(v135 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102);
										{ let a = at(0u64.wrapping_add((v378 as u64)), v381, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v384)))); let ys = [0; 8]; let b = bits(&v368); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v391 = ceq_r(v235, R([vdupq_n_u32(0); 2]));
								v392 = and_r(v338, v391);
								v393 = bic_r(v338, v391);
								v394 = bsl_r(v392, splat(if false { u32::MAX } else { 0 }), v352);
								v395 = any(&v393);
								if v395 {
									'b60: {
										v397 = and_r(v393, v367);
										v398 = fla(cx.fp as u64 + 22816, 48);
										v399 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v402 = and_r(v366, cne_r(v399, splat(0u32 as u32)));
										v403 = and_r(v393, v402);
										v404 = bic_r(v393, v402);
										v405 = any(&v403);
										if v405 {
											v408 = fla(cx.fp as u64 + 27904, 128);
											v409 = i966a57ea0f329ccd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v408);
											v410 = i4281fbcffc0ebb7f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v144 as u64), v185, v355, v408, v409);
											v412 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v413 = and_r(v403, v412);
											v414 = bic_r(v403, v412);
											v415 = ceq_r(v410, splat(0u32 as u32));
											v416 = bsl_r(v413, v415, v394);
											v417 = any(&v414);
											if v417 {
												'b67: {
													v423 = v415;
													v424 = and_r(v414, v423);
													v425 = bic_r(v414, v423);
													v426 = any(&v424);
													if v426 {
														'b70: {
															v429 = ceq_r(v172, splat(4294967295u32 as u32));
															v430 = v429;
															v431 = bic_r(v424, v430);
															v432 = any(&v431);
															if v432 {
																v438 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v431, 176);
																v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
																v446 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v431, v443), 1);
																v447 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v431, v438, splat64(v150 as u64), v234, v409, v446);
																v449 = bsl_r(v431, ceq_r(v447, splat(4294967295u32 as u32)), v429);
																v452 = v449;
																break 'b70;
															} else {
																v452 = v429;
																break 'b70;
															}
														}
														v453 = bsl_r(v424, v452, v416);
														v435 = v453;
														break 'b67;
													} else {
														v435 = v416;
														break 'b67;
													}
												}
												v436 = any(&v425);
												if v436 {
													'b76: {
														v456 = ceq_r(and_r(v410, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v457 = v456;
														v458 = and_r(v425, v457);
														v459 = any(&v458);
														if v459 {
															v462 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v458, 176);
															v464 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v458, 48);
															v466 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v467 = fla(cx.fp as u64 + 38936, 48);
															v468 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v473 = lda_u32(add64(v466, mul64(cat_w(add_r(v468, v355), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v458);
															v474 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v458, v462, v473);
															v476 = sub_r(and_r(v410, splat(268435455u32 as u32)), splat(1u32 as u32));
															v478 = lda_u64(add64(v474, splat64(600u64 as u64)), v458);
															v484 = lda_u32(add64(v474, add64(v478, cat_w(mul_r(splat(4u32 as u32), v476), R([vdupq_n_u32(0); 2])))), v458);
															v486 = bsl_r(v458, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v456);
															v489 = v486;
															break 'b76;
														} else {
															v489 = v456;
															break 'b76;
														}
													}
													v490 = bsl_r(v425, v489, v435);
													v420 = v490;
													break 'b60;
												} else {
													v420 = v435;
													break 'b60;
												}
											} else {
												v420 = v416;
												break 'b60;
											}
										} else {
											v420 = v394;
											break 'b60;
										}
									}
									v421 = any(&v404);
									if v421 {
										'b73: {
											v492 = ceq_r(v172, splat(4294967295u32 as u32));
											v493 = v492;
											v494 = bic_r(v404, v493);
											v495 = any(&v494);
											if v495 {
												v498 = add_r(v181, splat(8u32 as u32));
												v501 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v494, v498), 1);
												v502 = fla(cx.fp as u64 + 33280, 176);
												cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v494, 176);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v510 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v494, v507), 1);
												v511 = i22b46bcbd4c282c1(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v494, v502, splat64(v150 as u64), v234, v501, v510);
												v512 = cne_r(v511, splat(4294967295u32 as u32));
												v513 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v514 = and_r(v512, splat(1));
												v517 = bsl_r(v494, ceq_r(v514, and_r(v513, splat(1))), v492);
												v520 = v517;
												break 'b73;
											} else {
												v520 = v492;
												break 'b73;
											}
										}
										v521 = bsl_r(v404, v520, v420);
										v372 = v521;
										break 'b42;
									} else {
										v372 = v420;
										break 'b42;
									}
								} else {
									v372 = v394;
									break 'b42;
								}
							} else {
								v372 = v352;
								break 'b42;
							}
						}
						v374 = ceq_r(v372, R([vdupq_n_u32(0); 2]));
						v375 = and_r(v165, v374);
						v376 = any(&v375);
						if v376 {
							v523 = (((v151 as u64)) as *const u32).read_unaligned();
							v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v523 as u32), v102), splat(3u32 as u32))));
							{ let i = words2(v527); stj_u32(v375, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `house_adds`, called.
pub(super) unsafe fn i752b9efc306bac7b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v43: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v99: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v45: R<2>;
	let mut v105: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v94: R<2>;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v132: bool;
	let mut v90: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v134: R<2>;
	let mut v183: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v186: R<4>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v177: R<2>;
	let mut v206: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v173: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v224: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v226: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v246: R<4>;
	let mut v248: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v263: R<2>;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	(v21, v22, v23, v24) = (v3, splat(0u32 as u32), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v25 = any(&v21);
			if v25 {
				v33 = clt_r(v22, a5);
				v34 = and_r(v21, v33);
				v35 = any(&v34);
				if v35 {
					(v40, v41, v42) = (v34, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b16: {
							v43 = any(&v40);
							if v43 {
								v55 = clt_r(v41, splat(4u32 as u32));
								v56 = and_r(v40, v55);
								v57 = any(&v56);
								if v57 {
									'b26: {
										v60 = v42;
										v61 = and_r(v56, v60);
										v62 = any(&v61);
										if v62 {
											v66 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v22));
											v67 = mul_r(splat(8u32 as u32), v41);
											v68 = add_r(v66, v67);
											v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v68), 1);
											v72 = v71;
											v75 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v67);
											v78 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v61, v75), 1);
											v81 = bsl_r(v61, eq64(v72, v78), v42);
											v84 = v81;
											break 'b26;
										} else {
											v84 = v42;
											break 'b26;
										}
									}
									v85 = bsl_r(v56, v84, v42);
									v86 = bic_r(v56, v23);
									v87 = any(&v86);
									if v87 {
										v90 = bsl_r(v86, add_r(v41, splat(1u32 as u32)), v41);
										(v40, v41, v42) = (v86, v90, v85);
										continue 'l7;
									} else {
										v45 = v85;
										break 'b16;
									}
								} else {
									v45 = v42;
									break 'b16;
								}
							} else {
								v45 = v42;
								break 'b16;
							}
						}
						v46 = bic_r(v34, v23);
						v47 = v45;
						v48 = and_r(v46, v47);
						v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v24);
						v50 = orr_r(v23, v48);
						v51 = bic_r(v34, v50);
						v52 = any(&v51);
						if v52 {
							v94 = bsl_r(v51, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23, v24) = (v51, v94, v50, v49);
							continue 'l1;
						} else {
							(v27, v28) = (v50, v49);
							break 'b6;
						}
					}
				} else {
					(v27, v28) = (v23, v24);
					break 'b6;
				}
			} else {
				(v27, v28) = (v23, v24);
				break 'b6;
			}
		}
		'b13: {
			v29 = bic_r(v3, v27);
			v30 = any(&v29);
			if v30 {
				(v101, v102, v103, v104) = (v29, splat(0u32 as u32), v27, v28);
				'l12: loop {
					'b25: {
						v105 = any(&v101);
						if v105 {
							v113 = clt_r(v102, a3);
							v114 = and_r(v101, v113);
							v115 = any(&v114);
							if v115 {
								v119 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v120 = mul_r(splat(4u32 as u32), v102);
								v125 = ld_u32((0u64.wrapping_add((v119 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v114, v120), 1);
								v126 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v125.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								(v129, v130, v131) = (v114, splat(0u32 as u32), v126);
								'l27: loop {
									'b38: {
										v132 = any(&v129);
										if v132 {
											v144 = clt_r(v130, splat(4u32 as u32));
											v145 = and_r(v129, v144);
											v146 = any(&v145);
											if v146 {
												'b46: {
													v149 = v131;
													v150 = and_r(v145, v149);
													v151 = any(&v150);
													if v151 {
														v154 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v150, splat64(a2 as u64), v102, v130);
														v156 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
														v158 = add_r(v156, mul_r(splat(8u32 as u32), v130));
														v161 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v150, v158), 1);
														v164 = bsl_r(v150, eq64(v154, v161), v131);
														v167 = v164;
														break 'b46;
													} else {
														v167 = v131;
														break 'b46;
													}
												}
												v168 = bsl_r(v145, v167, v131);
												v169 = bic_r(v145, v103);
												v170 = any(&v169);
												if v170 {
													v173 = bsl_r(v169, add_r(v130, splat(1u32 as u32)), v130);
													(v129, v130, v131) = (v169, v173, v168);
													continue 'l27;
												} else {
													v134 = v168;
													break 'b38;
												}
											} else {
												v134 = v131;
												break 'b38;
											}
										} else {
											v134 = v131;
											break 'b38;
										}
									}
									v135 = bic_r(v114, v103);
									v136 = v134;
									v137 = and_r(v135, v136);
									v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v104);
									v139 = orr_r(v103, v137);
									v140 = bic_r(v114, v139);
									v141 = any(&v140);
									if v141 {
										v177 = bsl_r(v140, add_r(v102, splat(1u32 as u32)), v102);
										(v101, v102, v103, v104) = (v140, v177, v139, v138);
										continue 'l12;
									} else {
										(v107, v108) = (v139, v138);
										break 'b25;
									}
								}
							} else {
								(v107, v108) = (v103, v104);
								break 'b25;
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b25;
						}
					}
					v109 = bic_r(v29, v107);
					v110 = any(&v109);
					if v110 {
						if ((a4 == 4294967295u32)) {
							v183 = bsl_r(v109, splat(if true { u32::MAX } else { 0 }), v108);
							v99 = v183;
							break 'b13;
						} else {
							if v110 {
								v186 = fla(cx.fp as u64 + 6912, 368);
								v188 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v189 = add_r(v188, splat(0u32 as u32));
								v192 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v109, v189), 1);
								v193 = v192;
								v194 = fla(cx.fp as u64 + 18688, 368);
								i3e0ceecc0f4efe67(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, a0, a4, 0u32, v193);
								v196 = fla(cx.fp as u64 + 61952, 368);
								cpy(at((cx.fp as u64 + 18688), iota(0), 368), at((cx.fp as u64 + 61952), iota(0), 368), &v109, 368);
								cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 18688), iota(0), 368), &v109, 368);
								v199 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v109, v186);
								(v202, v203, v204, v205) = (v109, v199, v107, v108);
								'l45: loop {
									'b53: {
										v206 = any(&v202);
										if v206 {
											v214 = cne_r(v203, splat(4294967295u32 as u32));
											v215 = and_r(v202, v214);
											v216 = any(&v215);
											if v216 {
												(v221, v222, v223) = (v215, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l54: loop {
													'b59: {
														v224 = any(&v221);
														if v224 {
															v236 = clt_r(v222, splat(4u32 as u32));
															v237 = and_r(v221, v236);
															v238 = any(&v237);
															if v238 {
																'b64: {
																	v241 = v223;
																	v242 = and_r(v237, v241);
																	v243 = any(&v242);
																	if v243 {
																		v246 = i6efd3798e0ebc9ea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a0, a4, v203, v222);
																		v248 = add_r(v188, mul_r(splat(8u32 as u32), v222));
																		v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v242, v248), 1);
																		v254 = bsl_r(v242, eq64(v246, v251), v223);
																		v257 = v254;
																		break 'b64;
																	} else {
																		v257 = v223;
																		break 'b64;
																	}
																}
																v258 = bsl_r(v237, v257, v223);
																v259 = bic_r(v237, v204);
																v260 = any(&v259);
																if v260 {
																	v263 = bsl_r(v259, add_r(v222, splat(1u32 as u32)), v222);
																	(v221, v222, v223) = (v259, v263, v258);
																	continue 'l54;
																} else {
																	v226 = v258;
																	break 'b59;
																}
															} else {
																v226 = v223;
																break 'b59;
															}
														} else {
															v226 = v223;
															break 'b59;
														}
													}
													v227 = bic_r(v215, v204);
													v228 = v226;
													v229 = and_r(v227, v228);
													v230 = bsl_r(v229, splat(if false { u32::MAX } else { 0 }), v205);
													v231 = orr_r(v204, v229);
													v232 = bic_r(v215, v231);
													v233 = any(&v232);
													if v233 {
														v266 = i6f4c20fe2b76527c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v232, v186);
														v267 = bsl_r(v232, v266, v203);
														(v202, v203, v204, v205) = (v232, v267, v231, v230);
														continue 'l45;
													} else {
														(v208, v209) = (v231, v230);
														break 'b53;
													}
												}
											} else {
												(v208, v209) = (v204, v205);
												break 'b53;
											}
										} else {
											(v208, v209) = (v204, v205);
											break 'b53;
										}
									}
									v210 = bic_r(v109, v208);
									v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v209);
									v99 = v211;
									break 'b13;
								}
							} else {
								v99 = v108;
								break 'b13;
							}
						}
					} else {
						v99 = v108;
						break 'b13;
					}
				}
			} else {
				v99 = v28;
				break 'b13;
			}
		}
		return v99;
	}
}

/// `drop_parts_header_items_inner`, called.
pub(super) unsafe fn i75648a7f295dec55(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_term`, called.
pub(super) unsafe fn i759c09cd1b7d0d91(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v19 = (l64(a0)[first(&v1)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a3)[first(&v1)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				sta_u64(a3, v1, splat64((0i64 as i64) as u64));
				v31 = add64(a0, splat64(188u64 as u64));
				v32 = lda_u32(v31, v1);
				v33 = (words2(v32)[first(&v1)] as u32);
				v34 = i636833df86cb0edd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v1, a0, v33, a1, a2);
				v36 = cne_r(v34, splat(4294967295u32 as u32));
				v37 = and_r(v1, v36);
				v38 = any(&v37);
				if v38 {
					v44 = lda_u32(v31, v37);
					v45 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v37, a0, v44, v34, splat(2u32 as u32));
					sta_u64(a3, v37, v45);
					(v49, v50) = (v37, 1u32);
					break 'b6;
				} else {
					(v49, v50) = (v6, v11);
					break 'b6;
				}
			}
			v51 = bic_r(v1, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(192u64 as u64));
					v55 = lda_u32(v54, v51);
					v56 = (words2(v55)[first(&v51)] as u32);
					v57 = i636833df86cb0edd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v51, a0, v56, a1, a2);
					v58 = bsl_r(v51, v57, v34);
					v60 = cne_r(v58, splat(4294967295u32 as u32));
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = lda_u32(v54, v61);
						v66 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v61, a0, v65, v58, splat(2u32 as u32));
						sta_u64(a3, v61, v66);
						v68 = bsl_r(v61, splat(4u32 as u32), splat(v50 as u32));
						v69 = orr_r(v49, v61);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v49, splat(v50 as u32));
						break 'b11;
					}
				}
				v74 = bic_r(v51, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = add64(a0, splat64(196u64 as u64));
						v78 = lda_u32(v77, v74);
						v79 = (words2(v78)[first(&v74)] as u32);
						v80 = i636833df86cb0edd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v74, a0, v79, a1, a2);
						v81 = bsl_r(v74, v80, v58);
						v83 = cne_r(v81, splat(4294967295u32 as u32));
						v84 = and_r(v74, v83);
						v85 = any(&v84);
						if v85 {
							v88 = lda_u32(v77, v84);
							v89 = ieac200485bc359ba(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v84, a0, v88, v81, splat(2u32 as u32));
							sta_u64(a3, v84, v89);
							v91 = bsl_r(v84, splat(5u32 as u32), v73);
							v92 = orr_r(v72, v84);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						v101 = lda_u32(add64(a0, splat64(200u64 as u64)), v97);
						v102 = (words2(v101)[first(&v97)] as u32);
						v103 = i636833df86cb0edd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, v102, a1, a2);
						v105 = cne_r(v103, splat(4294967295u32 as u32));
						v106 = and_r(v97, v105);
						v107 = bsl_r(v106, splat(6u32 as u32), v96);
						v108 = orr_r(v95, v106);
						v109 = bic_r(v97, v108);
						v110 = bsl_r(v109, splat(0u32 as u32), v107);
						v42 = v110;
						break 'b5;
					} else {
						v42 = v96;
						break 'b5;
					}
				} else {
					v42 = v73;
					break 'b5;
				}
			} else {
				v42 = splat(v50 as u32);
				break 'b5;
			}
		} else {
			v40 = i09d2ada9629bb755(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v19, a1, a2, v23);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}

/// `clif_rows_width`, called.
pub(super) unsafe fn i75a3edfa48821c2b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = add_r(a1, splat(24u32 as u32));
			v17 = lda_u32(add64(a0, cat_w(v14, R([vdupq_n_u32(0); 2]))), v2);
			v19 = v17;
			v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
			v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
			v28 = lda_u32(add64(a0, cat_w(add_r(v23, splat(a2.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v32 = v28;
			break 'b3;
		} else {
			v30 = id3e485e8e09edaad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v8, a1, a2);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe fn i75c777efa782e091(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `consolidate_stats_items_inner`, called.
pub(super) unsafe fn i75dca84237169226(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i15cf878c40c1fb27(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ow_same`, called.
pub(super) unsafe fn i7610f2bad6448f15(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v63: R<2>;
	'b4: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, a4);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v48 = add64(a3, mul64(cat_w(v30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v49 = lda_u32(v48, v42);
							v50 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a1, v49);
							v51 = lda_u32(v48, v42);
							v52 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v42, a0, a2, v51);
							v54 = ne64(v50, v52);
							v55 = and_r(v42, v54);
							v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v31);
							v57 = orr_r(v32, v55);
							v58 = bic_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v58, v63, v56, v57);
								continue 'l3;
							} else {
								(v35, v36) = (v57, v56);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = i7d40110e7135e865(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `keys_of`, called.
pub(super) unsafe fn i7620dd76b51c5a36(cx: Cx, k: R<2>, a0: u64) {
	let mut v4: R<2>;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v38: R<2>;
	let mut v35: u32;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v47: bool;
	let mut v111: bool;
	let mut v44: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v103: u32;
	let mut v61: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v63: R<2>;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v100: R<2>;
	let mut v128: u32;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v167: u32;
	let mut v159: u32;
	let mut v172: u32;
	let mut v215: R<4>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v219: u32;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v227: u32;
	let mut v207: u32;
	let mut v221: u32;
	let mut v222: bool;
	let mut v261: u32;
	let mut v238: u32;
	let mut v239: bool;
	let mut v242: bool;
	let mut v264: R<4>;
	let mut v246: u32;
	let mut v247: R<2>;
	let mut v251: u32;
	'b4: {
		v4 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v21 = fla(cx.fp as u64 + 6912, 216);
		{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		v24 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v26 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (0u32 < v26);
		if v27 {
			(v29, v30) = (0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v35 = (((v20.wrapping_add(((64u32.wrapping_add(v29.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v35 != 8u32)) {
						v43 = v30;
						break 'b9;
					} else {
						v47 = any(&v4);
						if v47 {
							v49 = add64(v21, splat64(56u64 as u64));
							v50 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
							v54 = i8d13937e45f0f3db(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v20 as u64), v29, add64(v49, mul64(cat_w(v50, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
							v55 = ceq_r(v54, splat(v24 as u32));
							(v58, v59, v60) = (v4, splat(0u32 as u32), v55);
							'l16: loop {
								'b28: {
									v61 = any(&v58);
									if v61 {
										v82 = and_r(clt_r(v59, v54), v60);
										v83 = and_r(v58, v82);
										v84 = any(&v83);
										if v84 {
											v87 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
											v90 = add64(v49, mul64(cat_w(v87, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
											v94 = lda_u32(add64(v90, mul64(cat_w(v59, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v83);
											v96 = bsl_r(v83, ceq_r(v94, v59), v60);
											if v84 {
												v100 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
												(v58, v59, v60) = (v83, v100, v96);
												continue 'l16;
											} else {
												v63 = v96;
												break 'b28;
											}
										} else {
											v63 = v60;
											break 'b28;
										}
									} else {
										v63 = v60;
										break 'b28;
									}
								}
								v64 = orr_r(v30, v63);
								v65 = add64(v21, splat64(36u64 as u64));
								v66 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, splat(8u32 as u32));
								v71 = add64(v21, splat64(16u64 as u64));
								v72 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								{ let i = words2(iota(0)); stj_u32(v4, add_r(v72, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v71, mul64(cat_w(v72, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, v54);
								v43 = v64;
								break 'b9;
							}
						} else {
							v43 = v30;
							break 'b9;
						}
					}
				}
				v44 = any(&v4);
				if v44 {
					v103 = v29.wrapping_add(1u32);
					if v44 {
						if ((v103 < v26)) {
							(v29, v30) = (v103, v43);
							continue 'l3;
						} else {
							v38 = v43;
							break 'b4;
						}
					} else {
						v38 = v43;
						break 'b4;
					}
				} else {
					v38 = v43;
					break 'b4;
				}
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	v39 = any(&v4);
	if v39 {
		'b17: {
			v111 = (v24 <= 8u32);
			if v111 {
				v114 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
				v117 = v114;
				break 'b17;
			} else {
				v117 = splat(if v111 { u32::MAX } else { 0 });
				break 'b17;
			}
		}
		'b31: {
			v118 = v117;
			v119 = and_r(v4, v118);
			v120 = any(&v119);
			if v120 {
				'b36: {
					if v120 {
						if ((0u32 < v24)) {
							v128 = 0u32;
							'l39: loop {
								v129 = add64(v21, splat64(56u64 as u64));
								v130 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
								v133 = add64(v129, mul64(cat_w(v130, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
								sta_u32(add64(v133, splat64((((v128 as u64)).wrapping_mul(4u64)) as u64)), v119, splat(v128 as u32));
								if v120 {
									v159 = v128.wrapping_add(1u32);
									if v120 {
										if ((v159 < v24)) {
											v128 = v159;
											continue 'l39;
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
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				}
				v139 = add64(v21, splat64(36u64 as u64));
				v140 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
				sta_u32(add64(v139, mul64(cat_w(v140, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v119, splat(8u32 as u32));
				v145 = add64(v21, splat64(16u64 as u64));
				v146 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
				{ let i = words2(iota(0)); stj_u32(v119, add_r(v146, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				sta_u32(add64(v145, mul64(cat_w(v146, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v119, splat(v24 as u32));
				break 'b31;
			} else {
				break 'b31;
			}
		}
		'b42: {
			v124 = fla(cx.fp as u64 + 6916, 216);
			v125 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
			{ let i = words2(iota(0)); stj_u32(v4, v125, |j| (((cx.fp as u64 + 6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			if v39 {
				if v27 {
					v167 = 0u32;
					'l45: loop {
						'b56: {
							v172 = (((v20.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v172 & 1u32)) == 0u32)) {
								break 'b56;
							} else {
								if v39 {
									v184 = add64(v21, splat64(36u64 as u64));
									v185 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									sta_u32(add64(v184, mul64(cat_w(v185, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4, splat(v172 as u32));
									v190 = add64(v21, splat64(16u64 as u64));
									v191 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									v194 = add64(v190, mul64(cat_w(v191, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v195 = add64(v21, splat64(56u64 as u64));
									v196 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									v200 = i8d13937e45f0f3db(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v4, splat64(v20 as u64), v167, add64(v195, mul64(cat_w(v196, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))));
									sta_u32(v194, v4, v200);
									v202 = ld_u32(((cx.fp as u64 + 6912)) as *const u8, iota(0), 216);
									{ let i = words2(iota(0)); stj_u32(v4, add_r(v202, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
									break 'b56;
								} else {
									break 'b56;
								}
							}
						}
						if v39 {
							v207 = v167.wrapping_add(1u32);
							if v39 {
								if ((v207 < v26)) {
									v167 = v207;
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v39 {
			'b61: {
				v215 = fla(cx.fp as u64 + 6924, 216);
				{ let i = words2(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				if v39 {
					if v27 {
						v219 = 0u32;
						'l64: loop {
							'b74: {
								v221 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v222 = (v221 != 0u32);
								if v222 {
									v238 = (((v20.wrapping_add(((64u32.wrapping_add(v219.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v239 = (v238 == 32u32);
									v242 = v239;
									break 'b74;
								} else {
									v242 = v222;
									break 'b74;
								}
							}
							'b77: {
								if v242 {
									v246 = 1u32;
									break 'b77;
								} else {
									v246 = 0u32;
									break 'b77;
								}
							}
							v247 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
							{ let i = words2(iota(0)); stj_u32(v4, add_r(v247, splat(v246 as u32)), |j| (((cx.fp as u64 + 6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v39 {
								v251 = v219.wrapping_add(1u32);
								if v39 {
									if ((v251 < v26)) {
										v219 = v251;
										continue 'l64;
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							} else {
								break 'b61;
							}
						}
					} else {
						break 'b61;
					}
				} else {
					break 'b61;
				}
			}
			'b71: {
				v224 = fla(cx.fp as u64 + 6920, 216);
				v225 = ld_u32(((cx.fp as u64 + 6924)) as *const u8, iota(0), 216);
				v227 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v227 == 3u32)) {
					v261 = v24;
					break 'b71;
				} else {
					v261 = 0u32;
					break 'b71;
				}
			}
			{ let i = words2(iota(0)); stj_u32(v4, add_r(v225, splat(v261 as u32)), |j| (((cx.fp as u64 + 6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			v264 = fla(cx.fp as u64 + 15872, 216);
			cpy(at((cx.fp as u64 + 15872), iota(0), 216), at((cx.fp as u64 + 6912), iota(0), 216), &v4, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_head_write_items`'s chunk of every lane.
pub(super) unsafe fn i7622bedc84650c37(cx: Cx) {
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
	i4658973b16d5b224(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe fn i765d8a9b6fb64181(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = if370a47d911948c8(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = ibcd1676ad239f1fd(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i9dd35b93cd6f0903(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `clif_bloom_mask`, called.
pub(super) unsafe fn i765e7fb11197545e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v23: R<4>;
	let mut v30: R<4>;
	let mut v37: R<4>;
	let mut v44: R<4>;
	let mut v51: R<4>;
	let mut v55: R<4>;
	let mut v53: R<4>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `enc_open`, called.
pub(super) unsafe fn i769f3accf630580c(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v67: u32;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v83: bool;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v91: R<2>;
	let mut v103: bool;
	let mut v247: bool;
	let mut v98: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v120: R<2>;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v255: R<2>;
	let mut v267: bool;
	let mut v127: R<2>;
	let mut v134: bool;
	let mut v262: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v275: R<2>;
	let mut v287: bool;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v282: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v312: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v165: bool;
	let mut v319: R<2>;
	let mut v324: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v195: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v184: R<2>;
	let mut v167: R<2>;
	let mut v171: R<2>;
	let mut v334: R<4>;
	let mut v337: R<4>;
	let mut v338: R<4>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v355: bool;
	let mut v191: R<2>;
	let mut v350: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v375: R<2>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v357: R<2>;
	let mut v365: R<2>;
	let mut v386: R<2>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v3);
				v37 = lda_u32(add64(v35, splat64(0u64 as u64)), v3);
				v39 = cgt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v3, v39);
				v41 = bsl_r(v40, splat(1u32 as u32), v37);
				v42 = lda_u64(v34, v3);
				v44 = lda_u32(add64(v42, splat64(12u64 as u64)), v3);
				v46 = ceq_r(v44, splat(2u32 as u32));
				v47 = and_r(v3, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v56 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
						if ((v56 > 1u32)) {
							v67 = v56;
							break 'b9;
						} else {
							v67 = 1u32;
							break 'b9;
						}
					}
					v68 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 16u32, 4u32);
					v69 = mul_r(splat(24u32 as u32), v41);
					v70 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v69, 4u32);
					v71 = ceq_r(v68, splat(4294967295u32 as u32));
					v74 = orr_r(v71, ceq_r(v70, splat(4294967295u32 as u32)));
					v75 = and_r(v47, v74);
					v76 = bic_r(v47, v75);
					v77 = any(&v76);
					if v77 {
						(v81, v82) = (v76, splat(0u32 as u32));
						'l16: loop {
							'b24: {
								v83 = any(&v81);
								if v83 {
									v86 = clt_r(v82, splat(16u32 as u32));
									v87 = and_r(v81, v86);
									v88 = any(&v87);
									if v88 {
										v91 = add_r(v68, v82);
										{ let i = words2(v91); stj_u32(v87, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v88 {
											v98 = bsl_r(v87, add_r(v82, splat(4u32 as u32)), v82);
											(v81, v82) = (v87, v98);
											continue 'l16;
										} else {
											(v101, v102) = (v76, splat(0u32 as u32));
											break 'b24;
										}
									} else {
										(v101, v102) = (v76, splat(0u32 as u32));
										break 'b24;
									}
								} else {
									(v101, v102) = (v76, splat(0u32 as u32));
									break 'b24;
								}
							}
							'l24: loop {
								'b34: {
									v103 = any(&v101);
									if v103 {
										v115 = clt_r(v102, v69);
										v116 = and_r(v101, v115);
										v117 = any(&v116);
										if v117 {
											v120 = add_r(v70, v102);
											{ let i = words2(v120); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v117 {
												v127 = bsl_r(v116, add_r(v102, splat(4u32 as u32)), v102);
												(v101, v102) = (v116, v127);
												continue 'l24;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								v105 = add_r(v68, splat(0u32 as u32));
								{ let i = words2(v105); stj_u32(v76, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v109 = add_r(v68, splat(4u32 as u32));
								{ let i = words2(v109); stj_u32(v76, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v130, v131, v132, v133) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32), v75);
								'l40: loop {
									'b52: {
										v134 = any(&v130);
										if v134 {
											v142 = clt_r(v131, v37);
											v143 = and_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												'b65: {
													v148 = add_r(v70, mul_r(v131, splat(24u32 as u32)));
													v149 = 64u32.wrapping_mul(v67);
													v150 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a3, 1u32, v149, 8u32);
													v152 = ceq_r(v150, splat(4294967295u32 as u32));
													v153 = and_r(v143, v152);
													v154 = bsl_r(v153, splat(4294967295u32 as u32), v132);
													v155 = orr_r(v133, v153);
													v156 = bic_r(v143, v155);
													v157 = any(&v156);
													if v157 {
														(v163, v164) = (v156, splat(0u32 as u32));
														'l64: loop {
															'b77: {
																v165 = any(&v163);
																if v165 {
																	v179 = clt_r(v164, splat(v149 as u32));
																	v180 = and_r(v163, v179);
																	v181 = any(&v180);
																	if v181 {
																		v184 = add_r(v150, v164);
																		{ let i = words2(v184); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if v181 {
																			v191 = bsl_r(v180, add_r(v164, splat(4u32 as u32)), v164);
																			(v163, v164) = (v180, v191);
																			continue 'l64;
																		} else {
																			break 'b77;
																		}
																	} else {
																		break 'b77;
																	}
																} else {
																	break 'b77;
																}
															}
															v167 = add_r(v148, splat(0u32 as u32));
															{ let i = words2(v167); stj_u32(v156, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v171 = add_r(v148, splat(8u32 as u32));
															{ let i = words2(v171); stj_u32(v156, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v156, a1, add_r(v148, splat(16u32 as u32)), v150, v56, 8u32);
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												if v157 {
													v195 = bsl_r(v156, add_r(v131, splat(1u32 as u32)), v131);
													(v130, v131, v132, v133) = (v156, v195, v154, v155);
													continue 'l40;
												} else {
													(v136, v137) = (v155, v154);
													break 'b52;
												}
											} else {
												(v136, v137) = (v133, v132);
												break 'b52;
											}
										} else {
											(v136, v137) = (v133, v132);
											break 'b52;
										}
									}
									v138 = bic_r(v76, v136);
									v139 = any(&v138);
									if v139 {
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v138, a1, add_r(v68, splat(8u32 as u32)), v70, v37, 4u32);
										v200 = bsl_r(v138, v68, v137);
										v201 = orr_r(v136, v138);
										(v60, v61) = (v201, v200);
										break 'b8;
									} else {
										(v60, v61) = (v136, v137);
										break 'b8;
									}
								}
							}
						}
					} else {
						(v60, v61) = (v75, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v60, v61) = (v8, splat(v12 as u32));
					break 'b8;
				}
			}
			v62 = bic_r(v3, v60);
			v63 = any(&v62);
			if v63 {
				'b17: {
					v204 = fla(cx.fp as u64 + 8448, 216);
					v205 = (l64(a0)[first(&v62)] as u64);
					v207 = eq64(a0, splat64(v205 as u64));
					v208 = bic_r(v62, v207);
					v209 = any(&v208);
					if v209 {
						ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a0);
						v213 = fla(cx.fp as u64 + 33280, 216);
						cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v62, 216);
						break 'b17;
					} else {
						i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, v205);
						v217 = fla(cx.fp as u64 + 33280, 216);
						cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v62, 216);
						break 'b17;
					}
				}
				v221 = ld_u32(((cx.fp as u64 + 8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
				v223 = cgt_r(v221, splat(1u32 as u32));
				v224 = bic_r(v62, v223);
				v225 = bsl_r(v224, splat(1u32 as u32), v221);
				v226 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, 112u32, 8u32);
				v227 = mul_r(splat(136u32 as u32), v41);
				v228 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v227, 8u32);
				v229 = mul_r(splat(200u32 as u32), v225);
				v230 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v229, 8u32);
				v231 = ceq_r(v226, splat(4294967295u32 as u32));
				v233 = orr_r(v231, ceq_r(v228, splat(4294967295u32 as u32)));
				v236 = orr_r(v233, ceq_r(v230, splat(4294967295u32 as u32)));
				v237 = and_r(v62, v236);
				v238 = bsl_r(v237, splat(4294967295u32 as u32), v61);
				v239 = orr_r(v60, v237);
				v240 = bic_r(v62, v239);
				v241 = any(&v240);
				if v241 {
					(v245, v246) = (v240, splat(0u32 as u32));
					'l25: loop {
						'b37: {
							v247 = any(&v245);
							if v247 {
								v250 = clt_r(v246, splat(112u32 as u32));
								v251 = and_r(v245, v250);
								v252 = any(&v251);
								if v252 {
									v255 = add_r(v226, v246);
									{ let i = words2(v255); stj_u32(v251, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v252 {
										v262 = bsl_r(v251, add_r(v246, splat(4u32 as u32)), v246);
										(v245, v246) = (v251, v262);
										continue 'l25;
									} else {
										(v265, v266) = (v240, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v265, v266) = (v240, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v265, v266) = (v240, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b49: {
								v267 = any(&v265);
								if v267 {
									v270 = clt_r(v266, v227);
									v271 = and_r(v265, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v228, v266);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v266, splat(4u32 as u32)), v266);
											(v265, v266) = (v271, v282);
											continue 'l37;
										} else {
											(v285, v286) = (v240, splat(0u32 as u32));
											break 'b49;
										}
									} else {
										(v285, v286) = (v240, splat(0u32 as u32));
										break 'b49;
									}
								} else {
									(v285, v286) = (v240, splat(0u32 as u32));
									break 'b49;
								}
							}
							'l49: loop {
								'b63: {
									v287 = any(&v285);
									if v287 {
										v307 = clt_r(v286, v229);
										v308 = and_r(v285, v307);
										v309 = any(&v308);
										if v309 {
											v312 = add_r(v230, v286);
											{ let i = words2(v312); stj_u32(v308, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v309 {
												v319 = bsl_r(v308, add_r(v286, splat(4u32 as u32)), v286);
												(v285, v286) = (v308, v319);
												continue 'l49;
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									} else {
										break 'b63;
									}
								}
								v290 = clt_r(v37, splat(8u32 as u32));
								v291 = bic_r(v240, v290);
								v292 = bsl_r(v291, splat(8u32 as u32), v37);
								v293 = add_r(v226, splat(0u32 as u32));
								{ let i = words2(v293); stj_u32(v240, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v226, splat(4u32 as u32));
								{ let i = words2(v297); stj_u32(v240, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v301 = add_r(v226, splat(8u32 as u32));
								{ let i = words2(v301); stj_u32(v240, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v322, v323) = (v240, splat(0u32 as u32));
								'l68: loop {
									'b80: {
										v324 = any(&v322);
										if v324 {
											v327 = clt_r(v323, v292);
											v328 = and_r(v322, v327);
											v329 = any(&v328);
											if v329 {
												v334 = add64(add64(splat64(a1 as u64), cat_w(v226, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
												v337 = add64(v334, cat_w(mul_r(splat(2u32 as u32), v323), R([vdupq_n_u32(0); 2])));
												v338 = lda_u64(v34, v328);
												v342 = lda_u8(add64(v338, cat_w(add_r(splat(48u32 as u32), v323), R([vdupq_n_u32(0); 2]))), v328);
												sta_u16(v337, v328, v342);
												v345 = bic_r(v328, v239);
												v346 = any(&v345);
												if v346 {
													v350 = bsl_r(v345, add_r(v323, splat(1u32 as u32)), v323);
													(v322, v323) = (v345, v350);
													continue 'l68;
												} else {
													(v353, v354) = (v240, splat(0u32 as u32));
													break 'b80;
												}
											} else {
												(v353, v354) = (v240, splat(0u32 as u32));
												break 'b80;
											}
										} else {
											(v353, v354) = (v240, splat(0u32 as u32));
											break 'b80;
										}
									}
									'l80: loop {
										'b89: {
											v355 = any(&v353);
											if v355 {
												v368 = clt_r(v354, v221);
												v369 = and_r(v353, v368);
												v370 = any(&v369);
												if v370 {
													v375 = add_r(add_r(v230, mul_r(v354, splat(200u32 as u32))), splat(0u32 as u32));
													v377 = add64(splat64(a1 as u64), cat_w(v375, R([vdupq_n_u32(0); 2])));
													v378 = lda_u64(v34, v369);
													v379 = i8c3531c513c842ea(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v369, v378, v354);
													{ let i = words2(v375); stj_u32(v369, v379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = bic_r(v369, v239);
													v382 = any(&v381);
													if v382 {
														v386 = bsl_r(v381, add_r(v354, splat(1u32 as u32)), v354);
														(v353, v354) = (v381, v386);
														continue 'l80;
													} else {
														break 'b89;
													}
												} else {
													break 'b89;
												}
											} else {
												break 'b89;
											}
										}
										v357 = add_r(v226, splat(12u32 as u32));
										{ let i = words2(v357); stj_u32(v240, v221, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(32u32 as u32)), v228, v37, 8u32);
										i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(40u32 as u32)), v230, v221, 8u32);
										v365 = bsl_r(v240, v226, v238);
										v52 = v365;
										break 'b5;
									}
								}
							}
						}
					}
				} else {
					v52 = v238;
					break 'b5;
				}
			} else {
				v52 = v61;
				break 'b5;
			}
		} else {
			v50 = i89969e488c017ba3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, a1, a2, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn i76a5449e630face2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: i64;
	let mut v154: u32;
	let mut v155: R<4>;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: R<4>;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: R<2>;
	let mut v185: u32;
	v9 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64 + 7936);
	v58 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64 + 52224);
	{ let f = [(v60 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v58 as u64) as *mut u8, 176); }
	{ let f = [(v58 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v57 as u64) as *mut u8, 176); }
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v9, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v9, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v9, v102);
		v104 = bic_r(v9, v103);
		v105 = any(&v104);
		if v105 {
			'b14: {
				v116 = fla(cx.fp as u64 + 28160, 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla(cx.fp as u64 + 19968, 248);
				v119 = fla(cx.fp as u64 + 27904, 4);
				v120 = if5e5a831196c8cc5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v122);
				v124 = fla(cx.fp as u64 + 35328, 176);
				cpy(at((cx.fp as u64 + 35328), iota(0), 176), [(v57 as u64); 8], &v104, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v104, v124, splat(((v126 as u32)) as u32));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v130);
				v133 = lda_u64(add64(v128, splat64(328u64 as u64)), v104);
				v134 = lo::<2, 4>(v133);
				v135 = fla(cx.fp as u64 + 29696, 152);
				zro(at((cx.fp as u64 + 29696), iota(0), 152), &v104, 152);
				zro(at((cx.fp as u64 + 29696), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 29696)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 29732, 152);
				zro(at((cx.fp as u64 + 29732), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64 + 29732)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 29768, 152);
				zro(at((cx.fp as u64 + 29768), iota(0), 152), &v104, 72);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64 + 29768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla(cx.fp as u64 + 29840, 152);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 29840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla(cx.fp as u64 + 29844, 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64 + 29844)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v134, splat(1u32 as u32))));
						v165 = add_r(v161, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64 + 29696).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v57, v177);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64 + 29696).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						if v105 {
							v185 = v154.wrapping_add(1u32);
							if v105 {
								if ((v185 < 9u32)) {
									v154 = v185;
									continue 'l13;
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
			}
			v181 = i32d2dc8a55077c1c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_seal_items`'s chunk of every lane.
pub(super) unsafe fn i76a93d733ba27598(cx: Cx) {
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
	id7d2373565bd7ffe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_item`, called.
pub(super) unsafe fn i77213292917de653(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v28: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v82: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v114: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v13 = fla(cx.fp as u64 + 7680, 80);
		v15 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v16 = fla(cx.fp as u64 + 10240, 80);
		v17 = (l64(a0)[first(&v2)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v15);
			v24 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v17, v15);
			v28 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v2, 80);
	(v33, v34, v35, v36) = (v2, a1, splat(0u32 as u32), v8);
	'l4: loop {
		'b9: {
			v37 = fla(cx.fp as u64 + 7728, 80);
			v38 = ld_u32(((cx.fp as u64 + 7728)) as *const u8, iota(0), 80);
			v39 = fla(cx.fp as u64 + 7724, 80);
			v40 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
			v41 = sub_r(v38, v40);
			v42 = i664a999e4de13eee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v33, v13);
			v43 = add_r(v41, v42);
			v44 = clt_r(v34, v43);
			v45 = v44;
			v46 = bic_r(v33, v45);
			v47 = add_r(v35, splat(1u32 as u32));
			v49 = lda_u32(add64(a0, splat64(204u64 as u64)), v46);
			v52 = orr_r(v44, ceq_r(v47, v49));
			v53 = and_r(v33, v52);
			v54 = any(&v53);
			if v54 {
				'b10: {
					sta_u8(a3, v53, and_r(cge_r(v34, v41), splat(1)));
					v58 = cne_r(lda_u8(a3, v53), R([vdupq_n_u32(0); 2]));
					v59 = v58;
					v60 = and_r(v53, v59);
					v61 = bic_r(v53, v59);
					v62 = any(&v60);
					if v62 {
						v69 = fla(cx.fp as u64 + 7696, 80);
						v70 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v71 = ld_u64(((cx.fp as u64 + 7696)) as *const u8, iota(0), 80);
						v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v60);
						v76 = i92f389ffcc228634(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v70, 0u32, sub_r(add_r(v73, v34), v41), splat(1u32 as u32), 0u64);
						v78 = lo::<2, 4>(v76);
						v81 = v78;
						break 'b10;
					} else {
						v81 = splat(v12 as u32);
						break 'b10;
					}
				}
				v82 = ld_u32(((cx.fp as u64 + 7724)) as *const u8, iota(0), 80);
				sta_u32(a2, v53, bsl_r(v61, add_r(v82, v34), v81));
				v86 = fla(cx.fp as u64 + 16384, 80);
				cpy(at((cx.fp as u64 + 16384), iota(0), 80), at((cx.fp as u64 + 7680), iota(0), 80), &v53, 80);
				v88 = orr_r(v36, v53);
				v65 = v88;
				break 'b9;
			} else {
				v65 = v36;
				break 'b9;
			}
		}
		'b15: {
			v66 = bic_r(v33, v65);
			v67 = any(&v66);
			if v67 {
				'b16: {
					v91 = bsl_r(v66, sub_r(v34, v43), v34);
					v92 = fla(cx.fp as u64 + 7732, 80);
					v93 = ld_u32(((cx.fp as u64 + 7732)) as *const u8, iota(0), 80);
					v94 = fla(cx.fp as u64 + 13568, 80);
					v95 = (l64(a0)[first(&v66)] as u64);
					v97 = eq64(a0, splat64(v95 as u64));
					v98 = bic_r(v66, v97);
					v99 = any(&v98);
					if v99 {
						i109159ceb49c965c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, a0, v93);
						v105 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v66, 80);
						break 'b16;
					} else {
						i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v66, v95, v93);
						v109 = fla(cx.fp as u64 + 27648, 80);
						cpy(at((cx.fp as u64 + 13568), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v66, 80);
						break 'b16;
					}
				}
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 13568), iota(0), 80), &v66, 80);
				v102 = v91;
				break 'b15;
			} else {
				v102 = v34;
				break 'b15;
			}
		}
		if v67 {
			v114 = bsl_r(v66, v47, v35);
			if v67 {
				(v33, v34, v35, v36) = (v66, v102, v114, v65);
				continue 'l4;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

