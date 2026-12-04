//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `docs_of_docs_of`'s chunk of every lane.
pub(super) unsafe fn idb73424e30ab2cb4(cx: Cx) {
	let mut v15: R<2>;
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
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u64;
	let mut v59: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: u32;
	let mut v103: u64;
	let mut v104: u64;
	let mut v106: u64;
	let mut v109: u32;
	let mut v90: u32;
	let mut v95: u32;
	let mut v113: u32;
	let mut v117: u64;
	let mut v120: u64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v134: u64;
	let mut v139: u32;
	let mut v140: bool;
	let mut v154: R<2>;
	let mut v151: u32;
	let mut v152: bool;
	let mut v145: u32;
	let mut v146: bool;
	let mut v155: bool;
	let mut v163: R<2>;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v171: u32;
	let mut v165: i32;
	let mut v167: R<2>;
	let mut v193: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u32;
	let mut v207: u32;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v624: u64;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v628: u64;
	let mut v629: u32;
	let mut v630: i64;
	let mut v634: i64;
	let mut v632: i64;
	let mut v232: u64;
	let mut v233: u32;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: u64;
	let mut v238: u32;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: R<4>;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v636: u64;
	let mut v638: u32;
	let mut v641: u64;
	let mut v644: u64;
	let mut v252: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v259: bool;
	let mut v261: R<4>;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v264: R<4>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: u32;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: u32;
	let mut v291: R<4>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v327: R<4>;
	let mut v328: R<2>;
	let mut v424: u32;
	let mut v431: u32;
	let mut v426: u32;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v350: R<2>;
	let mut v351: u32;
	let mut v479: u32;
	let mut v441: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v361: u32;
	let mut v480: bool;
	let mut v446: bool;
	let mut v365: R<4>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v373: R<4>;
	let mut v374: R<2>;
	let mut v405: u32;
	let mut v380: R<4>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v389: R<4>;
	let mut v393: u32;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v346: R<4>;
	let mut v347: R<4>;
	let mut v396: u32;
	let mut v397: u32;
	let mut v488: R<2>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v448: R<2>;
	let mut v449: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v403: u32;
	let mut v490: u32;
	let mut v497: u32;
	let mut v492: u32;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v474: R<2>;
	let mut v416: u32;
	let mut v498: u32;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v544: R<4>;
	let mut v545: u64;
	let mut v546: u32;
	let mut v547: R<4>;
	let mut v552: R<2>;
	let mut v554: R<4>;
	let mut v555: R<4>;
	let mut v556: R<2>;
	let mut v561: R<2>;
	let mut v563: R<4>;
	let mut v564: R<4>;
	let mut v565: R<2>;
	let mut v570: R<2>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v579: R<2>;
	let mut v581: R<4>;
	let mut v582: R<4>;
	let mut v583: R<2>;
	let mut v588: R<2>;
	let mut v590: R<4>;
	let mut v591: R<4>;
	let mut v592: R<2>;
	let mut v597: R<2>;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v606: R<2>;
	let mut v608: R<4>;
	let mut v609: R<4>;
	let mut v610: R<2>;
	let mut v507: R<4>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v615: R<4>;
	let mut v616: R<2>;
	let mut v617: u32;
	let mut v618: u32;
	let mut v619: u32;
	let mut v512: bool;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: bool;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v514: R<2>;
	let mut v515: u32;
	let mut v534: R<2>;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 2]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = (cx.tg as u64 + 0);
		v59 = 0u32;
		v66 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v68 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v69 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v72 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v76 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v72 >= v76)) {
				return;
			} else {
				v81 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v86 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v81 >= v86)) {
					return;
				} else {
					v90 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v95 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v90 >= v95)) {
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
	v100 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v101 = iota(cx.lid0);
	v102 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v103 = (cx.fp as u64 + 16896);
	v104 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v106 = (cx.fp as u64 + 52736);
	{ let f = [(v106 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v104 as u64) as *mut u8, 176); }
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v103 as u64) as *mut u8, 176); }
	v109 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v100);
	if ((v109 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v113 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v21, v19, v109);
			v117 = v17.wrapping_add((((v109.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v120 = v18.wrapping_add(((v109.wrapping_mul(v68) as u64)));
			v126 = ((v109.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v127 = v20.wrapping_add(v126);
			v128 = v21.wrapping_add(v126);
			v129 = v100.wrapping_sub(v113);
			v131 = ceq_r(v101, splat(0u32 as u32));
			v132 = any(&v131);
			if v132 {
				'b17: {
					v134 = v49.wrapping_add(0u64);
					v139 = (((v127.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v140 = (v129 >= v139);
					if v140 {
						v154 = splat(if v140 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v151 = (((v128.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v152 = (v151 != 0u32);
							if v152 {
								v163 = splat(if v152 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v159 = (((v128.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v161 = bsl_r(v131, splat(if ((v159 != 0u32)) { u32::MAX } else { 0 }), splat(if v152 { u32::MAX } else { 0 }));
								v163 = v161;
								break 'b24;
							}
						}
						v165 = (words2(and_r(v163, splat(1)))[first(&v131)] as i32);
						v167 = bsl_r(v131, splat(if ((v165 != 0)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
						v154 = v167;
						break 'b17;
					}
				}
				'b27: {
					v155 = (words2(v154)[first(&v131)] != 0);
					if v155 {
						v171 = 1u32;
						break 'b27;
					} else {
						v171 = 0u32;
						break 'b27;
					}
				}
				(((v134 as u64)) as *mut u32).write_unaligned(v171);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v145 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v146 = (v145 != 0u32);
		if v146 {
			return;
		} else {
			'b28: {
				v175 = (cx.fp as u64 + 29184);
				{ let f = [(v120 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v175 as u64) as *mut u8, 24); }
				v178 = (((v117.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v103, v178);
				v181 = (((v117.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v182 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v15, v103, v181);
				v183 = (((v175 as u64)) as *const u64).read_unaligned();
				v184 = (v183 as u32);
				v186 = (((v179.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v188 = (((v179.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v186 < v188)) {
					v193 = v186;
					break 'b28;
				} else {
					v193 = v188;
					break 'b28;
				}
			}
			'b32: {
				if ((0u32 < v193)) {
					(v196, v197, v198, v199) = (0u32, 4294967295u32, 0u32, 0u32);
					'l31: loop {
						'b37: {
							v200 = add_r(splat(v196 as u32), v101);
							v201 = clt_r(v200, splat(v193 as u32));
							v202 = v201;
							v203 = any(&v202);
							if v203 {
								v217 = (((v179.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v218 = mul_r(splat(4u32 as u32), v200);
								v223 = ld_u32((0u64.wrapping_add((v217 as u64)).wrapping_add((v179 as u64))) as *const u8, ix_on(v202, v218), 1);
								v225 = bsl_r(v202, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v223.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v201);
								v228 = v225;
								break 'b37;
							} else {
								v228 = v201;
								break 'b37;
							}
						}
						'b43: {
							v229 = v228;
							v230 = any(&v229);
							if v230 {
								v232 = (cx.fp as u64 + 29196);
								v233 = (((v232 as u64)) as *const u32).read_unaligned();
								v234 = fla(cx.fp as u64 + 32256, 12);
								v235 = i6f300357e994e7cb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v233, v234);
								v236 = bsl_r(v229, v235, splat(if false { u32::MAX } else { 0 }));
								v237 = (cx.fp as u64 + 29200);
								v238 = (((v237 as u64)) as *const u32).read_unaligned();
								v239 = fla(cx.fp as u64 + 32768, 12);
								v240 = i6f300357e994e7cb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v238, v239);
								v242 = bsl_r(v229, and_r(v240, v236), splat(if false { u32::MAX } else { 0 }));
								v243 = (cx.fp as u64 + 29204);
								v244 = (((v243 as u64)) as *const u32).read_unaligned();
								v245 = fla(cx.fp as u64 + 33280, 12);
								v246 = i6f300357e994e7cb(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v229, splat64(v103 as u64), v184, v179, v200, v244, v245);
								v248 = bsl_r(v229, and_r(v246, v242), splat(if false { u32::MAX } else { 0 }));
								v251 = v248;
								break 'b43;
							} else {
								v251 = splat(if false { u32::MAX } else { 0 });
								break 'b43;
							}
						}
						'b52: {
							v252 = fla(cx.fp as u64 + 34304, 8);
							v253 = v251;
							v254 = bic_r(v15, v253);
							v255 = bsl_r(v254, splat(0u32 as u32), splat(1u32 as u32));
							v256 = and_r(v101, splat(7));
							v257 = R(core::array::from_fn(|r| vshlq_u32(v101.0[r], vdupq_n_s32(-3))));
							v258 = v102.checked_div(8u32).unwrap_or(0);
							v259 = (v258 <= 1u32);
							if v259 {
								v261 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v266, v267) = (v255, 1u32);
								'l46: loop {
									v268 = { let v = words2(v266); let l = words2(splat(v267 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v269 = iota(cx.lid0 % 32);
									v271 = cge_r(v269, splat(v267 as u32));
									v272 = bic_r(v15, v271);
									v273 = bsl_r(v272, v266, v268);
									v275 = cge_r(v256, splat(v267 as u32));
									v277 = bsl_r(v275, add_r(v266, v273), v266);
									v278 = v267.wrapping_shl(1u32 as u32);
									if ((v278 < 8u32)) {
										(v266, v267) = (v277, v278);
										continue 'l46;
									} else {
										v282 = { let v = words2(v277); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v282; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
										v284 = fla(cx.fp as u64 + 37632, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v277, v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v287 = fla(cx.fp as u64 + 37636, 8);
										v288 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
										v289 = (((cx.fp as u64 + 37888).wrapping_add(first(&v15) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v289 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v291 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							} else {
								v264 = fla(cx.fp as u64 + 37888, 4);
								(v304, v305) = (v255, 1u32);
								'l47: loop {
									v306 = { let v = words2(v304); let l = words2(splat(v305 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v307 = iota(cx.lid0 % 32);
									v309 = cge_r(v307, splat(v305 as u32));
									v310 = bic_r(v15, v309);
									v311 = bsl_r(v310, v304, v306);
									v313 = cge_r(v256, splat(v305 as u32));
									v315 = bsl_r(v313, add_r(v304, v311), v304);
									v316 = v305.wrapping_shl(1u32 as u32);
									if ((v316 < 8u32)) {
										(v304, v305) = (v315, v316);
										continue 'l47;
									} else {
										'b57: {
											{ let v: R<2> = v315; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
											v322 = ceq_r(v256, splat(7u32 as u32));
											v323 = any(&v322);
											if v323 {
												v327 = add64(splat64(v49 as u64), mul64(cat_w(v257, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v328 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(v257); stj_u32(v322, v328, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b80: {
											if ((v258 <= 8u32)) {
												v336 = clt_r(v256, splat(v258 as u32));
												v337 = bic_r(v15, v336);
												v341 = ld_u32(base_on(&v336, 0u64.wrapping_add((v49 as u64))), ix_on(v336, v256), 4);
												v342 = bsl_r(v337, splat(0u32 as u32), v341);
												(v350, v351) = (v342, 1u32);
												'l66: loop {
													v352 = { let v = words2(v350); let l = words2(splat(v351 as u32)); let b = bits(&v15); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v354 = cge_r(v307, splat(v351 as u32));
													v355 = bic_r(v15, v354);
													v356 = bsl_r(v355, v350, v352);
													v358 = cge_r(v256, splat(v351 as u32));
													v360 = bsl_r(v358, add_r(v350, v356), v350);
													v361 = v351.wrapping_shl(1u32 as u32);
													if ((v361 < 8u32)) {
														(v350, v351) = (v360, v361);
														continue 'l66;
													} else {
														v365 = fla(cx.fp as u64 + 37632, 8);
														v366 = sub_r(v360, v342);
														v368 = { let v = words2(v366); let l = words2(and_r(v257, splat(7u32 as u32))); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v369 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v368, v369), v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v373 = fla(cx.fp as u64 + 37636, 8);
														v374 = { let v = words2(v360); let l = words2(splat(7u32 as u32)); let b = bits(&v15); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v374, |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b80;
													}
												}
											} else {
												'b75: {
													if v132 {
														'b83: {
															if v132 {
																if ((0u32 < v258)) {
																	(v396, v397) = (0u32, 0u32);
																	'l88: loop {
																		v400 = v49.wrapping_add((((v396 as u64)).wrapping_mul(4u64)));
																		v401 = (((v400 as u64)) as *const u32).read_unaligned();
																		(((v400 as u64)) as *mut u32).write_unaligned(v397);
																		v403 = v397.wrapping_add(v401);
																		if v132 {
																			v416 = v396.wrapping_add(1u32);
																			if v132 {
																				if ((v416 < v258)) {
																					(v396, v397) = (v416, v403);
																					continue 'l88;
																				} else {
																					v405 = v403;
																					break 'b83;
																				}
																			} else {
																				v405 = v403;
																				break 'b83;
																			}
																		} else {
																			v405 = v403;
																			break 'b83;
																		}
																	}
																} else {
																	v405 = 0u32;
																	break 'b83;
																}
															} else {
																v405 = 0u32;
																break 'b83;
															}
														}
														(((v49.wrapping_add((((v258 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v405);
														break 'b75;
													} else {
														break 'b75;
													}
												}
												v380 = fla(cx.fp as u64 + 37632, 8);
												v384 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, v257, 4);
												v385 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v384, v385), v255), |j| (((cx.fp as u64 + 37632)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v389 = fla(cx.fp as u64 + 37636, 8);
												v393 = (((v49.wrapping_add((((v258 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v393 as u32), |j| (((cx.fp as u64 + 37636)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b80;
											}
										}
										v346 = fla(cx.fp as u64 + 37632, 8);
										v347 = fla(cx.fp as u64 + 38912, 8);
										cpy(at((cx.fp as u64 + 38912), iota(0), 8), at((cx.fp as u64 + 37632), iota(0), 8), &v15, 8);
										break 'b52;
									}
								}
							}
						}
						'b58: {
							v294 = fla(cx.fp as u64 + 38912, 8);
							v295 = fla(cx.fp as u64 + 34560, 8);
							cpy(at((cx.fp as u64 + 34560), iota(0), 8), at((cx.fp as u64 + 38912), iota(0), 8), &v15, 8);
							cpy(at((cx.fp as u64 + 34304), iota(0), 8), at((cx.fp as u64 + 34560), iota(0), 8), &v15, 8);
							v300 = and_r(v228, ceq_r(v251, R([vdupq_n_u32(0); 2])));
							v301 = bic_r(v15, v300);
							v302 = bsl_r(v301, splat(4294967295u32 as u32), v200);
							if v259 {
								v424 = { let v = words2(v302); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v431 = v424;
								break 'b58;
							} else {
								'b65: {
									v426 = { let v = words2(v302); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v428 = ceq_r(v256, splat(0u32 as u32));
									v429 = any(&v428);
									if v429 {
										{ let i = words2(v257); stj_u32(v428, splat(v426 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b65;
									} else {
										break 'b65;
									}
								}
								v441 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v444, v445) = (v15, v256);
								'l70: loop {
									'b87: {
										v446 = any(&v444);
										if v446 {
											v453 = clt_r(v445, splat(v258 as u32));
											v454 = and_r(v444, v453);
											v455 = any(&v454);
											if v455 {
												v460 = add64(splat64(v49 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v461 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v454, v445), 4);
												v462 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												v464 = clt_r(v461, v462);
												v465 = and_r(v454, v464);
												v466 = bic_r(v454, v464);
												v467 = ld_u32(base_on(&v465, 0u64.wrapping_add((v49 as u64))), ix_on(v465, v445), 4);
												v468 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v454, bsl_r(v466, v468, v467), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v455 {
													v474 = bsl_r(v454, add_r(v445, splat(8u32 as u32)), v445);
													(v444, v445) = (v454, v474);
													continue 'l70;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v448 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v449 = { let v = words2(v448); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
									v431 = v449;
									break 'b58;
								}
							}
						}
						'b69: {
							if ((v431 < v197)) {
								v479 = v431;
								break 'b69;
							} else {
								v479 = v197;
								break 'b69;
							}
						}
						'b84: {
							v480 = any(&v253);
							if v480 {
								v482 = fla(cx.fp as u64 + 33288, 12);
								v483 = ld_u32(((cx.fp as u64 + 33288)) as *const u8, iota(0), 12);
								v484 = R(core::array::from_fn(|r| vshlq_u32(v483.0[r], vdupq_n_s32(-3))));
								v487 = v484;
								break 'b84;
							} else {
								v487 = splat(v59 as u32);
								break 'b84;
							}
						}
						'b95: {
							v488 = bsl_r(v254, splat(0u32 as u32), v487);
							if v259 {
								v490 = { let v = words2(v488); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v497 = v490;
								break 'b95;
							} else {
								'b102: {
									v492 = { let v = words2(v488); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v494 = ceq_r(v256, splat(0u32 as u32));
									v495 = any(&v494);
									if v495 {
										{ let i = words2(v257); stj_u32(v494, splat(v492 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b102;
									} else {
										break 'b102;
									}
								}
								v507 = fla(cx.fp as u64 + 37888, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 37888)) as *mut u32).add(4 * r), v.0[r]); } }
								(v510, v511) = (v15, v256);
								'l106: loop {
									'b113: {
										v512 = any(&v510);
										if v512 {
											v519 = clt_r(v511, splat(v258 as u32));
											v520 = and_r(v510, v519);
											v521 = any(&v520);
											if v521 {
												v527 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v520, v511), 4);
												v528 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stj_u32(v520, add_r(v528, v527), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												if v521 {
													v534 = bsl_r(v520, add_r(v511, splat(8u32 as u32)), v511);
													(v510, v511) = (v520, v534);
													continue 'l106;
												} else {
													break 'b113;
												}
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									}
									v514 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 37888)) as *const u32).add(4 * r))));
									v515 = { let v = words2(v514); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v497 = v515;
									break 'b95;
								}
							}
						}
						'b105: {
							v498 = v198.wrapping_add(v497);
							if v480 {
								v537 = ld_u32(((cx.fp as u64 + 34304)) as *const u8, iota(0), 8);
								v539 = mul_r(splat(8u32 as u32), add_r(splat(v199 as u32), v537));
								v542 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(0u32 as u32))));
								v544 = add64(splat64(v182 as u64), cat_w(v542, R([vdupq_n_u32(0); 2])));
								v545 = (cx.fp as u64 + 29192);
								v546 = (((v545 as u64)) as *const u32).read_unaligned();
								v547 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v253, v179, v200, v546);
								{ let i = words2(v542); stj_u64(v253, v547, |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v552 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(1u32 as u32))));
								v554 = add64(splat64(v182 as u64), cat_w(v552, R([vdupq_n_u32(0); 2])));
								v555 = fla(cx.fp as u64 + 32256, 12);
								v556 = ld_u32(((cx.fp as u64 + 32256)) as *const u8, iota(0), 12);
								{ let i = words2(v552); stj_u64(v253, cat_w(v556, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v561 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(2u32 as u32))));
								v563 = add64(splat64(v182 as u64), cat_w(v561, R([vdupq_n_u32(0); 2])));
								v564 = fla(cx.fp as u64 + 32768, 12);
								v565 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 12);
								{ let i = words2(v561); stj_u64(v253, cat_w(v565, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v570 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(3u32 as u32))));
								v572 = add64(splat64(v182 as u64), cat_w(v570, R([vdupq_n_u32(0); 2])));
								v573 = fla(cx.fp as u64 + 33280, 12);
								v574 = ld_u32(((cx.fp as u64 + 33280)) as *const u8, iota(0), 12);
								{ let i = words2(v570); stj_u64(v253, cat_w(v574, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v579 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(4u32 as u32))));
								v581 = add64(splat64(v182 as u64), cat_w(v579, R([vdupq_n_u32(0); 2])));
								v582 = fla(cx.fp as u64 + 32260, 12);
								v583 = ld_u32(((cx.fp as u64 + 32260)) as *const u8, iota(0), 12);
								{ let i = words2(v579); stj_u64(v253, cat_w(v583, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v588 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(5u32 as u32))));
								v590 = add64(splat64(v182 as u64), cat_w(v588, R([vdupq_n_u32(0); 2])));
								v591 = fla(cx.fp as u64 + 32264, 12);
								v592 = ld_u32(((cx.fp as u64 + 32264)) as *const u8, iota(0), 12);
								{ let i = words2(v588); stj_u64(v253, cat_w(v592, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v597 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(6u32 as u32))));
								v599 = add64(splat64(v182 as u64), cat_w(v597, R([vdupq_n_u32(0); 2])));
								v600 = fla(cx.fp as u64 + 32772, 12);
								v601 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 12);
								{ let i = words2(v597); stj_u64(v253, cat_w(v601, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v606 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v539, splat(7u32 as u32))));
								v608 = add64(splat64(v182 as u64), cat_w(v606, R([vdupq_n_u32(0); 2])));
								v609 = fla(cx.fp as u64 + 32776, 12);
								v610 = ld_u32(((cx.fp as u64 + 32776)) as *const u8, iota(0), 12);
								{ let i = words2(v606); stj_u64(v253, cat_w(v610, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v182 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b105;
							} else {
								break 'b105;
							}
						}
						v615 = fla(cx.fp as u64 + 34308, 8);
						v616 = ld_u32(((cx.fp as u64 + 34308)) as *const u8, iota(0), 8);
						v617 = (((cx.fp as u64 + 34308).wrapping_add(first(&v15) as u64 * 8)) as *const u32).read_unaligned();
						v618 = v199.wrapping_add(v617);
						v619 = v196.wrapping_add(v102);
						if ((v619 < v193)) {
							(v196, v197, v198, v199) = (v619, v479, v498, v618);
							continue 'l31;
						} else {
							(v205, v206, v207) = (v479, v618, v498);
							break 'b32;
						}
					}
				} else {
					(v205, v206, v207) = (4294967295u32, 0u32, 0u32);
					break 'b32;
				}
			}
			v210 = cne_r(v101, splat(0u32 as u32));
			v211 = bic_r(v15, v210);
			v212 = any(&v211);
			if v212 {
				'b42: {
					v624 = v182.wrapping_add(336u64);
					if ((v205 != 4294967295u32)) {
						v628 = (cx.fp as u64 + 29192);
						v629 = (((v628 as u64)) as *const u32).read_unaligned();
						v630 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v211, v179, v205, v629);
						v634 = v630;
						break 'b42;
					} else {
						v632 = (9223372036854775808u64 as i64);
						v634 = v632;
						break 'b42;
					}
				}
				(((v624 as u64)) as *mut i64).write_unaligned(v634);
				v636 = v182.wrapping_add(320u64);
				v638 = 32u32.wrapping_add(64u32.wrapping_mul(v206));
				(((v636 as u64)) as *mut u64).write_unaligned(((v638 as u64)));
				v641 = v182.wrapping_add(328u64);
				(((v641 as u64)) as *mut u64).write_unaligned(((v206 as u64)));
				v644 = v182.wrapping_add(344u64);
				(((v644 as u64)) as *mut u64).write_unaligned(((v207 as u64)));
				(((v128.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(v638);
				return;
			} else {
				return;
			}
		}
	}
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn idbb9521e405c6faa(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `k0_shape`, called.
pub(super) unsafe fn idbf5f7d9631244b6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v16: u32;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v62: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v64: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v151: R<2>;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v335: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v272: R<4>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v337: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v352: R<2>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: R<4>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v284: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v373: R<2>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v35 = (l64(a0)[first(&v3)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = (l64(a1)[first(&v3)] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v3, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a3)[first(&v3)] as u64);
		v46 = eq64(a3, splat64(v44 as u64));
		v47 = bic_r(v3, v46);
		v48 = orr_r(v43, v47);
		v49 = any(&v48);
		if v49 {
			v52 = lda_u32(add64(a0, splat64(236u64 as u64)), v3);
			(v58, v59, v60, v61) = (v3, v52, v8, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v62 = any(&v58);
					if v62 {
						v71 = cgt_r(v59, splat(0u32 as u32));
						v72 = and_r(v58, v71);
						v73 = any(&v72);
						if v73 {
							'b16: {
								v76 = add64(a0, splat64(224u64 as u64));
								v77 = lda_u64(v76, v72);
								v78 = add64(a0, splat64(232u64 as u64));
								v79 = lda_u32(v78, v72);
								v82 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v79, splat(1u32 as u32))));
								v83 = lda_u64(v76, v72);
								v84 = lda_u32(v78, v72);
								v89 = lda_u32(add64(v83, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v84)), R([vdupq_n_u32(0); 2]))), v72);
								v91 = add_r(v82, mul_r(splat(36u32 as u32), v89));
								v92 = sub_r(v59, splat(1u32 as u32));
								v93 = mul_r(splat(2u32 as u32), v92);
								v99 = lda_u32(add64(v77, cat_w(add_r(v91, mul_r(splat(4u32 as u32), add_r(v93, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v72);
								v101 = lda_u32(add64(a0, splat64(240u64 as u64)), v72);
								v103 = cne_r(v99, v101);
								v104 = and_r(v72, v103);
								v105 = orr_r(v60, v104);
								v106 = bic_r(v72, v105);
								v107 = any(&v106);
								if v107 {
									v110 = lda_u64(v76, v106);
									v111 = lda_u32(v78, v106);
									v114 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v111, splat(1u32 as u32))));
									v115 = lda_u64(v76, v106);
									v116 = lda_u32(v78, v106);
									v121 = lda_u32(add64(v115, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v116)), R([vdupq_n_u32(0); 2]))), v106);
									v123 = add_r(v114, mul_r(splat(36u32 as u32), v121));
									v129 = lda_u32(add64(v110, cat_w(add_r(v123, mul_r(splat(4u32 as u32), add_r(v93, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
									v130 = i5f3bf2994444df08(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v106, a0, v129);
									v131 = v130;
									v132 = and_r(v106, v131);
									v133 = bic_r(v106, v132);
									v134 = any(&v133);
									if v134 {
										v142 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v133, a0, v129);
										v145 = ceq_r(and_r(v142, splat(65535u32 as u32)), splat(21u32 as u32));
										v146 = and_r(v133, v145);
										v147 = bsl_r(v146, v129, v61);
										v148 = orr_r(v105, v133);
										(v137, v138) = (v148, v147);
										break 'b16;
									} else {
										(v137, v138) = (v105, v61);
										break 'b16;
									}
								} else {
									(v137, v138) = (v105, v61);
									break 'b16;
								}
							}
							v139 = bic_r(v72, v137);
							v140 = any(&v139);
							if v140 {
								v151 = bsl_r(v139, v92, v59);
								(v58, v59, v60, v61) = (v139, v151, v137, v138);
								continue 'l3;
							} else {
								v64 = v138;
								break 'b9;
							}
						} else {
							v64 = v61;
							break 'b9;
						}
					} else {
						v64 = v61;
						break 'b9;
					}
				}
				'b17: {
					v66 = ceq_r(v64, splat(4294967295u32 as u32));
					v67 = bic_r(v3, v66);
					v68 = any(&v67);
					if v68 {
						v154 = i5ebbc0328ebc01c0(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v67, a0, v64, 26u32);
						v155 = bsl_r(v67, v154, splat(4294967295u32 as u32));
						v158 = v155;
						break 'b17;
					} else {
						v158 = splat(4294967295u32 as u32);
						break 'b17;
					}
				}
				'b22: {
					v160 = ceq_r(v158, splat(4294967295u32 as u32));
					v161 = and_r(v3, v160);
					v162 = any(&v161);
					if v162 {
						sta_u32(a3, v161, a2);
						(v167, v168) = (v161, 14u32);
						break 'b22;
					} else {
						(v167, v168) = (v8, v16);
						break 'b22;
					}
				}
				v169 = bic_r(v3, v167);
				v170 = any(&v169);
				if v170 {
					v172 = fla(cx.fp as u64 + 1536, 8);
					v173 = i9da2a3fe2516af49(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v158, v172, a3);
					v175 = cne_r(v173, splat(4294967295u32 as u32));
					v176 = and_r(v169, v175);
					v177 = bsl_r(v176, v173, splat(v168 as u32));
					v178 = orr_r(v167, v176);
					v179 = bic_r(v169, v178);
					v180 = any(&v179);
					if v180 {
						v183 = add64(a0, splat64(8u64 as u64));
						v184 = lda_u64(v183, v179);
						v185 = add64(a0, splat64(32u64 as u64));
						v186 = lda_u64(v183, v179);
						v187 = i93ca359610bdce31(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v179, v184, v185, v186, a2);
						(v190, v191, v192, v193, v194, v195, v196) = (v179, v187, v178, v177, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						'l27: loop {
							'b32: {
								v197 = any(&v190);
								if v197 {
									v208 = cne_r(v191, splat(4294967295u32 as u32));
									v209 = and_r(v190, v208);
									v210 = any(&v209);
									if v210 {
										'b37: {
											v213 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v209, a0, v191);
											v214 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
											v215 = v214;
											v216 = bic_r(v209, v215);
											v217 = any(&v216);
											if v217 {
												v220 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v216, a0, v191);
												v225 = bsl_r(v216, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v220, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v214);
												v228 = v225;
												break 'b37;
											} else {
												v228 = v214;
												break 'b37;
											}
										}
										'b45: {
											v229 = v228;
											v230 = and_r(v209, v229);
											v231 = bic_r(v209, v230);
											v232 = bic_r(v231, v192);
											v233 = any(&v232);
											if v233 {
												'b48: {
													v235 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v232, a0, v191);
													v238 = cne_r(and_r(v235, splat(65535u32 as u32)), splat(41u32 as u32));
													v239 = and_r(v232, v238);
													v240 = any(&v239);
													if v240 {
														sta_u32(a3, v239, a2);
														v252 = bsl_r(v239, splat(15u32 as u32), v193);
														v253 = orr_r(v192, v239);
														(v256, v257) = (v253, v252);
														break 'b48;
													} else {
														(v256, v257) = (v192, v193);
														break 'b48;
													}
												}
												v258 = bic_r(v232, v230);
												v259 = bic_r(v258, v256);
												v260 = any(&v259);
												if v260 {
													'b61: {
														v263 = ceq_r(v194, splat(0u32 as u32));
														v264 = and_r(v259, v263);
														v265 = any(&v264);
														if v265 {
															v268 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v264, a0, v191);
															v269 = bsl_w(v264, v268, v195);
															v272 = v269;
															break 'b61;
														} else {
															v272 = v195;
															break 'b61;
														}
													}
													'b67: {
														v274 = ceq_r(v194, splat(1u32 as u32));
														v275 = and_r(v259, v274);
														v276 = any(&v275);
														if v276 {
															v278 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v275, a0, v191);
															v279 = bsl_w(v275, v278, v196);
															v282 = v279;
															break 'b67;
														} else {
															v282 = v196;
															break 'b67;
														}
													}
													v284 = bsl_r(v259, add_r(v194, splat(1u32 as u32)), v194);
													(v243, v244, v245, v246, v247) = (v256, v257, v284, v272, v282);
													break 'b45;
												} else {
													(v243, v244, v245, v246, v247) = (v256, v257, v194, v195, v196);
													break 'b45;
												}
											} else {
												(v243, v244, v245, v246, v247) = (v192, v193, v194, v195, v196);
												break 'b45;
											}
										}
										v248 = bic_r(v209, v243);
										v249 = any(&v248);
										if v249 {
											v286 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v248, a0, a2, v191);
											v287 = bsl_r(v248, v286, v191);
											(v190, v191, v192, v193, v194, v195, v196) = (v248, v287, v243, v244, v245, v246, v247);
											continue 'l27;
										} else {
											(v199, v200, v201, v202, v203) = (v243, v247, v245, v244, v246);
											break 'b32;
										}
									} else {
										(v199, v200, v201, v202, v203) = (v192, v196, v194, v193, v195);
										break 'b32;
									}
								} else {
									(v199, v200, v201, v202, v203) = (v192, v196, v194, v193, v195);
									break 'b32;
								}
							}
							v204 = bic_r(v179, v199);
							v205 = any(&v204);
							if v205 {
								'b42: {
									v290 = add64(a0, splat64(208u64 as u64));
									v291 = lda_u64(v290, v204);
									v292 = eq64(v200, v291);
									v293 = v292;
									v294 = and_r(v204, v293);
									v295 = lda_u64(v290, v294);
									v297 = and_r(v292, ne64(v295, splat64((0i64 as i64) as u64)));
									v299 = and_r(v297, ceq_r(v201, splat(3u32 as u32)));
									v300 = add64(a0, splat64(216u64 as u64));
									v301 = lda_u64(v300, v204);
									v302 = eq64(v200, v301);
									v303 = v302;
									v304 = and_r(v204, v303);
									v305 = lda_u64(v300, v304);
									v307 = and_r(v302, ne64(v305, splat64((0i64 as i64) as u64)));
									v308 = clt_r(v201, splat(3u32 as u32));
									v312 = orr_r(v308, ceq_r(orr_r(v299, v307), R([vdupq_n_u32(0); 2])));
									v313 = and_r(v204, v312);
									v314 = any(&v313);
									if v314 {
										sta_u32(a3, v313, a2);
										v318 = bsl_r(v313, splat(15u32 as u32), v202);
										v319 = orr_r(v199, v313);
										(v322, v323) = (v319, v318);
										break 'b42;
									} else {
										(v322, v323) = (v199, v202);
										break 'b42;
									}
								}
								v324 = bic_r(v204, v322);
								v325 = any(&v324);
								if v325 {
									v327 = lda_u64(v183, v324);
									v328 = lda_u64(v183, v324);
									v329 = i93ca359610bdce31(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v324, v327, v185, v328, a2);
									(v332, v333, v334) = (v324, v329, splat(0u32 as u32));
									'l51: loop {
										'b60: {
											v335 = any(&v332);
											if v335 {
												v340 = cne_r(v333, splat(4294967295u32 as u32));
												v341 = and_r(v332, v340);
												v342 = any(&v341);
												if v342 {
													'b66: {
														v345 = i9b0116bb0d215c2e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v341, a0, v333);
														v346 = ceq_r(v345, R([vdupq_n_u32(0); 2]));
														v347 = v346;
														v348 = bic_r(v341, v347);
														v349 = any(&v348);
														if v349 {
															v352 = i42da7c075bb7d1e8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v348, a0, v333);
															v357 = bsl_r(v348, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v352, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v346);
															v360 = v357;
															break 'b66;
														} else {
															v360 = v346;
															break 'b66;
														}
													}
													'b72: {
														v361 = v360;
														v362 = and_r(v341, v361);
														v363 = bic_r(v341, v362);
														v364 = bic_r(v363, v322);
														v365 = any(&v364);
														if v365 {
															'b73: {
																v368 = cge_r(v334, splat(2u32 as u32));
																v369 = and_r(v364, v368);
																v370 = any(&v369);
																if v370 {
																	v378 = lda_u64(add64(a0, splat64(168u64 as u64)), v369);
																	v379 = ld64n((cx.fp as u64 + 1536) as u64);
																	v380 = i24cf5332ba61b2d3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v369, a0, v333);
																	i1eceaa740057572c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v369, a1, 8u32, v378, v379, v203, v200, v380, cat_w(a2, R([vdupq_n_u32(0); 2])));
																	break 'b73;
																} else {
																	break 'b73;
																}
															}
															v386 = bsl_r(v364, add_r(v334, splat(1u32 as u32)), v334);
															v373 = v386;
															break 'b72;
														} else {
															v373 = v334;
															break 'b72;
														}
													}
													v374 = bic_r(v341, v322);
													v375 = any(&v374);
													if v375 {
														v388 = i0ba8f0dd2adc7ed4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v374, a0, a2, v333);
														v389 = bsl_r(v374, v388, v333);
														(v332, v333, v334) = (v374, v389, v373);
														continue 'l51;
													} else {
														break 'b60;
													}
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										}
										v337 = bsl_r(v324, splat(4294967295u32 as u32), v323);
										v56 = v337;
										break 'b4;
									}
								} else {
									v56 = v323;
									break 'b4;
								}
							} else {
								v56 = v202;
								break 'b4;
							}
						}
					} else {
						v56 = v177;
						break 'b4;
					}
				} else {
					v56 = splat(v168 as u32);
					break 'b4;
				}
			}
		} else {
			v54 = i323166e1acee484e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v35, v39, a2, v44);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `intern_hash`'s chunk of every lane.
pub(super) unsafe fn idc183715ae22695e(cx: Cx) {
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
	i09d251e68f6d1d7e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `row_is`, called.
pub(super) unsafe fn idc219a90de603938(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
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
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v62: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v3)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v46, a1, a2, v34);
							v51 = i7146beddfb8011fb(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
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
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i0239aa1678082cee(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn idc352c916d900515(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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

/// `wv_run_bound`, called.
pub(super) unsafe fn idc78fc695c03f098(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: bool;
	let mut v26: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v72: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v73: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(208u64);
		v15 = (cx.fp as u64 + 11264);
		{ let f = [(v14 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v15 as u64) as *mut u8, 48); }
		v17 = (cx.fp as u64 + 11308);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = (v18 == 2u32);
		if v19 {
			v21 = (cx.fp as u64 + 11300);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v23 = (v22 == 1u32);
			v26 = v23;
			break 'b3;
		} else {
			v26 = v19;
			break 'b3;
		}
	}
	'b8: {
		v27 = splat(if v26 { u32::MAX } else { 0 });
		v28 = and_r(v0, v27);
		v29 = (cx.fp as u64 + 11296);
		v30 = (((base_on(&v28, (v29 as u64)) as u64)) as *const u32).read_unaligned();
		v33 = splat(if ((v26 & ((v30 != 0u32)))) { u32::MAX } else { 0 });
		v34 = and_r(v0, v33);
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = fla(cx.fp as u64 + 9472, 4);
			{ let i = words2(iota(0)); stj_u32(v35, splat(0u32 as u32), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v40 = i7f14559f35ee2f66(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v35, splat64(a0 as u64), a1, a2, v38);
			v42 = ceq_r(v40, splat(4294967295u32 as u32));
			v43 = and_r(v35, v42);
			v44 = orr_r(v34, v43);
			v45 = bic_r(v35, v44);
			v46 = any(&v45);
			if v46 {
				v51 = fla(cx.fp as u64 + 16896, 48);
				cpy(at((cx.fp as u64 + 16896), iota(0), 48), [(v14 as u64); 8], &v45, 48);
				v53 = ld_u64(((cx.fp as u64 + 16896)) as *const u8, iota(0), 48);
				v54 = fla(cx.fp as u64 + 16920, 48);
				v55 = ld_u32(((cx.fp as u64 + 16920)) as *const u8, iota(0), 48);
				v60 = lda_u32(add64(v53, mul64(cat_w(add_r(v55, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v45);
				v61 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v45, a0, v60);
				v64 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v45, v40), 1);
				(v67, v68, v69) = (v45, v64, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v70 = any(&v67);
						if v70 {
							v76 = cne_r(v68, splat(0u32 as u32));
							v77 = and_r(v67, v76);
							v78 = any(&v77);
							if v78 {
								v81 = sub_r(v68, splat(1u32 as u32));
								v82 = id5b5a144eb46a143(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v77, splat64(a0 as u64), a1, v61, v81);
								v83 = v82;
								v84 = and_r(v77, v83);
								v86 = bsl_r(v84, add_r(v69, splat(1u32 as u32)), v69);
								v87 = bic_r(v77, v44);
								v88 = any(&v87);
								if v88 {
									v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 9472)) as *const u32).add(4 * r))));
									v93 = add_r(v91, mul_r(splat(4u32 as u32), v81));
									v96 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v87, v93), 1);
									v97 = bsl_r(v87, v96, v68);
									(v67, v68, v69) = (v87, v97, v86);
									continue 'l9;
								} else {
									v72 = v86;
									break 'b14;
								}
							} else {
								v72 = v69;
								break 'b14;
							}
						} else {
							v72 = v69;
							break 'b14;
						}
					}
					v73 = bsl_r(v45, v72, splat(0u32 as u32));
					v49 = v73;
					break 'b8;
				}
			} else {
				v49 = splat(0u32 as u32);
				break 'b8;
			}
		} else {
			v49 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `wv_outputs`, called.
pub(super) unsafe fn idc99dfcc078e19b7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: R<2>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v26: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: u64;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u32;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v133: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v134: R<2>;
	let mut v186: bool;
	let mut v151: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v188: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v236: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v26 = 0u32;
		v37 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v38 = ceq_r(v37, splat(6u32 as u32));
		v41 = orr_r(v38, ceq_r(v37, splat(8u32 as u32)));
		v42 = and_r(v5, v41);
		v43 = any(&v42);
		if v43 {
			if ((a11 != 0u64)) {
				i740cb5224daebd64(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v48, v49) = (v42, 1u32);
				break 'b5;
			} else {
				(v48, v49) = (v42, 1u32);
				break 'b5;
			}
		} else {
			(v48, v49) = (v19, v26);
			break 'b5;
		}
	}
	'b10: {
		v50 = bic_r(v5, v48);
		v51 = any(&v50);
		if v51 {
			'b11: {
				v56 = a7.wrapping_add(324u64);
				v57 = (((v56 as u64)) as *const u32).read_unaligned();
				v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a8), splat(0u32 as u32))));
				v64 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v50, v61), 1);
				v65 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a1, v64);
				v67 = cne_r(v65, splat(0u32 as u32));
				v68 = and_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					v74 = fla(cx.fp as u64 + 9984, 280);
					iab9f8d0ce39185aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, a0, a1, a4, a7, a8, a6);
					v76 = fla(cx.fp as u64 + 49664, 280);
					cpy(at((cx.fp as u64 + 9984), iota(0), 280), at((cx.fp as u64 + 49664), iota(0), 280), &v68, 280);
					v78 = i48ab38c6bbf27b97(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v68, v74, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v79 = bsl_r(v68, v78, splat(v49 as u32));
					v80 = orr_r(v48, v68);
					(v83, v84) = (v80, v79);
					break 'b11;
				} else {
					(v83, v84) = (v48, splat(v49 as u32));
					break 'b11;
				}
			}
			v85 = bic_r(v50, v83);
			v86 = any(&v85);
			if v86 {
				'b16: {
					v88 = (((v56 as u64)) as *const u32).read_unaligned();
					v92 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v88 as u32), a8), splat(1u32 as u32))));
					v95 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v85, v92), 1);
					v96 = fla(cx.fp as u64 + 19200, 168);
					v97 = fla(cx.fp as u64 + 24576, 168);
					i43629f6db08a68ca(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, a0, a2, v95, a3);
					v99 = fla(cx.fp as u64 + 44032, 168);
					cpy(at((cx.fp as u64 + 24576), iota(0), 168), at((cx.fp as u64 + 44032), iota(0), 168), &v85, 168);
					cpy(at((cx.fp as u64 + 19200), iota(0), 168), at((cx.fp as u64 + 24576), iota(0), 168), &v85, 168);
					v105 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(0u32 as u32))));
					v108 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v85, v105), 1);
					v109 = v108;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v86 {
								'b30: {
									if ((a10 == 3u32)) {
										v169 = i14e2748b62d87f47(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v170 = lo::<2, 4>(v169);
										v172 = lo::<2, 4>(shr64(v169, (32u64 as u32) % 64));
										v173 = ia80aecc5714e2419(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v172, v170);
										(v182, v183, v184, v185) = (v85, v173, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v186 = any(&v182);
												if v186 {
													v191 = cne_r(v183, splat(4294967295u32 as u32));
													v192 = and_r(v182, v191);
													v193 = any(&v192);
													if v193 {
														v196 = id1c58a514297565e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v192, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v183);
														v197 = v196;
														v198 = and_r(v192, v197);
														v199 = bsl_r(v198, splat(if true { u32::MAX } else { 0 }), v184);
														v200 = orr_r(v185, v198);
														v201 = bic_r(v192, v200);
														v202 = bic_r(v201, v83);
														v203 = any(&v202);
														if v203 {
															v206 = iad76ce9da9820b5d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v202, v96, v172, v170, v183);
															v207 = bsl_r(v202, v206, v183);
															(v182, v183, v184, v185) = (v202, v207, v199, v200);
															continue 'l29;
														} else {
															v188 = v199;
															break 'b42;
														}
													} else {
														v188 = v184;
														break 'b42;
													}
												} else {
													v188 = v184;
													break 'b42;
												}
											}
											if v86 {
												v210 = and_r(v188, splat(1));
												v211 = add_r(a9, splat(12u32 as u32));
												v214 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v211), 1);
												v220 = cne_r(v210, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v214.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v221 = bic_r(v85, v220);
												v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
												v180 = v222;
												break 'b30;
											} else {
												v180 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v175 = i36779011a1a52a75(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
										v176 = v175;
										v177 = bic_r(v85, v176);
										v178 = bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32));
										v180 = v178;
										break 'b30;
									}
								}
								if v86 {
									'b52: {
										v225 = ceq_r(v180, splat(1u32 as u32));
										v228 = and_r(v225, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v229 = and_r(v85, v228);
										v230 = any(&v229);
										if v230 {
											i740cb5224daebd64(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v236 = bsl_r(v85, v180, v84);
									v72 = v236;
									break 'b10;
								} else {
									v72 = v84;
									break 'b10;
								}
							} else {
								v72 = v84;
								break 'b10;
							}
						}
					}
				}
				v113 = add_r(a9, splat(24u32 as u32));
				v116 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v85, v113), 1);
				v117 = i14e2748b62d87f47(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9);
				v118 = lo::<2, 4>(v117);
				v120 = lo::<2, 4>(shr64(v117, (32u64 as u32) % 64));
				v121 = ia80aecc5714e2419(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v85, v96, v120, v118);
				(v128, v129, v130) = (v85, v121, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b39: {
									v142 = id1c58a514297565e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v138, splat64(a1 as u64), v96, v109, splat64(a7 as u64), a8, a9, v129);
									v143 = v142;
									v144 = and_r(v138, v143);
									v145 = any(&v144);
									if v145 {
										'b45: {
											if ((a11 != 0u64)) {
												i34682f78788a9777(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v144, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(a12, v130), splat((1i64 as i32) as u32), v116, v129);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v160 = bsl_r(v144, add_r(v130, splat(1u32 as u32)), v130);
										v151 = v160;
										break 'b39;
									} else {
										v151 = v130;
										break 'b39;
									}
								}
								v152 = bic_r(v138, v83);
								v153 = any(&v152);
								if v153 {
									v162 = iad76ce9da9820b5d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v152, v96, v120, v118, v129);
									v163 = bsl_r(v152, v162, v129);
									(v128, v129, v130) = (v152, v163, v151);
									continue 'l19;
								} else {
									v133 = v151;
									break 'b28;
								}
							} else {
								v133 = v130;
								break 'b28;
							}
						} else {
							v133 = v130;
							break 'b28;
						}
					}
					v134 = bsl_r(v85, v133, v84);
					v72 = v134;
					break 'b10;
				}
			} else {
				v72 = v84;
				break 'b10;
			}
		} else {
			v72 = splat(v49 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `extra_col`, called.
pub(super) unsafe fn idcb13dacc424ad12(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v31: R<2>;
	let mut v37: u32;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v44: u8;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: u32;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, v8, v5);
			'l3: loop {
				'b9: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v25 == 32u32)) {
						v37 = if any(&v16) { v18.wrapping_sub(1u32) } else { v18 };
						if ((v18 == 0u32)) {
							v44 = (((base_on(&v16, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = if any(&v16) { ((v44 as u32)) } else { v19 };
							v47 = orr_r(v20, v16);
							(v50, v51, v52) = (v47, v37, v46);
							break 'b9;
						} else {
							(v50, v51, v52) = (v20, v37, v19);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v20, v18, v19);
						break 'b9;
					}
				}
				v53 = bic_r(v16, v50);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v17.wrapping_add(1u32) } else { v17 };
					if v54 {
						v60 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v57 < v60)) {
							(v16, v17, v18, v19, v20) = (v53, v57, v51, v52, v50);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v50, v51, v52);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v50, v51, v52);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v50, v51, v52);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, v8);
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return (if any(&v31) { v29 } else { v30 });
}

