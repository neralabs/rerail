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
pub(super) unsafe fn i57782528c286a075(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v330: R<2>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v375: R<1>;
	let mut v377: u32;
	let mut v381: R<1>;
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
					v174 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
					v175 = ie1311c0603058baf(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162, v164);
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
							v209 = ia26dbc0acc7a063e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v205, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v175, v162, v164);
							v210 = add_r(v173, splat(8u32 as u32));
							v213 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v205, v210), 1);
							v214 = i288bbe99bcceeb70(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v205, splat64(v68 as u64), splat64(v138 as u64), splat64(v144 as u64), v209, v213, v174);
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
							v289 = i348bbf6b7dbc10ae(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v285, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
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
							v299 = i348bbf6b7dbc10ae(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v296, splat64(v129 as u64), splat64(v138 as u64), splat64(v141 as u64), v96, v162);
							v300 = and_r(v175, splat(2147483647u32 as u32));
							v301 = ia26dbc0acc7a063e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v296, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v300, v162, v164);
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
									v325 = ia26dbc0acc7a063e(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v321, splat64(v68 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), v176, splat64(v141 as u64), splat64(v144 as u64), v96, v173, v175, v162, v164);
									v326 = add_r(v173, splat(8u32 as u32));
									v329 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v321, v326), 1);
									v330 = fla(cx.fp as u64 + 28160, 176);
									cpy(at((cx.fp as u64 + 28160), iota(0), 176), [(v68 as u64); 16], &v321, 176);
									v332 = mul_r(splat(8u32 as u32), v299);
									v335 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v332, splat(2u32 as u32))));
									v337 = add64(splat64(v138 as u64), cat_w(v335, R([vdupq_n_u32(0); 1])));
									v338 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v321, v335), 1);
									v339 = iea19cbff11a7a983(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v321, v330, splat64(v144 as u64), v325, v329, v338);
									v343 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v325), splat(2u32 as u32))));
									v346 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v321, v343), 1);
									v348 = cat_w(sub_r(splat(4294967295u32 as u32), v346), R([vdupq_n_u32(0); 1]));
									v349 = ceq_r(v339, splat(4294967295u32 as u32));
									v350 = v349;
									v351 = bic_r(v321, v350);
									v352 = any(&v351);
									if v352 {
										v361 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v351, v335), 1);
										v364 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v332, splat(1u32 as u32))));
										v367 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v351, v364), 1);
										v369 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v351, v68, v361, v339, sub_r(v367, splat(1u32 as u32)));
										v371 = bsl_r(v351, lt64s(v369, v348), v349);
										v374 = v371;
										break 'b38;
									} else {
										v374 = v349;
										break 'b38;
									}
								}
								v375 = bsl_r(v321, v374, splat(if false { u32::MAX } else { 0 }));
								v355 = v375;
								break 'b37;
							} else {
								v355 = splat(if false { u32::MAX } else { 0 });
								break 'b37;
							}
						}
						v357 = orr_r(v302, v355);
						v358 = and_r(v296, v357);
						v359 = any(&v358);
						if v359 {
							v377 = (((v145 as u64)) as *const u32).read_unaligned();
							v381 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v377 as u32), v96), splat(3u32 as u32))));
							{ let i = words1(v381); stj_u32(v358, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57caa57c11580bd9(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = i0130cf6b9bd99b69(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i5f2a2c461f4c00d0(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `part_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5805bf42b1cc3fdb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v27: R<2>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v12 = (((a1 as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v11.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v16 == 4294967295u32)) {
			v27 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			v21 = add_r(splat(v14 as u32), mul_r(splat(4u32 as u32), a2));
			v24 = ld_u32((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = i91f9c6671755c059(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v24, v16);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i581a66a502f2753c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v12: i64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v23: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v84: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i64;
	(v15, v16, v17, v18) = (v2, splat(0u32 as u32), v7, splat64(v12 as u64));
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = cat_w(v16, R([vdupq_n_u32(0); 1]));
				v29 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
				v31 = lt64(v27, splat64(v29 as u64));
				v32 = and_r(v15, v31);
				v33 = any(&v32);
				if v33 {
					'b11: {
						v36 = a0.wrapping_add(1360u64);
						v39 = add64(splat64(v36 as u64), mul64(cat_w(v16, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
						v41 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v32, v16), 16);
						v43 = ne64(v41, a1);
						v44 = and_r(v32, v43);
						v45 = bic_r(v32, v44);
						v46 = bic_r(v45, v17);
						v47 = any(&v46);
						if v47 {
							v50 = add64(v39, splat64(8u64 as u64));
							v51 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v46, v16), 16);
							v53 = ge64s(splat64((0i64 as i64) as u64), v51);
							v54 = and_r(v46, v53);
							v56 = bsl_w(v54, splat64((((-1i64 as i32) as i64)) as u64), v18);
							v57 = orr_r(v17, v54);
							v58 = bic_r(v46, v44);
							v59 = bic_r(v58, v57);
							v60 = any(&v59);
							if v60 {
								v68 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v71 = lt64s(splat64((0i64 as i64) as u64), sub64(v68, splat64(a2 as u64)));
								v72 = and_r(v59, v71);
								v73 = bic_r(v59, v71);
								v74 = ld_u64(base_on(&v72, 0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)), ix_on(v72, v16), 16);
								{ let i = words1(v16); stj_u64(v59, bsl_w(v73, splat64((0i64 as i64) as u64), sub64(v74, splat64(a2 as u64))), |j| ((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
								v78 = ld_u64((0u64.wrapping_add((v36 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v59, v16), 16);
								v79 = bsl_w(v59, v78, v56);
								v80 = orr_r(v57, v59);
								(v63, v64) = (v80, v79);
								break 'b11;
							} else {
								(v63, v64) = (v57, v56);
								break 'b11;
							}
						} else {
							(v63, v64) = (v17, v18);
							break 'b11;
						}
					}
					v65 = bic_r(v32, v63);
					v66 = any(&v65);
					if v66 {
						v84 = bsl_r(v65, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18) = (v65, v84, v63, v64);
						continue 'l1;
					} else {
						(v21, v22) = (v63, v64);
						break 'b6;
					}
				} else {
					(v21, v22) = (v17, v18);
					break 'b6;
				}
			} else {
				(v21, v22) = (v17, v18);
				break 'b6;
			}
		}
		v23 = bic_r(v2, v21);
		return bsl_w(v23, splat64((((-1i64 as i32) as i64)) as u64), v22);
	}
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i582c36c88afd5909(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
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
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v46 = ife04cf96c9b55ad2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v60 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = ic45509d417e7e06d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5832002e8d9b732d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v138: R<1>;
	'b5: {
		v5 = k;
		v17 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v20 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(44u32 as u32));
		v21 = and_r(v5, v20);
		v22 = bic_r(v5, v21);
		v23 = any(&v22);
		if v23 {
			v25 = fla(cx.fp as u64 + 768, 24);
			v26 = fla(cx.fp as u64 + 1536, 24);
			i840fc2dd7384d439(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, a0, a1);
			v28 = fla(cx.fp as u64 + 5632, 24);
			cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5632), iota(0), 24), &v22, 24);
			cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v22, 24);
			v31 = fla(cx.fp as u64 + 776, 24);
			v32 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			v33 = fla(cx.fp as u64 + 780, 24);
			v34 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v35 = clt_r(v32, v34);
			v36 = v35;
			v37 = and_r(v22, v36);
			v38 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v39 = cat_w(v32, R([vdupq_n_u32(0); 1]));
			v41 = lda_u8(add64(v38, v39), v37);
			v44 = and_r(v35, ceq_r(v41, splat((45i64 as i32) as u32)));
			v45 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v46 = clt_r(v32, v45);
			v47 = v46;
			v48 = and_r(v22, v47);
			v49 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v51 = lda_u8(add64(v49, v39), v48);
			v53 = ceq_r(v51, splat((45i64 as i32) as u32));
			v54 = v53;
			v55 = bic_r(v48, v54);
			v56 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			v58 = lda_u8(add64(v56, v39), v55);
			v63 = and_r(v46, orr_r(v53, ceq_r(v58, splat((43i64 as i32) as u32))));
			v64 = and_r(v22, v63);
			v66 = bsl_r(v64, add_r(v32, splat(1u32 as u32)), v32);
			v67 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			v69 = ceq_r(v66, v67);
			v70 = and_r(v22, v69);
			v71 = orr_r(v21, v70);
			v72 = bic_r(v22, v71);
			v73 = any(&v72);
			if v73 {
				v78 = v44;
				v79 = bic_r(v72, v78);
				v80 = bsl_w(v79, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v83, v84, v85, v86, v87) = (v72, v66, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v71);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v96 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
							v98 = clt_r(v84, v96);
							v99 = and_r(v83, v98);
							v100 = any(&v99);
							if v100 {
								v103 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
								v106 = lda_u8(add64(v103, cat_w(v84, R([vdupq_n_u32(0); 1]))), v99);
								v108 = sub_r(v106, splat(48u32 as u32));
								v109 = cgt_r(v108, splat(9u32 as u32));
								v110 = v109;
								v111 = bic_r(v99, v110);
								v112 = cat_w(v108, R([vdupq_n_u32(0); 1]));
								v113 = sub64(v80, v112);
								v117 = orr_r(v109, lt64(({ let w0 = l64(v113); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v85));
								v118 = and_r(v99, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v86);
								v120 = orr_r(v87, v118);
								v121 = bic_r(v99, v120);
								v124 = bsl_w(v121, add64(mul64(v85, splat64(10u64 as u64)), v112), v85);
								v125 = any(&v121);
								if v125 {
									v129 = bsl_r(v121, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84, v85, v86, v87) = (v121, v129, v124, v119, v120);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v120, v124, v119);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v87, v85, v86);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v87, v85, v86);
							break 'b11;
						}
					}
					v93 = bic_r(v72, v90);
					v94 = any(&v93);
					if v94 {
						v132 = bic_r(v93, v78);
						v134 = sub64(splat64(0u64 as u64), v91);
						(((a2 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v132, v91, v134))[last(&v93)] as i64));
						v138 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v92);
						v76 = v138;
						break 'b5;
					} else {
						v76 = v92;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v76 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v76;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58334b9aa38e66b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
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
	let mut v130: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v153: u32;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v194: u32;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: R<1>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v266: u64;
	let mut v267: u32;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v296: u32;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v311: bool;
	let mut v328: R<1>;
	let mut v313: u32;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v324: R<1>;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64 + 7936);
	v63 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64 + 41984);
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	{ let f = [(v63 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v62 as u64) as *mut u8, 176); }
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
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
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v130 = (((v123.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v131 = 4u32.wrapping_add(v130);
			v132 = (((v79 as u64)) as *const u32).read_unaligned();
			(v135, v136, v137, v138, v139) = (v109, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v140 = any(&v135);
					if v140 {
						v147 = clt_r(v136, splat(v128 as u32));
						v148 = and_r(v135, v147);
						v149 = any(&v148);
						if v149 {
							'b21: {
								v153 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v157 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v153 as u32), v136), splat(3u32 as u32))));
								v160 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v157), 1);
								v163 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
								v164 = and_r(v148, v163);
								v165 = bic_r(v148, v164);
								v166 = bic_r(v165, v108);
								v167 = any(&v166);
								if v167 {
									v170 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v166, splat64(v123 as u64), splat64(v126 as u64), v136, v132);
									v171 = v170;
									v172 = and_r(v166, v171);
									v173 = bic_r(v166, v171);
									v174 = and_r(v160, splat(268435455u32 as u32));
									v176 = bsl_r(v172, add_r(v137, v174), v137);
									v178 = bsl_r(v173, add_r(v138, v174), v138);
									v180 = bsl_r(v173, add_r(v139, splat(1u32 as u32)), v139);
									(v183, v184, v185) = (v176, v178, v180);
									break 'b21;
								} else {
									(v183, v184, v185) = (v137, v138, v139);
									break 'b21;
								}
							}
							v186 = bic_r(v148, v108);
							v187 = any(&v186);
							if v187 {
								v190 = bsl_r(v186, add_r(v136, splat(1u32 as u32)), v136);
								(v135, v136, v137, v138, v139) = (v186, v190, v183, v184, v185);
								continue 'l11;
							} else {
								(v142, v143, v144) = (v184, v183, v185);
								break 'b16;
							}
						} else {
							(v142, v143, v144) = (v138, v137, v139);
							break 'b16;
						}
					} else {
						(v142, v143, v144) = (v138, v137, v139);
						break 'b16;
					}
				}
				if v110 {
					'b26: {
						v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v194 != 0u32)) {
							v205 = 0u32;
							break 'b26;
						} else {
							v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v201 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v200);
							v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v205 = v203;
							break 'b26;
						}
					}
					v206 = v76.wrapping_add(28u64);
					v207 = (((v206 as u64)) as *const u32).read_unaligned();
					v208 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v62, v207);
					v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v211 = 4u32.wrapping_mul(v131);
					v216 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v109, v87, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v142))), R([vdupq_n_u32(0); 1])));
					v218 = ceq_r(v216, R([vdupq_n_u32(0); 1]));
					v219 = and_r(v109, v218);
					v220 = orr_r(v108, v219);
					v221 = bic_r(v109, v220);
					v222 = any(&v221);
					if v222 {
						v228 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v221, v87, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v143))), R([vdupq_n_u32(0); 1])));
						v230 = ceq_r(v228, R([vdupq_n_u32(0); 1]));
						v231 = and_r(v221, v230);
						v232 = orr_r(v220, v231);
						v233 = bic_r(v221, v232);
						v234 = any(&v233);
						if v234 {
							v238 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v238);
							iadddae4e973ba0e6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v123, v126, v239, v128, v132, 1u32);
							v242 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v242);
							v244 = (((v206 as u64)) as *const u32).read_unaligned();
							v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v244);
							v247 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v248 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v62, v247);
							(v251, v252, v253, v254) = (v233, splat(0u32 as u32), splat(v210 as u32), splat(v205 as u32));
							'l31: loop {
								'b36: {
									v255 = any(&v251);
									if v255 {
										v261 = clt_r(v252, splat(v128 as u32));
										v262 = and_r(v251, v261);
										v263 = any(&v262);
										if v263 {
											'b43: {
												v266 = v126.wrapping_add(324u64);
												v267 = (((v266 as u64)) as *const u32).read_unaligned();
												v271 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v267 as u32), v252), splat(3u32 as u32))));
												v274 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v262, v271), 1);
												v277 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v274.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(1u32 as u32));
												v278 = and_r(v262, v277);
												v279 = bic_r(v262, v278);
												v280 = bic_r(v279, v232);
												v281 = any(&v280);
												if v281 {
													'b44: {
														v284 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v280, splat64(v123 as u64), splat64(v126 as u64), v252, v132);
														v285 = v284;
														v286 = and_r(v280, v285);
														v287 = bic_r(v280, v285);
														v288 = any(&v286);
														if v288 {
															v296 = (((v266 as u64)) as *const u32).read_unaligned();
															v300 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v296 as u32), v252), splat(3u32 as u32))));
															v302 = add64(splat64(v126 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v300); stj_u32(v286, orr_r(splat(268435456u32 as u32), v253), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v307 = bsl_r(v286, add_r(v253, and_r(v274, splat(268435455u32 as u32))), v253);
															v310 = v307;
															break 'b44;
														} else {
															v310 = v253;
															break 'b44;
														}
													}
													v311 = any(&v287);
													if v311 {
														v313 = (((v266 as u64)) as *const u32).read_unaligned();
														v317 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v313 as u32), v252), splat(3u32 as u32))));
														v319 = add64(splat64(v126 as u64), cat_w(v317, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v317); stj_u32(v287, orr_r(splat(268435456u32 as u32), v254), |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v324 = bsl_r(v287, add_r(v254, and_r(v274, splat(268435455u32 as u32))), v254);
														(v291, v292) = (v310, v324);
														break 'b43;
													} else {
														(v291, v292) = (v310, v254);
														break 'b43;
													}
												} else {
													(v291, v292) = (v253, v254);
													break 'b43;
												}
											}
											v293 = bic_r(v262, v232);
											v294 = any(&v293);
											if v294 {
												v328 = bsl_r(v293, add_r(v252, splat(1u32 as u32)), v252);
												(v251, v252, v253, v254) = (v293, v328, v291, v292);
												continue 'l31;
											} else {
												(v257, v258) = (v292, v291);
												break 'b36;
											}
										} else {
											(v257, v258) = (v254, v253);
											break 'b36;
										}
									} else {
										(v257, v258) = (v254, v253);
										break 'b36;
									}
								}
								if v234 {
									(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v233)] as u32));
									(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v258)[last(&v233)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v131);
									v339 = v248.wrapping_add(336u64);
									v340 = cat_w(v144, R([vdupq_n_u32(0); 1]));
									v341 = (((v339 as u64)) as *const u64).read_unaligned();
									(((v339 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v341 as u64), v340))[last(&v233)] as u64));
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
			}
		} else {
			return ;
		}
	}
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i586eeec62f298379(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v88: R<1>;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
	(v20, v21) = (v0, splat(0u32 as u32));
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(v21, v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = mul_r(splat(5u32 as u32), v21);
					v34 = add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(0u32 as u32))));
					v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v26, v34), 1);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v47 = add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(1u32 as u32))));
						v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v41, v47), 1);
						v53 = add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(2u32 as u32))));
						v56 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v41, v53), 1);
						v59 = add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(3u32 as u32))));
						v62 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v41, v59), 1);
						v63 = i8e364a0a524962eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v41, splat64(a3 as u64), a4, a2, v50);
						v68 = add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v70 = add64(splat64(a0 as u64), cat_w(v68, R([vdupq_n_u32(0); 1])));
						v72 = { let a = at(0u64.wrapping_add((a0 as u64)), v68, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v41); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v75 = add_r(v30, mul_r(splat(4u32 as u32), add_r(v31, splat(4u32 as u32))));
						v78 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v41, v75), 1);
						v80 = add_r(v78, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v80); stj_u32(v41, v72, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v88 = bsl_r(v26, add_r(v21, splat(1u32 as u32)), v21);
					(v20, v21) = (v26, v88);
					continue 'l1;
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

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i587d812feee64ea5(cx: Cx, k: R<1>, a0: R<1>, a1: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v10: R<1>;
	let mut v12: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: R<1>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v92: R<1>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	'b3: {
		v6 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = clt_r(a0, splat(128u32 as u32));
		v24 = and_r(v6, v23);
		v25 = any(&v24);
		if v25 {
			(((a1 as u64)) as *mut u32).write_unaligned((words1(a0)[last(&v24)] as u32));
			(v30, v31) = (v24, 1u32);
			break 'b3;
		} else {
			(v30, v31) = (v10, v12);
			break 'b3;
		}
	}
	'b8: {
		v32 = bic_r(v6, v30);
		v33 = any(&v32);
		if v33 {
			'b9: {
				v36 = clt_r(a0, splat(2048u32 as u32));
				v37 = and_r(v32, v36);
				v38 = any(&v37);
				if v38 {
					v44 = orr_r(splat(192u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v44, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))))[last(&v37)] as u32));
					v50 = bsl_r(v37, splat(2u32 as u32), splat(v31 as u32));
					v51 = orr_r(v30, v37);
					(v54, v55) = (v51, v50);
					break 'b9;
				} else {
					(v54, v55) = (v30, splat(v31 as u32));
					break 'b9;
				}
			}
			v56 = bic_r(v32, v54);
			v57 = any(&v56);
			if v57 {
				'b14: {
					v60 = clt_r(a0, splat(65536u32 as u32));
					v61 = and_r(v56, v60);
					v62 = any(&v61);
					if v62 {
						v66 = orr_r(splat(224u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
						v71 = orr_r(v66, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
						(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v71, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))))[last(&v61)] as u32));
						v77 = bsl_r(v61, splat(3u32 as u32), v55);
						v78 = orr_r(v54, v61);
						(v81, v82) = (v78, v77);
						break 'b14;
					} else {
						(v81, v82) = (v54, v55);
						break 'b14;
					}
				}
				v83 = bic_r(v56, v81);
				v84 = any(&v83);
				if v84 {
					v87 = orr_r(splat(240u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((18u32 as u32) % 32) as i32))))));
					v92 = orr_r(v87, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
					v97 = orr_r(v92, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(a0.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(63u32 as u32))).0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
					(((a1 as u64)) as *mut u32).write_unaligned((words1(orr_r(v97, R(core::array::from_fn(|r| vshlq_u32(orr_r(splat(128u32 as u32), and_r(a0, splat(63u32 as u32))).0[r], vdupq_n_s32((((24u32 as u32) % 32) as i32)))))))[last(&v83)] as u32));
					v103 = bsl_r(v83, splat(4u32 as u32), v82);
					v41 = v103;
					break 'b8;
				} else {
					v41 = v82;
					break 'b8;
				}
			} else {
				v41 = v55;
				break 'b8;
			}
		} else {
			v41 = splat(v31 as u32);
			break 'b8;
		}
	}
	return v41;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58a5f04c3ae33bd9(cx: Cx) {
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
	if2e030e174bfd547(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_encruns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58a9fbc6a537edbe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = ibae25e6b9f8b290c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i58ab2e9d8d167b8d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v47: R<1>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v168: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v170: R<1>;
	let mut v186: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v204: R<1>;
	let mut v208: R<1>;
	'b5: {
		v7 = k;
		v21 = (l64(a0)[first(&v7)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = ceq_r(a2, splat(0u32 as u32));
			v29 = and_r(v7, v28);
			v30 = bic_r(v7, v29);
			v31 = any(&v30);
			if v31 {
				v38 = lda_u32(add64(a0, splat64(56u64 as u64)), v30);
				v39 = cle_r(a2, v38);
				(v42, v43, v44) = (v30, splat(0u32 as u32), v39);
				'l6: loop {
					'b11: {
						v45 = any(&v42);
						if v45 {
							v57 = and_r(clt_r(v43, a2), v44);
							v58 = and_r(v42, v57);
							v59 = any(&v58);
							if v59 {
								v63 = lda_u64(add64(a0, splat64(24u64 as u64)), v58);
								v66 = lda_u8(add64(v63, cat_w(v43, R([vdupq_n_u32(0); 1]))), v58);
								v67 = v66;
								v74 = bsl_r(v58, ceq_r(v67, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v44);
								v75 = bic_r(v58, v29);
								v76 = any(&v75);
								if v76 {
									v80 = bsl_r(v75, add_r(v43, splat(1u32 as u32)), v43);
									(v42, v43, v44) = (v75, v80, v74);
									continue 'l6;
								} else {
									v47 = v74;
									break 'b11;
								}
							} else {
								v47 = v44;
								break 'b11;
							}
						} else {
							v47 = v44;
							break 'b11;
						}
					}
					v48 = v47;
					v49 = and_r(v30, v48);
					v50 = bsl_r(v49, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v51 = orr_r(v29, v49);
					v52 = bic_r(v30, v51);
					v53 = any(&v52);
					if v53 {
						'b18: {
							v83 = ceq_r(a2, splat(1u32 as u32));
							v84 = v83;
							v85 = and_r(v52, v84);
							v86 = add64(a0, splat64(32u64 as u64));
							v87 = lda_u64(v86, v85);
							v89 = and_r(v83, ne64(v87, splat64(0u64 as u64)));
							v90 = v89;
							v91 = and_r(v52, v90);
							v93 = lda_u32(add64(a0, splat64(40u64 as u64)), v91);
							v95 = and_r(v89, cne_r(v93, splat(2u32 as u32)));
							v96 = v95;
							v97 = and_r(v52, v96);
							v98 = any(&v97);
							if v98 {
								v101 = lda_u64(v86, v97);
								v104 = ia90afb1970d08ac2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v97, v101, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
								v106 = bsl_r(v97, ne64(v104, splat64(0u64 as u64)), v95);
								v109 = v106;
								break 'b18;
							} else {
								v109 = v95;
								break 'b18;
							}
						}
						v110 = v109;
						v111 = and_r(v52, v110);
						v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v50);
						v113 = orr_r(v51, v111);
						v114 = bic_r(v52, v113);
						v115 = any(&v114);
						if v115 {
							v118 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v114), R([vdupq_n_u32(0); 1]));
							v119 = v118;
							v120 = bic_r(v114, v119);
							v121 = lda_u64(a0, v120);
							v123 = lda_u32(add64(v121, splat64(36u64 as u64)), v120);
							v124 = bsl_r(v120, v123, splat(0u32 as u32));
							(v127, v128, v129, v130) = (v114, splat(0u32 as u32), v113, v112);
							'l21: loop {
								'b26: {
									v131 = any(&v127);
									if v131 {
										v139 = clt_r(v128, v124);
										v140 = and_r(v127, v139);
										v141 = any(&v140);
										if v141 {
											v144 = (words1(v128)[first(&v140)] as u32);
											v145 = i7bef509ecefe9894(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v140, a0, v144);
											v147 = lda_u32(add64(v145, splat64(0u64 as u64)), v140);
											v149 = lda_u32(add64(v145, splat64(4u64 as u64)), v140);
											v150 = ceq_r(v149, splat(2u32 as u32));
											v153 = orr_r(v150, ceq_r(v149, splat(3u32 as u32)));
											v154 = bic_r(v140, v153);
											v156 = and_r(cge_r(v147, a2), splat(1));
											v157 = ceq_r(v149, splat(0u32 as u32));
											v162 = cne_r(bsl_r(v154, and_r(and_r(v157, ceq_r(v147, a2)), splat(1)), v156), R([vdupq_n_u32(0); 1]));
											(v165, v166, v167) = (v140, splat(0u32 as u32), v162);
											'l27: loop {
												'b32: {
													v168 = any(&v165);
													if v168 {
														v181 = and_r(clt_r(v166, a2), v167);
														v182 = and_r(v165, v181);
														v183 = any(&v182);
														if v183 {
															v186 = add64(v145, splat64(8u64 as u64));
															v190 = lda_u16(add64(v186, cat_w(mul_r(splat(2u32 as u32), v166), R([vdupq_n_u32(0); 1]))), v182);
															v191 = v190;
															v198 = bsl_r(v182, ceq_r(v191, and_r((lo::<1, 2>(shrv64(a1, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v166), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v167);
															v199 = bic_r(v182, v129);
															v200 = any(&v199);
															if v200 {
																v204 = bsl_r(v199, add_r(v166, splat(1u32 as u32)), v166);
																(v165, v166, v167) = (v199, v204, v198);
																continue 'l27;
															} else {
																v170 = v198;
																break 'b32;
															}
														} else {
															v170 = v167;
															break 'b32;
														}
													} else {
														v170 = v167;
														break 'b32;
													}
												}
												v171 = bic_r(v140, v129);
												v172 = v170;
												v173 = and_r(v171, v172);
												v174 = bsl_r(v173, splat(if true { u32::MAX } else { 0 }), v130);
												v175 = orr_r(v129, v173);
												v176 = bic_r(v140, v175);
												v177 = any(&v176);
												if v177 {
													v208 = bsl_r(v176, add_r(v128, splat(1u32 as u32)), v128);
													(v127, v128, v129, v130) = (v176, v208, v175, v174);
													continue 'l21;
												} else {
													(v133, v134) = (v175, v174);
													break 'b26;
												}
											}
										} else {
											(v133, v134) = (v129, v130);
											break 'b26;
										}
									} else {
										(v133, v134) = (v129, v130);
										break 'b26;
									}
								}
								v135 = bic_r(v114, v133);
								v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v134);
								v35 = v136;
								break 'b5;
							}
						} else {
							v35 = v112;
							break 'b5;
						}
					} else {
						v35 = v50;
						break 'b5;
					}
				}
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = ibf53ddb57a0775c5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v21, a1, a2);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i590031ac878b818f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			(v20, v21, v22) = (v1, splat(0u32 as u32), v14);
			'l3: loop {
				v23 = any(&v20);
				if v23 {
					v26 = clt_r(v21, v22);
					v27 = and_r(v20, v26);
					v28 = any(&v27);
					if v28 {
						v32 = R(core::array::from_fn(|r| vshlq_u32(add_r(v21, v22).0[r], vdupq_n_s32(-1))));
						v33 = i048483d76f590b06(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v27, a0, v32);
						v35 = lt64s(v33, a1);
						v36 = and_r(v27, v35);
						v37 = bic_r(v27, v35);
						v39 = bsl_r(v36, add_r(v32, splat(1u32 as u32)), v21);
						v40 = bsl_r(v37, v32, v22);
						(v20, v21, v22) = (v27, v39, v40);
						continue 'l3;
					} else {
						v18 = v21;
						break 'b4;
					}
				} else {
					v18 = v21;
					break 'b4;
				}
			}
		} else {
			v16 = i848ba21cdbd3d76e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v18 = v16;
			break 'b4;
		}
	}
	return v18;
}

/// `k0_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5925f3d69e210771(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 420u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59369b50d944b5f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v66: bool;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: i64;
	let mut v100: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v91: R<1>;
	let mut v133: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v135: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v203: bool;
	let mut v160: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v232: R<1>;
	let mut v239: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v246: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v195: R<1>;
	let mut v269: R<1>;
	'b5: {
		v8 = k;
		v20 = (l64(a0)[first(&v8)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v8, v22);
		v24 = (l64(a1)[first(&v8)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v8, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v31 = add64(a1, splat64(48u64 as u64));
			v32 = lda_u32(v31, v8);
			v33 = add64(a1, splat64(44u64 as u64));
			v34 = lda_u32(v33, v8);
			v36 = ceq_r(v32, v34);
			v37 = and_r(v8, v36);
			v38 = bic_r(v8, v37);
			v39 = any(&v38);
			if v39 {
				'b9: {
					v45 = lda_u64(a1, v38);
					v47 = lda_u32(add64(v45, splat64(36u64 as u64)), v38);
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v38, v49);
					v51 = any(&v50);
					if v51 {
						v54 = lda_u32(v33, v50);
						(v62, v63, v64, v65) = (v50, v54, splat(4294967295u32 as u32), v37);
						'l8: loop {
							'b16: {
								v66 = any(&v62);
								if v66 {
									v74 = lda_u32(v31, v62);
									v76 = clt_r(v63, v74);
									v77 = and_r(v62, v76);
									v78 = any(&v77);
									if v78 {
										v81 = i33a776a59f717fe2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v77, a0, a1, v63, a2);
										v82 = v81;
										v83 = and_r(v77, v82);
										v84 = bsl_r(v83, v63, v64);
										v85 = orr_r(v65, v83);
										v86 = bic_r(v77, v85);
										v87 = any(&v86);
										if v87 {
											v91 = bsl_r(v86, add_r(v63, splat(1u32 as u32)), v63);
											(v62, v63, v64, v65) = (v86, v91, v84, v85);
											continue 'l8;
										} else {
											(v68, v69) = (v85, v84);
											break 'b16;
										}
									} else {
										(v68, v69) = (v65, v64);
										break 'b16;
									}
								} else {
									(v68, v69) = (v65, v64);
									break 'b16;
								}
							}
							v70 = bic_r(v50, v68);
							v71 = bsl_r(v70, splat(4294967295u32 as u32), v69);
							v72 = orr_r(v68, v70);
							(v57, v58) = (v72, v71);
							break 'b9;
						}
					} else {
						(v57, v58) = (v37, splat(4294967295u32 as u32));
						break 'b9;
					}
				}
				v59 = bic_r(v38, v57);
				v60 = any(&v59);
				if v60 {
					'b22: {
						v94 = lda_u64(a1, v59);
						v95 = lda_u64(a1, v59);
						v98 = (((112u32 & ((!7u32)))) as i64);
						v100 = lda_u32(add64(v95, splat64(112u64 as u64)), v59);
						v106 = add64(v94, cat_w((lo::<1, 2>(add64(splat64(v98 as u64), mul64(sx64(v100), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
						v108 = lda_u32(add64(v106, splat64(0u64 as u64)), v59);
						v110 = lda_u32(add64(v106, splat64(4u64 as u64)), v59);
						v112 = cne_r(v110, splat(0u32 as u32));
						v113 = and_r(v59, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u16(add64(v106, splat64(8u64 as u64)), v113);
							v119 = v118;
							v120 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v113, a0, a2, v119);
							v121 = lda_u32(v33, v113);
							v122 = lda_u32(v31, v113);
							(v130, v131, v132) = (v113, v121, v122);
							'l21: loop {
								'b29: {
									v133 = any(&v130);
									if v133 {
										v138 = clt_r(v131, v132);
										v139 = and_r(v130, v138);
										v140 = any(&v139);
										if v140 {
											v144 = R(core::array::from_fn(|r| vshlq_u32(add_r(v131, v132).0[r], vdupq_n_s32(-1))));
											v145 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v139, a1, v144, v119);
											v147 = lt64s(v145, v120);
											v148 = and_r(v139, v147);
											v149 = bic_r(v139, v147);
											v151 = bsl_r(v148, add_r(v144, splat(1u32 as u32)), v131);
											v152 = bsl_r(v149, v144, v132);
											v153 = bic_r(v139, v57);
											(v130, v131, v132) = (v153, v151, v152);
											continue 'l21;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v135 = bic_r(v113, v57);
								(v156, v157, v158, v159) = (v135, v131, v58, v57);
								'l31: loop {
									'b41: {
										v160 = any(&v156);
										if v160 {
											'b45: {
												v168 = lda_u32(v31, v156);
												v169 = clt_r(v157, v168);
												v170 = v169;
												v171 = and_r(v156, v170);
												v172 = any(&v171);
												if v172 {
													v175 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v171, a1, v157, v119);
													v177 = bsl_r(v171, eq64(v175, v120), v169);
													v180 = v177;
													break 'b45;
												} else {
													v180 = v169;
													break 'b45;
												}
											}
											v181 = v180;
											v182 = and_r(v156, v181);
											v183 = any(&v182);
											if v183 {
												v185 = i33a776a59f717fe2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v182, a0, a1, v157, a2);
												v186 = v185;
												v187 = and_r(v182, v186);
												v188 = bsl_r(v187, v157, v158);
												v189 = orr_r(v159, v187);
												v190 = bic_r(v182, v189);
												v191 = any(&v190);
												if v191 {
													v195 = bsl_r(v190, add_r(v157, splat(1u32 as u32)), v157);
													(v156, v157, v158, v159) = (v190, v195, v188, v189);
													continue 'l31;
												} else {
													(v162, v163) = (v189, v188);
													break 'b41;
												}
											} else {
												(v162, v163) = (v159, v158);
												break 'b41;
											}
										} else {
											(v162, v163) = (v159, v158);
											break 'b41;
										}
									}
									v164 = bic_r(v135, v162);
									v165 = bsl_r(v164, splat(4294967295u32 as u32), v163);
									v166 = orr_r(v162, v164);
									(v125, v126) = (v166, v165);
									break 'b22;
								}
							}
						} else {
							(v125, v126) = (v57, v58);
							break 'b22;
						}
					}
					v127 = bic_r(v59, v125);
					v128 = any(&v127);
					if v128 {
						(v200, v201, v202) = (v127, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
						'l30: loop {
							'b38: {
								v203 = any(&v200);
								if v203 {
									v211 = clt_r(v201, v108);
									v212 = and_r(v200, v211);
									v213 = any(&v212);
									if v213 {
										v216 = lda_u64(a1, v212);
										v217 = add64(v106, splat64(8u64 as u64));
										v221 = lda_u16(add64(v217, cat_w(mul_r(splat(2u32 as u32), v201), R([vdupq_n_u32(0); 1]))), v212);
										v223 = i2c886ef15265ed74(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, a0, a2, v221);
										v225 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v212, v216, 0u32, v202, v223);
										v226 = bsl_w(v212, v225, v202);
										v227 = bic_r(v212, v125);
										v228 = any(&v227);
										if v228 {
											v232 = bsl_r(v227, add_r(v201, splat(1u32 as u32)), v201);
											(v200, v201, v202) = (v227, v232, v226);
											continue 'l30;
										} else {
											v205 = v226;
											break 'b38;
										}
									} else {
										v205 = v202;
										break 'b38;
									}
								} else {
									v205 = v202;
									break 'b38;
								}
							}
							v206 = lda_u64(a1, v127);
							v207 = i647d65eeae57c84d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v127, v206, 0u32, 0u32, v205);
							v208 = v207;
							(v235, v236, v237, v238) = (v127, splat(0u32 as u32), v126, v125);
							'l44: loop {
								'b52: {
									v239 = any(&v235);
									if v239 {
										v246 = v208;
										v249 = clt_r(v236, (lo::<1, 2>(v246)));
										v250 = and_r(v235, v249);
										v251 = any(&v250);
										if v251 {
											v254 = lda_u64(a1, v250);
											v258 = ie4b2dc1641d93749(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, v254, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v246, (32u64 as u32) % 64))), v236));
											v259 = i33a776a59f717fe2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v250, a0, a1, v258, a2);
											v260 = v259;
											v261 = and_r(v250, v260);
											v262 = bsl_r(v261, v258, v237);
											v263 = orr_r(v238, v261);
											v264 = bic_r(v250, v263);
											v265 = any(&v264);
											if v265 {
												v269 = bsl_r(v264, add_r(v236, splat(1u32 as u32)), v236);
												(v235, v236, v237, v238) = (v264, v269, v262, v263);
												continue 'l44;
											} else {
												(v241, v242) = (v263, v262);
												break 'b52;
											}
										} else {
											(v241, v242) = (v238, v237);
											break 'b52;
										}
									} else {
										(v241, v242) = (v238, v237);
										break 'b52;
									}
								}
								v243 = bic_r(v127, v241);
								v244 = bsl_r(v243, splat(4294967295u32 as u32), v242);
								v43 = v244;
								break 'b5;
							}
						}
					} else {
						v43 = v126;
						break 'b5;
					}
				} else {
					v43 = v58;
					break 'b5;
				}
			} else {
				v43 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v41 = i24c3818341b9b03f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v20, v24, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5954ec13a2d38cfe(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v36: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v37: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	'b5: {
		v4 = k;
		v12 = (l64(a0)[first(&v4)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v4, v14);
		v16 = any(&v15);
		if v16 {
			v19 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v4), R([vdupq_n_u32(0); 1]));
			v20 = v19;
			v21 = and_r(v4, v20);
			v22 = bic_r(v4, v21);
			v23 = any(&v22);
			if v23 {
				(v31, v32, v33) = (v22, splat(1u32 as u32), splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v34 = any(&v31);
						if v34 {
							v39 = add64(a0, splat64(160u64 as u64));
							v40 = lda_u32(v39, v31);
							v42 = clt_r(v40, splat(32u32 as u32));
							v43 = and_r(v31, v42);
							v44 = bic_r(v31, v42);
							v45 = lda_u32(v39, v43);
							v48 = clt_r(v32, bsl_r(v44, splat(32u32 as u32), v45));
							v49 = and_r(v31, v48);
							v50 = any(&v49);
							if v50 {
								'b14: {
									v54 = lda_u32(add64(a0, splat64(84u64 as u64)), v49);
									v55 = cat_w(v54, R([vdupq_n_u32(0); 1]));
									v56 = cat_w(v32, R([vdupq_n_u32(0); 1]));
									v60 = add64(shr64(add64(mul64(v55, v56), splat64(63u64 as u64)), 6), splat64(1u64 as u64));
									v61 = add64(a0, splat64(240u64 as u64));
									v62 = lda_u64(v61, v49);
									v64 = ge64(v60, v62);
									v65 = and_r(v49, v64);
									v66 = bic_r(v49, v65);
									v67 = bic_r(v66, v21);
									v68 = any(&v67);
									if v68 {
										v71 = lda_u64(v61, v67);
										v74 = mul64(sub64(sub64(v71, v60), splat64(1u64 as u64)), splat64(64u64 as u64));
										v75 = lda_u32(v39, v67);
										v76 = cat_w(v75, R([vdupq_n_u32(0); 1]));
										v77 = bsl_w(v67, { let w0 = l64(v74); let w1 = l64(v76); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
										v78 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v56), splat(63)));
										v80 = lt64(v78, v77);
										v81 = bic_r(v67, v80);
										v82 = bsl_w(v81, v77, v78);
										v84 = lt64(v33, v82);
										v85 = bic_r(v67, v84);
										v87 = bsl_w(v67, bsl_w(v85, v33, v82), v33);
										v90 = v87;
										break 'b14;
									} else {
										v90 = v33;
										break 'b14;
									}
								}
								v91 = bic_r(v49, v21);
								v92 = any(&v91);
								if v92 {
									v95 = bsl_r(v91, add_r(v32, splat(1u32 as u32)), v32);
									(v31, v32, v33) = (v91, v95, v90);
									continue 'l6;
								} else {
									v36 = v90;
									break 'b11;
								}
							} else {
								v36 = v33;
								break 'b11;
							}
						} else {
							v36 = v33;
							break 'b11;
						}
					}
					v37 = bsl_w(v22, v36, splat64(0u64 as u64));
					v27 = v37;
					break 'b5;
				}
			} else {
				v27 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v25 = i0165348bb16c24c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v12);
			v27 = splat64(v25 as u64);
			break 'b5;
		}
	}
	return v27;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i596d05c6f503d8cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59b03f9a10d94a9b(cx: Cx) {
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
	id85ea29e0beceedb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_atomic_add_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59c6c8d74d4a2f3d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		v4 = (l64(a0)[first(&v0)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v0, v6);
		v8 = any(&v7);
		if v8 {
			v12 = { let a = l64(add64(a0, a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 16]; let b = bits(&v0); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v16 = v12;
			break 'b3;
		} else {
			v14 = i90a43fb4cceba996(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v4, a1, a2);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i59caaf60412fd3f4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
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
								v145 = ib36b652607c40689(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a040fc981a5d854(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	v9 = lo::<1, 2>(a2);
	v11 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 1]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v28);
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a29f377c166d5b2(cx: Cx) {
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
	ic6ebfc98f5be188c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

