//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9818d1f7d01099e7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v195: R<2>;
	let mut v199: u64;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v224: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: R<1>;
	let mut v237: u64;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v231: bool;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v274: u32;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v249: R<1>;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v264: u32;
	let mut v268: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v306: u32;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v339: R<2>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v346: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<2>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v372: R<1>;
	let mut v374: u32;
	let mut v378: R<1>;
	v15 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (cx.fp as u64 + 7936);
	v69 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v71 = (cx.fp as u64 + 45056);
	{ let f = [(v71 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v69 as u64) as *mut u8, 176); }
	{ let f = [(v69 as u64); 16]; core::ptr::copy(f[first(&v15)] as *const u8, (v68 as u64) as *mut u8, 176); }
	v74 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v78 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v66) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v96 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v101 = (((v92.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v96, splat(v101 as u32));
			v103 = v102;
			v104 = bic_r(v15, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v108 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v109 = (v108 != 0u32);
					if v109 {
						v124 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v122 = bsl_r(v104, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
						v124 = v122;
						break 'b8;
					}
				}
				v125 = bsl_r(v104, v124, v102);
				v112 = v125;
				break 'b7;
			} else {
				v112 = v102;
				break 'b7;
			}
		}
		v113 = v112;
		v114 = and_r(v15, v113);
		v115 = bic_r(v15, v114);
		v116 = any(&v115);
		if v116 {
			v128 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v128);
			v131 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v131);
			v134 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v134);
			v137 = (((v82.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v137);
			v140 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v140);
			v143 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v143);
			v145 = v141.wrapping_add(324u64);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			v150 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v146 as u32), v96), splat(3u32 as u32))));
			v153 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v115, v150), 1);
			v155 = cne_r(v153, splat(1610612737u32 as u32));
			v156 = and_r(v115, v155);
			v157 = orr_r(v114, v156);
			v158 = bic_r(v115, v157);
			v159 = any(&v158);
			if v159 {
				'b15: {
					v162 = (((v85 as u64)) as *const u32).read_unaligned();
					v164 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = (((v145 as u64)) as *const u32).read_unaligned();
					v169 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v165 as u32), v96), splat(0u32 as u32))));
					v172 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v158, v169), 1);
					v173 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, splat64(v129 as u64), v172, splat(v162 as u32));
					v174 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
					v175 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162, v164);
					v176 = fla(cx.fp as u64 + 22784, 48);
					v177 = v82.wrapping_add(56u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v68, v178);
					v181 = (((v82.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v68, v181);
					v183 = fla(cx.fp as u64 + 24320, 48);
					v185 = splat(if ((v179 == v179)) { u32::MAX } else { 0 });
					v186 = bic_r(v158, v185);
					v188 = splat(if ((v182 == v182)) { u32::MAX } else { 0 });
					v189 = bic_r(v158, v188);
					v190 = orr_r(v186, v189);
					v191 = any(&v190);
					if v191 {
						ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v82, splat64(v179 as u64), splat64(v182 as u64), 5u32, v164, 2u32);
						v195 = fla(cx.fp as u64 + 31232, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 31232), iota(0), 48), &v158, 48);
						break 'b15;
					} else {
						i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v82, v179, v182, 5u32, v164, 2u32);
						v199 = (cx.fp as u64 + 31232);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v199 as u64); 16], &v158, 48);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v158, 48);
					v204 = cne_r(v174, splat(4294967295u32 as u32));
					v205 = and_r(v158, v204);
					v206 = bic_r(v158, v204);
					v207 = any(&v205);
					if v207 {
						'b21: {
							v209 = ifcf59df3e3b42896(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v205, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v175, v162, v164);
							v210 = add_r(v173, splat(8u32 as u32));
							v213 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v205, v210), 1);
							v214 = i15a97aab7fbe6e33(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v205, splat64(v68 as u64), splat64(v138 as u64), splat64(v144 as u64), v209, v213, v174);
							v215 = mul_r(splat(4u32 as u32), v209);
							v218 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v215, splat(1u32 as u32))));
							v221 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v205, v218), 1);
							v224 = add64(v214, sx64(v221));
							v226 = lt64s(v224, splat64((0i64 as i64) as u64));
							v227 = and_r(v205, v226);
							v228 = any(&v227);
							if v228 {
								v233 = (((v177 as u64)) as *const u32).read_unaligned();
								v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v227, v68, v233);
								{ let a = [(v234.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v227); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v237 = v93.wrapping_add(360u64);
								(((v237 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v240 = orr_r(v157, v227);
								v243 = v240;
								break 'b21;
							} else {
								v243 = v157;
								break 'b21;
							}
						}
						v244 = bic_r(v205, v243);
						v245 = any(&v244);
						if v245 {
							v249 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v215, splat(2u32 as u32))));
							v251 = add64(splat64(v144 as u64), cat_w(v249, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v249); stj_u32(v244, (lo::<1, 2>(v214)), |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v254 = eq64(v214, splat64((0i64 as i64) as u64));
							v255 = eq64(v224, splat64((0i64 as i64) as u64));
							v256 = and_r(v254, splat(1));
							v259 = ceq_r(v256, and_r(v255, splat(1)));
							v260 = and_r(v244, v259);
							v261 = any(&v260);
							if v261 {
								v264 = (((v145 as u64)) as *const u32).read_unaligned();
								v268 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v264 as u32), v96), splat(3u32 as u32))));
								{ let i = words1(v268); stj_u32(v260, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b20;
							} else {
								break 'b20;
							}
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				}
				v231 = any(&v206);
				if v231 {
					'b30: {
						v274 = (((v145 as u64)) as *const u32).read_unaligned();
						v278 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v274 as u32), v96), splat(2u32 as u32))));
						v281 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v206, v278), 1);
						v283 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v281.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v284 = v283;
						v285 = and_r(v206, v284);
						v286 = any(&v285);
						if v286 {
							v289 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v285, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
							v291 = bsl_r(v285, cne_r(v289, splat(4294967295u32 as u32)), v283);
							v294 = v291;
							break 'b30;
						} else {
							v294 = v283;
							break 'b30;
						}
					}
					v295 = v294;
					v296 = and_r(v206, v295);
					v297 = any(&v296);
					if v297 {
						'b37: {
							v299 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v296, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
							v300 = and_r(v175, splat(2147483647u32 as u32));
							v301 = ifcf59df3e3b42896(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v296, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v300, v162, v164);
							v302 = cne_r(v301, splat(4294967295u32 as u32));
							v304 = add_r(splat(v164.wrapping_mul(8u32) as u32), v300);
							v306 = (((v138.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v309 = add_r(add_r(splat(v306 as u32), mul_r(splat(128u32 as u32), v304)), splat(8u32 as u32));
							v312 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v296, v309), 1);
							v313 = cne_r(v312, splat(0u32 as u32));
							v314 = v313;
							v315 = and_r(v296, v314);
							v316 = fla(cx.fp as u64 + 22816, 48);
							v317 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
							v320 = and_r(v313, cne_r(v317, splat(0u32 as u32)));
							v321 = and_r(v296, v320);
							v322 = any(&v321);
							if v322 {
								'b38: {
									v325 = ifcf59df3e3b42896(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v321, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v175, v162, v164);
									v326 = add_r(v173, splat(8u32 as u32));
									v329 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v321, v326), 1);
									v330 = i3d814953025d3200(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v321, splat64(v68 as u64), splat64(v138 as u64), splat64(v144 as u64), v325, v329, v299);
									v334 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v325), splat(2u32 as u32))));
									v337 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v321, v334), 1);
									v339 = cat_w(sub_r(splat(4294967295u32 as u32), v337), R([vdupq_n_u32(0); 1]));
									v340 = ceq_r(v330, splat(4294967295u32 as u32));
									v341 = v340;
									v342 = bic_r(v321, v341);
									v343 = any(&v342);
									if v343 {
										v352 = mul_r(splat(8u32 as u32), v299);
										v355 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v352, splat(2u32 as u32))));
										v358 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v342, v355), 1);
										v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v352, splat(1u32 as u32))));
										v364 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v342, v361), 1);
										v366 = i1f380180fbffb6b4(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v342, v68, v358, v330, sub_r(v364, splat(1u32 as u32)));
										v368 = bsl_r(v342, lt64s(v366, v339), v340);
										v371 = v368;
										break 'b38;
									} else {
										v371 = v340;
										break 'b38;
									}
								}
								v372 = bsl_r(v321, v371, splat(if false { u32::MAX } else { 0 }));
								v346 = v372;
								break 'b37;
							} else {
								v346 = splat(if false { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v348 = orr_r(v302, v346);
						v349 = and_r(v296, v348);
						v350 = any(&v349);
						if v350 {
							v374 = (((v145 as u64)) as *const u32).read_unaligned();
							v378 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v374 as u32), v96), splat(3u32 as u32))));
							{ let i = words1(v378); stj_u32(v349, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		} else {
			return ;
		}
	}
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i984811a05de8aee1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i581383647c9da90c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `wave_retract_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9854a4fb50da1e9a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i34917731a81d1bdd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, splat(v150 as u32), v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9863b814aced7d66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 38400);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(16u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(v123, v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9873c623b742452b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v15 = (l64(a4)[first(&v3)] as u64);
		v17 = eq64(a4, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v22 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
			v23 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
			v24 = cne_r(v23, a2);
			v25 = v24;
			v26 = bic_r(v3, v25);
			v27 = add_r(a1, splat(4u32 as u32));
			v30 = ld_u32(base_on(&v26, 0u64.wrapping_add((a0 as u64))), ix_on(v26, v27), 1);
			v33 = orr_r(v24, cne_r(v30, splat(a3 as u32)));
			v34 = and_r(v3, v33);
			v35 = bic_r(v3, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48) = (v35, splat(0u32 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v34);
				'l6: loop {
					'b11: {
						v49 = any(&v44);
						if v49 {
							v57 = clt_r(v45, splat(a3 as u32));
							v58 = and_r(v44, v57);
							v59 = any(&v58);
							if v59 {
								v62 = add64(v22, splat64(8u64 as u64));
								v66 = lda_u16(add64(v62, cat_w(mul_r(splat(2u32 as u32), v45), R([vdupq_n_u32(0); 1]))), v58);
								v68 = bsl_r(v58, v66, v46);
								v72 = lda_u32(add64(a4, mul64(cat_w(v45, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v58);
								v74 = cne_r(v68, v72);
								v75 = and_r(v58, v74);
								v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v47);
								v77 = orr_r(v48, v75);
								v78 = bic_r(v58, v77);
								v79 = any(&v78);
								if v79 {
									v83 = bsl_r(v78, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48) = (v78, v83, v68, v76, v77);
									continue 'l6;
								} else {
									(v51, v52) = (v77, v76);
									break 'b11;
								}
							} else {
								(v51, v52) = (v48, v47);
								break 'b11;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b11;
						}
					}
					v53 = bic_r(v35, v51);
					v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
					v40 = v54;
					break 'b5;
				}
			} else {
				v40 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v38 = i248f9523d9d4ffae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, a0, a1, a2, a3, v15);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98b8fe07e5dc420b(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla(cx.fp as u64 + 6912, 368);
	iedaf4790446a10c9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v21, a4);
	v24 = fla(cx.fp as u64 + 61440, 368);
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v1, 368);
	v26 = fla(cx.fp as u64 + 18944, 368);
	cpy(at((cx.fp as u64 + 18944), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `po_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98c145b8b929e666(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v39: R<2>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v165: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v155: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v167: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v168: R<2>;
	let mut v115: bool;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v211: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	'b3: {
		v3 = k;
		v11 = 0u32;
		v14 = R([vdupq_n_u32(0); 1]);
		v15 = 0u64;
		v22 = iff1e69bf2a23fd5f(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
		(((a6 as u64)) as *mut u32).write_unaligned(3u32);
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v14, splat64(v15 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, splat(0u32 as u32), splat64(v15 as u64), splat(v11 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			'l6: loop {
				'b12: {
					v48 = any(&v41);
					if v48 {
						v54 = clt_r(v42, v22);
						v57 = and_r(v54, clt_r(v42, splat(16u32 as u32)));
						v58 = and_r(v41, v57);
						v59 = any(&v58);
						if v59 {
							'b19: {
								v65 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v42.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
								v66 = and_r(v58, v65);
								v67 = bic_r(v58, v66);
								v68 = bic_r(v67, v32);
								v69 = any(&v68);
								if v69 {
									'b21: {
										v72 = fla(cx.fp as u64 + 11776, 8);
										v73 = (words1(v42)[first(&v68)] as u32);
										v74 = ia320f85c5eb779fe(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), splat64(a1 as u64), a2, v73, v72);
										v75 = fla(cx.fp as u64 + 13056, 24);
										i2f818c62c4a29c0c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), a3, v73, v75);
										v77 = ceq_r(v74, splat(4u32 as u32));
										v79 = orr_r(v77, ceq_r(v74, splat(5u32 as u32)));
										v80 = v79;
										v81 = and_r(v68, v80);
										v82 = any(&v81);
										if v82 {
											v93 = ld64n((cx.fp as u64 + 11776) as u64);
											v94 = fla(cx.fp as u64 + 12288, 8);
											v95 = (words1(v42)[first(&v81)] as u32);
											v96 = i1db97553f718be08(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v81, splat64(a0 as u64), a3, v95, v93, v94);
											v97 = bsl_r(v81, v96, v79);
											v100 = v97;
											break 'b21;
										} else {
											v100 = v79;
											break 'b21;
										}
									}
									'b31: {
										v101 = v100;
										v102 = and_r(v68, v101);
										v103 = bic_r(v68, v101);
										v104 = any(&v102);
										if v104 {
											v106 = fla(cx.fp as u64 + 12288, 8);
											v107 = ld64n((cx.fp as u64 + 12288) as u64);
											v108 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, v107, 65536u64);
											v109 = bsl_w(v102, v108, v43);
											v110 = bsl_r(v102, splat(1u32 as u32), v44);
											(v113, v114) = (v109, v110);
											break 'b31;
										} else {
											(v113, v114) = (v43, v44);
											break 'b31;
										}
									}
									'b39: {
										v115 = any(&v103);
										if v115 {
											'b42: {
												v117 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
												v119 = eq64(v117, splat64(0u64 as u64));
												v120 = and_r(v103, v119);
												v121 = bic_r(v103, v119);
												v122 = any(&v120);
												if v122 {
													v136 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, a5, 65536u64);
													v137 = bsl_w(v120, v136, v113);
													v138 = bsl_r(v120, splat(4u32 as u32), v114);
													(v141, v142) = (v137, v138);
													break 'b42;
												} else {
													(v141, v142) = (v113, v114);
													break 'b42;
												}
											}
											v143 = any(&v121);
											if v143 {
												v145 = fla(cx.fp as u64 + 13072, 24);
												v146 = ld_u64(((cx.fp as u64 + 13072)) as *const u8, iota(0), 24);
												v147 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v121, v146, 65536u64);
												v148 = ld_u64(((cx.fp as u64 + 13056)) as *const u8, iota(0), 24);
												v150 = bsl_w(v121, bsl_w(v121, { let w0 = l64(v147); let w1 = l64(v148); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v141);
												v151 = bsl_r(v121, splat(2u32 as u32), v142);
												(v125, v126) = (v150, v151);
												break 'b39;
											} else {
												(v125, v126) = (v141, v142);
												break 'b39;
											}
										} else {
											(v125, v126) = (v113, v114);
											break 'b39;
										}
									}
									v127 = ceq_r(v45, splat(4294967295u32 as u32));
									v130 = orr_r(v127, lt64(v125, v46));
									v131 = and_r(v68, v130);
									v132 = bsl_w(v131, v125, v46);
									v133 = bsl_r(v131, v126, v47);
									v134 = bsl_r(v131, v42, v45);
									(v85, v86, v87, v88, v89) = (v125, v126, v134, v132, v133);
									break 'b19;
								} else {
									(v85, v86, v87, v88, v89) = (v43, v44, v45, v46, v47);
									break 'b19;
								}
							}
							v90 = bic_r(v58, v32);
							v91 = any(&v90);
							if v91 {
								v155 = bsl_r(v90, add_r(v42, splat(1u32 as u32)), v42);
								(v41, v42, v43, v44, v45, v46, v47) = (v90, v155, v85, v86, v87, v88, v89);
								continue 'l6;
							} else {
								(v50, v51, v52) = (v88, v89, v87);
								break 'b12;
							}
						} else {
							(v50, v51, v52) = (v46, v47, v45);
							break 'b12;
						}
					} else {
						(v50, v51, v52) = (v46, v47, v45);
						break 'b12;
					}
				}
				if v35 {
					(((a6 as u64)) as *mut u32).write_unaligned((words1(v51)[last(&v34)] as u32));
					(v161, v162, v163, v164) = (v34, splat(0u32 as u32), splat64(v15 as u64), v50);
					'l20: loop {
						'b30: {
							v165 = any(&v161);
							if v165 {
								v170 = clt_r(v162, v22);
								v173 = and_r(v170, clt_r(v162, splat(16u32 as u32)));
								v174 = and_r(v161, v173);
								v175 = any(&v174);
								if v175 {
									'b36: {
										v180 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v162.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v183 = orr_r(v180, ceq_r(v162, v52));
										v184 = and_r(v174, v183);
										v185 = bic_r(v174, v184);
										v186 = bic_r(v185, v32);
										v187 = any(&v186);
										if v187 {
											v190 = fla(cx.fp as u64 + 11776, 24);
											v191 = (words1(v162)[first(&v186)] as u32);
											i2f818c62c4a29c0c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v186, splat64(a0 as u64), a3, v191, v190);
											v193 = fla(cx.fp as u64 + 11784, 24);
											v194 = ld_u64(((cx.fp as u64 + 11784)) as *const u8, iota(0), 24);
											v196 = lt64(splat64(1u64 as u64), v194);
											v197 = and_r(v186, v196);
											v198 = bic_r(v186, v196);
											v200 = bsl_w(v198, splat64(1u64 as u64), bsl_w(v197, v194, v163));
											v202 = bsl_w(v186, bsl_w(v186, { let w0 = l64(v164); let w1 = l64(v200); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v164);
											(v205, v206) = (v200, v202);
											break 'b36;
										} else {
											(v205, v206) = (v163, v164);
											break 'b36;
										}
									}
									v207 = bic_r(v174, v32);
									v208 = any(&v207);
									if v208 {
										v211 = bsl_r(v207, add_r(v162, splat(1u32 as u32)), v162);
										(v161, v162, v163, v164) = (v207, v211, v205, v206);
										continue 'l20;
									} else {
										v167 = v206;
										break 'b30;
									}
								} else {
									v167 = v164;
									break 'b30;
								}
							} else {
								v167 = v164;
								break 'b30;
							}
						}
						v168 = bsl_w(v34, v167, v33);
						v39 = v168;
						break 'b7;
					}
				} else {
					v39 = v33;
					break 'b7;
				}
			}
		} else {
			v39 = v33;
			break 'b7;
		}
	}
	return v39;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98d6c79542d8cced(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v16: R<2>;
	let mut v30: R<2>;
	let mut v35: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v39: R<1>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(v12, a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = cat_w(v12, R([vdupq_n_u32(0); 1]));
					v35 = bsl_w(v26, orr_r(v13, shlv64(v30, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v12), R([vdupq_n_u32(0); 1]))), splat(63)))), v13);
					if v27 {
						v39 = bsl_r(v26, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v26, v39, v35);
						continue 'l1;
					} else {
						v16 = v35;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		v17 = fla(cx.fp as u64 + 6912, 368);
		i2cf3cb6f1fddceb9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla(cx.fp as u64 + 61440, 368);
		cpy(at((cx.fp as u64 + 6912), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v1, 368);
		v21 = fla(cx.fp as u64 + 18944, 368);
		cpy(at((cx.fp as u64 + 18944), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
		return ;
	}
}

/// `state_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98e1b111b1739b40(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v8: bool;
	let mut v9: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	'b3: {
		v2 = k;
		v8 = false;
		v9 = R([vdupq_n_u32(0); 1]);
		if ((a3 == 0u32)) {
			v15 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			(v17, v18, v19, v20) = (v2, splat(a1 as u32), splat(if v8 { u32::MAX } else { 0 }), v9);
			'l4: loop {
				'b9: {
					v21 = any(&v17);
					if v21 {
						v27 = cne_r(v18, splat(4294967295u32 as u32));
						v28 = and_r(v17, v27);
						v29 = any(&v28);
						if v29 {
							v32 = fla(cx.fp as u64 + 6656, 80);
							v33 = fla(cx.fp as u64 + 9216, 80);
							i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, a0, v18);
							v35 = fla(cx.fp as u64 + 20992, 80);
							cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v28, 80);
							cpy(at((cx.fp as u64 + 6656), iota(0), 80), at((cx.fp as u64 + 9216), iota(0), 80), &v28, 80);
							v38 = i3433602ef9d231b0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v28, v32, splat64(a2 as u64), splat(a3 as u32));
							v40 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
							v41 = and_r(v28, v40);
							v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v19);
							v43 = orr_r(v20, v41);
							v44 = bic_r(v28, v43);
							v45 = fla(cx.fp as u64 + 6708, 80);
							v46 = ld_u32(((cx.fp as u64 + 6708)) as *const u8, iota(0), 80);
							v47 = bsl_r(v44, v46, v18);
							(v17, v18, v19, v20) = (v44, v47, v42, v43);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v23 = bic_r(v2, v20);
				v24 = bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v19);
				v15 = v24;
				break 'b3;
			}
		}
	}
	return v15;
}