/// `state_live`, called.
pub(super) unsafe fn idcc83c02d1cc97d4(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = idb5ecd2920ada419(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 6400, 80);
			i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla(cx.fp as u64 + 18432, 80);
			cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v8, 80);
			v15 = i911f5e14c652a231(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, splat64(a0 as u64), splat(a1 as u32), v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `text_next`, called.
pub(super) unsafe fn idd16c675fd6a07da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) -> R<2> {
	let mut v5: R<2>;
	let mut v11: R<2>;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v27: bool;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v32: u32;
	let mut v37: u8;
	let mut v38: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v108: u8;
	let mut v57: bool;
	let mut v135: u32;
	let mut v111: R<2>;
	let mut v112: u32;
	let mut v115: R<2>;
	let mut v116: u32;
	let mut v123: R<2>;
	let mut v124: u32;
	let mut v119: R<2>;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v113: bool;
	let mut v117: bool;
	let mut v125: bool;
	let mut v121: bool;
	let mut v129: bool;
	let mut v133: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v159: u32;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v64: u32;
	let mut v166: R<2>;
	let mut v164: R<2>;
	let mut v65: u32;
	let mut v70: u8;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v77: bool;
	let mut v167: R<2>;
	let mut v87: u32;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: bool;
	'b3: {
		v5 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0 as u64)) as *const u64).read_unaligned();
		v27 = ((((a0.wrapping_add(16u64) as u64)) as *const u8).read_unaligned() != 0);
		v28 = (((a1 as u64)) as *const u32).read_unaligned();
		if ((v28 >= v24)) {
			v41 = splat(0u32 as u32);
			break 'b3;
		} else {
			'b6: {
				v32 = (((a1 as u64)) as *const u32).read_unaligned();
				(((a1 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v25.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v38 = (v37 as u32);
				if ((!v27)) {
					break 'b6;
				} else {
					if ((v38 != 92u32)) {
						break 'b6;
					} else {
						v49 = (((a1 as u64)) as *const u32).read_unaligned();
						if ((v49 >= v24)) {
							v101 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 92u32, a2);
							v41 = splat(v101 as u32);
							break 'b3;
						} else {
							'b32: {
								'b31: {
									'b29: {
										'b30: {
											'b28: {
												'b27: {
													v103 = (((a1 as u64)) as *const u32).read_unaligned();
													(((a1 as u64)) as *mut u32).write_unaligned(v103.wrapping_add(1u32));
													v108 = (((v25.wrapping_add(((v103 as u64))) as u64)) as *const u8).read_unaligned();
													match ((v108 as u32)) {
														34u32 => {
															v135 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, 34u32, a2);
															(v111, v112) = (v11, v135);
															break 'b27;
														}
														92u32 => {
															(v111, v112) = (v5, v21);
															break 'b27;
														}
														110u32 => {
															(v115, v116) = (v5, v21);
															break 'b28;
														}
														114u32 => {
															(v123, v124) = (v5, v21);
															break 'b29;
														}
														116u32 => {
															(v119, v120) = (v5, v21);
															break 'b30;
														}
														117u32 => {
															(v127, v128) = (v5, v21);
															break 'b31;
														}
														_ => {
															(v131, v132) = (v5, splat(v21 as u32));
															break 'b32;
														}
													}
												}
												v113 = any(&v111);
												if v113 {
													v143 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v111, 92u32, a2);
													v144 = if any(&v111) { v143 } else { v112 };
													(v115, v116) = (v11, v144);
													break 'b28;
												} else {
													v41 = splat(v112 as u32);
													break 'b3;
												}
											}
											v117 = any(&v115);
											if v117 {
												v147 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v115, 10u32, a2);
												v148 = if any(&v115) { v147 } else { v116 };
												(v119, v120) = (v11, v148);
												break 'b30;
											} else {
												v41 = splat(v116 as u32);
												break 'b3;
											}
										}
										v121 = any(&v119);
										if v121 {
											v151 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v119, 9u32, a2);
											v152 = if any(&v119) { v151 } else { v120 };
											(v123, v124) = (v11, v152);
											break 'b29;
										} else {
											v41 = splat(v120 as u32);
											break 'b3;
										}
									}
									v125 = any(&v123);
									if v125 {
										v155 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v123, 13u32, a2);
										v156 = if any(&v123) { v155 } else { v124 };
										(v127, v128) = (v11, v156);
										break 'b31;
									} else {
										v41 = splat(v124 as u32);
										break 'b3;
									}
								}
								v129 = any(&v127);
								if v129 {
									'b51: {
										v159 = i3e127bd947cb1134(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, a0, a1);
										if ((v159 == 4294967295u32)) {
											v166 = splat(4294967295u32 as u32);
											break 'b51;
										} else {
											v164 = ie8ec2fb628c396a6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v127, splat(v159 as u32), a2);
											v166 = v164;
											break 'b51;
										}
									}
									v167 = bsl_r(v127, v166, splat(v128 as u32));
									(v131, v132) = (v11, v167);
									break 'b32;
								} else {
									v41 = splat(v128 as u32);
									break 'b3;
								}
							}
							v133 = any(&v131);
							if v133 {
								v169 = (((a1 as u64)) as *const u32).read_unaligned();
								(((a1 as u64)) as *mut u32).write_unaligned(v169.wrapping_sub(1u32));
								v172 = ib4e53be7f67813ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v131, 92u32, a2);
								v173 = bsl_r(v131, splat(v172 as u32), v132);
								v41 = v173;
								break 'b3;
							} else {
								v41 = v132;
								break 'b3;
							}
						}
					}
				}
			}
			'b13: {
				if ((v38 < 128u32)) {
					v55 = 1u32;
					break 'b13;
				} else {
					if ((v38 < 224u32)) {
						v55 = 2u32;
						break 'b13;
					} else {
						if ((v38 < 240u32)) {
							v55 = 3u32;
							break 'b13;
						} else {
							v55 = 4u32;
							break 'b13;
						}
					}
				}
			}
			'b33: {
				(((a2 as u64)) as *mut u32).write_unaligned(v38);
				v57 = (1u32 < v55);
				if v57 {
					v79 = (((a1 as u64)) as *const u32).read_unaligned();
					v80 = (v79 < v24);
					v83 = v80;
					break 'b33;
				} else {
					v83 = v57;
					break 'b33;
				}
			}
			if v83 {
				v64 = 1u32;
				'l50: loop {
					v65 = (((a1 as u64)) as *const u32).read_unaligned();
					(((a1 as u64)) as *mut u32).write_unaligned(v65.wrapping_add(1u32));
					v70 = (((v25.wrapping_add(((v65 as u64))) as u64)) as *const u8).read_unaligned();
					v71 = (v70 as u32);
					v73 = v71.wrapping_shl(8u32.wrapping_mul(v64) as u32);
					v74 = (((a2 as u64)) as *const u32).read_unaligned();
					(((a2 as u64)) as *mut u32).write_unaligned(((v74 | v73)));
					v77 = any(&v5);
					if v77 {
						v87 = v64.wrapping_add(1u32);
						if v77 {
							'b58: {
								v90 = (v87 < v55);
								if v90 {
									v93 = (((a1 as u64)) as *const u32).read_unaligned();
									v94 = (v93 < v24);
									v97 = v94;
									break 'b58;
								} else {
									v97 = v90;
									break 'b58;
								}
							}
							if v97 {
								v64 = v87;
								continue 'l50;
							} else {
								v41 = splat(v55 as u32);
								break 'b3;
							}
						} else {
							v41 = splat(v55 as u32);
							break 'b3;
						}
					} else {
						v41 = splat(v55 as u32);
						break 'b3;
					}
				}
			} else {
				v41 = splat(v55 as u32);
				break 'b3;
			}
		}
	}
	return v41;
}