/// `anti_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i98f10227acb6a1be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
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
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `consolidate_encwords_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99309c8688091c40(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v187: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73728);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 216);
				v107 = fla(cx.fp as u64 + 26880, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 76800, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v94, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v94, 216);
				v112 = fla(cx.fp as u64 + 33792, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v114);
				v116 = fla(cx.fp as u64 + 20180, 216);
				v117 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v118 = fla(cx.fp as u64 + 35840, 64);
				v120 = splat(if ((v115 == v115)) { u32::MAX } else { 0 });
				v121 = bic_r(v94, v120);
				v122 = any(&v121);
				if v122 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v115 as u64), v117);
					v126 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v115, v117);
					v130 = fla(cx.fp as u64 + 59904, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 59904), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v94, 64);
				v134 = (((v113 as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v134);
				v136 = fla(cx.fp as u64 + 38144, 104);
				v138 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v47, v138);
				v140 = fla(cx.fp as u64 + 56832, 64);
				cpy(at((cx.fp as u64 + 56832), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v94, 64);
				v142 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 64);
				v144 = lda_u32(add64(v142, splat64(4u64 as u64)), v94);
				v145 = fla(cx.fp as u64 + 41472, 104);
				v147 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
				v148 = bic_r(v94, v147);
				v149 = (l64(v106)[first(&v94)] as u64);
				v151 = eq64(v106, splat64(v149 as u64));
				v152 = bic_r(v94, v151);
				v153 = orr_r(v148, v152);
				v154 = any(&v153);
				if v154 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, splat64(v139 as u64), v106, v144);
					v157 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v139, v149, v144);
					v161 = fla(cx.fp as u64 + 82944, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 82944), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v94, 104);
				v165 = fla(cx.fp as u64 + 44800, 360);
				v166 = (l64(v112)[first(&v94)] as u64);
				v168 = eq64(v112, splat64(v166 as u64));
				v169 = bic_r(v94, v168);
				v170 = orr_r(v152, v169);
				v172 = splat(if ((v135 == v135)) { u32::MAX } else { 0 });
				v173 = bic_r(v94, v172);
				v174 = orr_r(v170, v173);
				v175 = (l64(v136)[first(&v94)] as u64);
				v177 = eq64(v136, splat64(v175 as u64));
				v178 = bic_r(v94, v177);
				v179 = orr_r(v174, v178);
				v180 = any(&v179);
				if v180 {
					i5b8355b32244959c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v106, v112, splat64(v135 as u64), v136);
					v183 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				} else {
					ia1804b4e80325550(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v149, v166, v135, v175);
					v187 = fla(cx.fp as u64 + 89088, 360);
					cpy(at((cx.fp as u64 + 44800), iota(0), 360), at((cx.fp as u64 + 89088), iota(0), 360), &v94, 360);
					break 'b19;
				}
			}
			i5be7e5af8121d65f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v94, v165, splat64(v135 as u64), v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9933775d5da19263(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0)] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ie4a121053d49f7ca(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i845a633be13f91c8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99aa1d748aae770f(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v6: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v43: R<1>;
	v6 = k;
	v17 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<1, 2>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words1(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `po_rel`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99b264e381d3426b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<1>;
	let mut v15: R<2>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = ie19f3dffa37b13b6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 5u32);
	return v15;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99ba1bb13c68c243(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 1])));
}

/// `seq_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99d95f8decce0d4b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v4: i64;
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
		v4 = 0i64;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i433a355fa650f365(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
				v20 = lda_u32(a1, v0);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v0, v22);
				v24 = bic_r(v0, v22);
				v25 = any(&v23);
				if v25 {
					v31 = add64(a1, splat64(8u64 as u64));
					v32 = lda_u32(v31, v23);
					v33 = lda_u32(v31, v23);
					v35 = ibe4238ec4c652d09(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, a0, a1, a2, cge_r(v33, splat(3u32 as u32)));
					v36 = iaef2f9e7b7d3d837(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v23, v32, v19, v35);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat64(v4 as u64);
					break 'b6;
				}
			}
			v40 = bsl_w(v24, v19, v39);
			v29 = v40;
			break 'b5;
		} else {
			v27 = i473b7f7d513df65e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99fd44b19c222c4b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v16: u32;
	let mut v18: i64;
	let mut v31: bool;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v128: R<2>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v129: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v427: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v374: R<2>;
	let mut v376: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<2>;
	let mut v395: bool;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	'b5: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = 0i64;
		v31 = false;
		v32 = 0u64;
		v33 = (l64(a0)[first(&v5)] as u64);
		v35 = eq64(a0, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = (l64(a1)[first(&v5)] as u64);
		v39 = eq64(a1, splat64(v37 as u64));
		v40 = bic_r(v5, v39);
		v41 = orr_r(v36, v40);
		v42 = (l64(a2)[first(&v5)] as u64);
		v44 = eq64(a2, splat64(v42 as u64));
		v45 = bic_r(v5, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a3)[first(&v5)] as u64);
		v49 = eq64(a3, splat64(v47 as u64));
		v50 = bic_r(v5, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a4)[first(&v5)] as u64);
		v54 = eq64(a4, splat64(v52 as u64));
		v55 = bic_r(v5, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			'b6: {
				v59 = add64(a4, splat64(324u64 as u64));
				v60 = lda_u32(v59, v5);
				v67 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v60, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
				v69 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
				v74 = lda_u32(add64(a1, cat_w(add_r(v69, mul_r(splat(4u32 as u32), v67)), R([vdupq_n_u32(0); 1]))), v5);
				v78 = lda_u32(add64(a1, cat_w(add_r(v74, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
				v79 = fla(cx.fp as u64 + 8704, 280);
				v80 = fla(cx.fp as u64 + 17664, 280);
				v81 = orr_r(v46, v55);
				v82 = orr_r(v81, v50);
				v83 = any(&v82);
				if v83 {
					i295ee0ba17849826(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, a0, a1, a2, a4, a5, a3);
					v90 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				} else {
					i81f4a9d36bcc26ba(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v5, v33, v37, v42, v52, a5, v47);
					v94 = fla(cx.fp as u64 + 46592, 280);
					cpy(at((cx.fp as u64 + 17664), iota(0), 280), at((cx.fp as u64 + 46592), iota(0), 280), &v5, 280);
					break 'b6;
				}
			}
			cpy(at((cx.fp as u64 + 8704), iota(0), 280), at((cx.fp as u64 + 17664), iota(0), 280), &v5, 280);
			(v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v31 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v31 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v32 as u64), splat(v16 as u32), splat64(v18 as u64), splat64(v32 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l7: loop {
				'b12: {
					v126 = any(&v99);
					if v126 {
						v132 = clt_r(v100, v78);
						v133 = and_r(v99, v132);
						v134 = any(&v133);
						if v134 {
							'b17: {
								v137 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v133, a1, v67, v100);
								v139 = add64(a1, cat_w(v137, R([vdupq_n_u32(0); 1])));
								v140 = lda_u32(v139, v133);
								v141 = bsl_r(v133, v140, v101);
								v142 = ceq_r(v141, splat(6u32 as u32));
								v145 = bsl_r(v133, orr_r(v142, ceq_r(v141, splat(8u32 as u32))), v102);
								v146 = v145;
								v147 = and_r(v133, v146);
								v148 = orr_r(v103, v147);
								v149 = bic_r(v133, v148);
								v150 = any(&v149);
								if v150 {
									'b18: {
										v155 = add64(a1, cat_w(add_r(v137, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v156 = lda_u32(v155, v149);
										v157 = bsl_r(v149, v156, v104);
										v158 = ceq_r(v157, splat(4294967295u32 as u32));
										v159 = v158;
										v160 = bic_r(v149, v159);
										v161 = any(&v160);
										if v161 {
											v190 = lda_u32(add64(a1, cat_w(add_r(v137, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v160);
											v192 = bsl_r(v160, and_r(v190, splat(255u32 as u32)), v105);
											v194 = bsl_r(v160, cne_r(v192, splat(255u32 as u32)), v158);
											(v197, v198) = (v194, v192);
											break 'b18;
										} else {
											(v197, v198) = (v158, v105);
											break 'b18;
										}
									}
									'b23: {
										v199 = v197;
										v200 = bic_r(v149, v199);
										v201 = any(&v200);
										if v201 {
											v203 = lda_u32(v139, v200);
											v204 = bsl_r(v200, v203, v106);
											v206 = bsl_r(v200, ceq_r(v204, splat(7u32 as u32)), v197);
											(v209, v210) = (v206, v204);
											break 'b23;
										} else {
											(v209, v210) = (v197, v106);
											break 'b23;
										}
									}
									v211 = v209;
									v212 = and_r(v149, v211);
									v213 = bic_r(v149, v212);
									v214 = any(&v213);
									if v214 {
										'b28: {
											v219 = lda_u32(add64(a1, cat_w(add_r(v137, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
											v220 = bsl_r(v213, v219, v107);
											v221 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v213, a2, v220);
											v222 = ceq_r(v221, splat(4294967295u32 as u32));
											v223 = v222;
											v224 = bic_r(v213, v223);
											v225 = any(&v224);
											if v225 {
												v234 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v221), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v224);
												v235 = bsl_r(v224, v234, v108);
												v237 = bsl_r(v224, ceq_r(v235, splat(4294967295u32 as u32)), v222);
												(v240, v241) = (v237, v235);
												break 'b28;
											} else {
												(v240, v241) = (v222, v108);
												break 'b28;
											}
										}
										'b31: {
											v242 = v240;
											v243 = bic_r(v213, v242);
											v244 = any(&v243);
											if v244 {
												v252 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v221), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v243);
												v253 = bsl_r(v243, v252, v109);
												v255 = lda_u32(add64(a2, splat64(324u64 as u64)), v243);
												v261 = lda_u32(add64(a2, cat_w(add_r(add_r(v255, mul_r(splat(128u32 as u32), v253)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v243);
												v263 = bsl_r(v243, cne_r(v261, splat(0u32 as u32)), v110);
												v265 = bsl_r(v243, ceq_r(v263, R([vdupq_n_u32(0); 1])), v240);
												(v268, v269, v270) = (v265, v253, v263);
												break 'b31;
											} else {
												(v268, v269, v270) = (v240, v109, v110);
												break 'b31;
											}
										}
										v271 = v268;
										v272 = and_r(v213, v271);
										v273 = orr_r(v212, v272);
										v274 = bic_r(v213, v148);
										v275 = bic_r(v274, v273);
										v276 = any(&v275);
										if v276 {
											'b36: {
												v278 = lda_u32(v155, v275);
												v279 = bsl_r(v275, v278, v111);
												v280 = add_r(splat(4u32 as u32), v279);
												v281 = lda_u32(v59, v275);
												v282 = bsl_r(v275, v281, v112);
												v287 = bsl_r(v275, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v282, a5), v280))), v113);
												v290 = lda_u32(add64(a4, cat_w(v287, R([vdupq_n_u32(0); 1]))), v275);
												v293 = add64(a1, cat_w(add_r(v137, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v294 = lda_u32(v293, v275);
												v297 = bsl_r(v275, and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v114);
												v299 = ceq_r(v297, splat(2u32 as u32));
												v300 = and_r(v275, v299);
												v301 = bic_r(v275, v299);
												v302 = any(&v300);
												if v302 {
													v305 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v300, a2, a3, v221);
													v306 = bsl_r(v300, v305, v115);
													v309 = v306;
													break 'b36;
												} else {
													v309 = v115;
													break 'b36;
												}
											}
											'b39: {
												v310 = bsl_r(v301, splat(4294967295u32 as u32), v309);
												v311 = ceq_r(v310, splat(4294967295u32 as u32));
												v314 = and_r(v311, cne_r(and_r(v290, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v315 = v314;
												v316 = and_r(v275, v315);
												v317 = any(&v316);
												if v317 {
													v319 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v316, a2, a3, v221);
													v321 = bsl_r(v316, cne_r(v319, splat(4294967295u32 as u32)), v314);
													v324 = v321;
													break 'b39;
												} else {
													v324 = v314;
													break 'b39;
												}
											}
											'b42: {
												v325 = v324;
												v326 = and_r(v275, v325);
												v327 = bic_r(v275, v325);
												v328 = any(&v326);
												if v328 {
													v330 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v326, a2, a3, v221);
													v331 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v326, a2, a3, v221);
													v332 = lda_u64(a3, v326);
													v334 = lda_u32(add64(a3, splat64(24u64 as u64)), v326);
													v339 = lda_u32(add64(v332, mul64(cat_w(add_r(v334, v331), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v326);
													v340 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v326, a0, v339);
													v341 = bsl_w(v326, v340, v116);
													v343 = lda_u32(add64(v341, splat64(344u64 as u64)), v326);
													v344 = bsl_r(v326, v343, v117);
													v346 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v326, a0, a3, v330, v290, sub_r(v344, splat(1u32 as u32)));
													v347 = bsl_w(v326, v346, v118);
													(v350, v351, v352) = (v347, v341, v344);
													break 'b42;
												} else {
													(v350, v351, v352) = (v118, v116, v117);
													break 'b42;
												}
											}
											'b47: {
												v353 = any(&v327);
												if v353 {
													'b48: {
														v356 = cne_r(v310, splat(4294967295u32 as u32));
														v357 = and_r(v327, v356);
														v358 = bic_r(v327, v356);
														v359 = any(&v357);
														if v359 {
															v374 = lda_u64(a3, v357);
															v376 = lda_u32(add64(a3, splat64(24u64 as u64)), v357);
															v381 = lda_u32(add64(v374, mul64(cat_w(add_r(v376, v310), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v357);
															v382 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v357, a0, v381);
															v383 = bsl_w(v357, v382, v119);
															v385 = lda_u32(add64(v383, splat64(344u64 as u64)), v357);
															v386 = bsl_r(v357, v385, v120);
															v388 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v357, v383, v290, sub_r(v386, splat(1u32 as u32)));
															v389 = bsl_w(v357, v388, v350);
															(v392, v393, v394) = (v389, v383, v386);
															break 'b48;
														} else {
															(v392, v393, v394) = (v350, v119, v120);
															break 'b48;
														}
													}
													v395 = any(&v358);
													if v395 {
														v397 = lda_u32(v293, v358);
														v400 = bsl_r(v358, and_r(R(core::array::from_fn(|r| vshlq_u32(v397.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v121);
														v401 = lda_u32(v59, v358);
														v402 = bsl_r(v358, v401, v122);
														v407 = bsl_r(v358, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v402, a5), splat(2u32 as u32)))), v123);
														v410 = lda_u32(add64(a4, cat_w(v407, R([vdupq_n_u32(0); 1]))), v358);
														v412 = i8bfc66b2e1f28cd0(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v358, v79, v221, v400, v410);
														v419 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v221), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v358);
														v420 = bsl_r(v358, v419, v124);
														v422 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v358, a0, v412, v290, sub_r(v420, splat(1u32 as u32)));
														v423 = bsl_w(v358, v422, v392);
														(v362, v363, v364, v365, v366, v367, v368) = (v423, v393, v394, v400, v402, v407, v420);
														break 'b47;
													} else {
														(v362, v363, v364, v365, v366, v367, v368) = (v392, v393, v394, v121, v122, v123, v124);
														break 'b47;
													}
												} else {
													(v362, v363, v364, v365, v366, v367, v368) = (v350, v119, v120, v121, v122, v123, v124);
													break 'b47;
												}
											}
											v370 = lt64s(v125, v362);
											v371 = and_r(v275, v370);
											v372 = bsl_w(v371, v362, v125);
											(v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185) = (v157, v198, v210, v220, v241, v269, v270, v279, v282, v287, v297, v310, v351, v352, v362, v363, v364, v365, v366, v367, v368, v372);
											break 'b17;
										} else {
											(v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185) = (v157, v198, v210, v220, v241, v269, v270, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125);
											break 'b17;
										}
									} else {
										(v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185) = (v157, v198, v210, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125);
										break 'b17;
									}
								} else {
									(v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185) = (v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125);
									break 'b17;
								}
							}
							if v150 {
								v427 = bsl_r(v149, add_r(v100, splat(1u32 as u32)), v100);
								(v99, v100, v101, v102, v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125) = (v149, v427, v141, v145, v148, v164, v165, v166, v167, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185);
								continue 'l7;
							} else {
								v128 = v185;
								break 'b12;
							}
						} else {
							v128 = v125;
							break 'b12;
						}
					} else {
						v128 = v125;
						break 'b12;
					}
				}
				v129 = add64(v128, splat64((1i64 as i64) as u64));
				v87 = v129;
				break 'b5;
			}
		} else {
			v85 = iefe740a31a6ee4cb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v33, v37, v42, v47, v52, a5);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a50c5fd025b5535(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v23: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i365b76884b355c70(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9a88bce65e9e1bb1(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

