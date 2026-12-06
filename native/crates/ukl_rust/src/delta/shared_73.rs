//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_clear_inner`, called.
pub(super) unsafe fn if96b4d6a3135458d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v421: u32;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u32;
	let mut v431: u32;
	let mut v433: u32;
	let mut v435: u32;
	let mut v438: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(16u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(20u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(28u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v280 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(32u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v317 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(36u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v354 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(40u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			'b58: {
				v403 = clt_r(v92, splat(v401 as u32));
				v404 = and_r(v111, v403);
				v405 = any(&v404);
				if v405 {
					v407 = v78.wrapping_add(44u64);
					v408 = (((v407 as u64)) as *const u32).read_unaligned();
					v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
					v410 = (((v407 as u64)) as *const u32).read_unaligned();
					v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
					v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b58;
				} else {
					break 'b58;
				}
			}
			'b61: {
				v421 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v421.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
					v427 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v428 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v427);
					v430 = (((v428.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v431 = 320u32.wrapping_add(v430);
					v433 = (((v428.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v435 = v431.wrapping_sub(v433).checked_div(4u32).unwrap_or(0);
					v438 = v435;
					break 'b61;
				} else {
					v438 = 0u32;
					break 'b61;
				}
			}
			v440 = clt_r(v92, splat(v438 as u32));
			v441 = and_r(v111, v440);
			v442 = any(&v441);
			if v442 {
				v444 = v78.wrapping_add(48u64);
				v445 = (((v444 as u64)) as *const u32).read_unaligned();
				v446 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v445);
				v447 = (((v444 as u64)) as *const u32).read_unaligned();
				v448 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v447);
				v450 = (((v448.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v452 = add_r(splat(v450 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v452); stj_u32(v441, splat(0u32 as u32), |j| ((0u64.wrapping_add((v446 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encruns_items_n`, called.
pub(super) unsafe fn if9716d4f48acceec(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		iaa1062a0ffeed513(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i7c4f28e1d926af4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v47 > 1u32)) {
					v61 = v47;
					break 'b6;
				} else {
					v61 = 1u32;
					break 'b6;
				}
			}
			v62 = v45.wrapping_mul(v61);
			v57 = v62;
			break 'b3;
		}
	}
	return v57;
}

/// `rel_create`, called.
pub(super) unsafe fn if9d36e97d35f37e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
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
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i5ca2c321ebeda21d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `po_waits_on`, called.
pub(super) unsafe fn ifa024d1b1a53fa5d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: bool, a5: R<2>, a6: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v30: R<2>;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v105: R<4>;
	let mut v109: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v156: u32;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v20 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v13, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = lda_u32(add64(a1, splat64(52u64 as u64)), v22);
				v36 = clt_r(splat(v23 as u32), v34);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ceq_r(splat(v23 as u32), a2);
						v42 = v41;
						v43 = bic_r(v37, v42);
						if a4 {
							v46 = (v23 as u64);
							v50 = bsl_r(v43, eq64(and_r(shr64(a3, (v46 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b9;
						} else {
							v53 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v54 = orr_r(v41, v53);
						v55 = v54;
						v56 = bic_r(v37, v55);
						v57 = any(&v56);
						if v57 {
							v59 = icf240f3860324353(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, a1, splat(v23 as u32));
							v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 2])), v54);
							v64 = v61;
							break 'b12;
						} else {
							v64 = v54;
							break 'b12;
						}
					}
					'b17: {
						v65 = v64;
						v66 = and_r(v37, v65);
						v67 = bic_r(v37, v66);
						v68 = bic_r(v67, v24);
						v69 = any(&v68);
						if v69 {
							'b20: {
								v71 = a5;
								v72 = and_r(v68, v71);
								v73 = any(&v72);
								if v73 {
									'b23: {
										v82 = lda_u32(add64(a0, splat64(180u64 as u64)), v72);
										v84 = lda_u64(add64(a1, splat64(24u64 as u64)), v72);
										v86 = lda_u64(add64(a1, splat64(32u64 as u64)), v72);
										v87 = i3d32ad99a5999e0c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v72, a0, v84, v86, splat(v23 as u32));
										v88 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, a0, v82, v87);
										v89 = fla((cx.fp as u64).wrapping_add(27904), 80);
										v90 = (l64(a0)[first(&v72) & 7] as u64);
										v92 = eq64(a0, splat64(v90 as u64));
										v93 = bic_r(v72, v92);
										v94 = any(&v93);
										if v94 {
											i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, a0, v88);
											v105 = fla((cx.fp as u64).wrapping_add(39936), 80);
											cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v72, 80);
											break 'b23;
										} else {
											i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, v90, v88);
											v109 = fla((cx.fp as u64).wrapping_add(39936), 80);
											cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v72, 80);
											break 'b23;
										}
									}
									v112 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, v89, v87, splat(5u32 as u32));
									v114 = eq64(v112, a6);
									v115 = and_r(v72, v114);
									v116 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v25);
									v117 = orr_r(v24, v115);
									v118 = bic_r(v72, v66);
									v119 = bic_r(v118, v117);
									v120 = orr_r(v66, v119);
									(v97, v98, v99) = (v120, v117, v116);
									break 'b20;
								} else {
									(v97, v98, v99) = (v66, v24, v25);
									break 'b20;
								}
							}
							v100 = bic_r(v68, v97);
							v101 = bic_r(v100, v98);
							v102 = any(&v101);
							if v102 {
								v122 = i93dfcbb6e7e20a31(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v101, a0, a1, splat(v23 as u32));
								(v125, v126, v127, v128) = (v101, 0u32, v99, v98);
								'l26: loop {
									v129 = any(&v125);
									if v129 {
										v132 = clt_r(splat(v126 as u32), v122);
										v133 = and_r(v125, v132);
										v134 = any(&v133);
										if v134 {
											v137 = fla((cx.fp as u64).wrapping_add(11008), 8);
											v138 = i4e8d0dbaa209b167(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v133, a0, a1, splat(v23 as u32), v126, v137);
											v139 = ceq_r(v138, splat(1u32 as u32));
											v140 = v139;
											v141 = and_r(v133, v140);
											v142 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
											v145 = and_r(v139, eq64(v142, a6));
											v146 = and_r(v133, v145);
											v147 = bsl_r(v146, splat(if true { u32::MAX } else { 0 }), v127);
											v148 = orr_r(v128, v146);
											v149 = bic_r(v133, v148);
											v150 = any(&v149);
											if v150 {
												v153 = v126.wrapping_add(1u32);
												(v125, v126, v127, v128) = (v149, v153, v147, v148);
												continue 'l26;
											} else {
												(v76, v77) = (v148, v147);
												break 'b17;
											}
										} else {
											(v76, v77) = (v128, v127);
											break 'b17;
										}
									} else {
										(v76, v77) = (v128, v127);
										break 'b17;
									}
								}
							} else {
								(v76, v77) = (v98, v99);
								break 'b17;
							}
						} else {
							(v76, v77) = (v24, v25);
							break 'b17;
						}
					}
					v78 = bic_r(v37, v76);
					v79 = any(&v78);
					if v79 {
						v156 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v78, v156, v76, v77);
						continue 'l1;
					} else {
						(v28, v29) = (v76, v77);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		v30 = bic_r(v4, v28);
		return bsl_r(v30, splat(if false { u32::MAX } else { 0 }), v29);
	}
}

/// `sk_few_remove`, called.
pub(super) unsafe fn ifa15a38a766fdbe6(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `k0_pass_stmts`'s chunk of every lane.
pub(super) unsafe fn ifb19a5805d0a2790(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ie46c7af3822b8084(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn ifb38cd9d891b129b(cx: Cx) {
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
	i9261fddc4b5c1c87(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, splat64(v5 as u64), v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_clear_items_n`, called.
pub(super) unsafe fn ifb76c0ca8293a693(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v59: u32;
	'b3: {
		v5 = k;
		v13 = a2.wrapping_add(60u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v14.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v20 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v20);
			v23 = (((v21.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v24 = 320u32.wrapping_add(v23);
			v26 = (((v21.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v28 = v24.wrapping_sub(v26).checked_div(4u32).unwrap_or(0);
			v31 = v28;
			break 'b3;
		} else {
			v31 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v31 > 0u32)) {
			v36 = v31;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v37 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((((v37.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v43 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v44 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v5, a0, v43);
			v46 = (((v44.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v47 = 320u32.wrapping_add(v46);
			v49 = (((v44.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v51 = v47.wrapping_sub(v49).checked_div(4u32).unwrap_or(0);
			v54 = v51;
			break 'b9;
		} else {
			v54 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v54 > v36)) {
			v59 = v54;
			break 'b12;
		} else {
			v59 = v36;
			break 'b12;
		}
	}
	return v59;
}

/// `text_len`, called.
pub(super) unsafe fn ifb9b3843eead2438(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: u64;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v31: bool;
	let mut v34: bool;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v7 = (cx.fp as u64).wrapping_add(768);
		(((v7 as u64)) as *mut u32).write_unaligned(v6);
		v9 = (cx.fp as u64).wrapping_add(1024);
		v10 = i6c2de6dd20960d11(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (v10 != 4294967295u32);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b7: {
		if v23 {
			(v13, v14) = (v10, 0u32);
			'l6: loop {
				v15 = v14.wrapping_add(v13);
				v16 = any(&v0);
				if v16 {
					'b12: {
						v27 = i6c2de6dd20960d11(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, v7, v9);
						v28 = (v27 != 0u32);
						if v28 {
							v31 = (v27 != 4294967295u32);
							v34 = v31;
							break 'b12;
						} else {
							v34 = v28;
							break 'b12;
						}
					}
					if v34 {
						(v13, v14) = (v27, v15);
						continue 'l6;
					} else {
						v18 = v15;
						break 'b7;
					}
				} else {
					v18 = v15;
					break 'b7;
				}
			}
		} else {
			v18 = 0u32;
			break 'b7;
		}
	}
	return v18;
}

/// `pl_init`, called.
pub(super) unsafe fn ifba4bf7b49acecd5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v2: R<2>;
	let mut v23: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v87: R<2>;
	let mut v91: bool;
	let mut v93: u32;
	v2 = k;
	v23 = add_r(a1, splat(0u32 as u32));
	{ let i = words2(v23); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v27 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v27); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(408u32 as u32));
	{ let i = words2(v31); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v35 = add_r(a1, splat(16u32 as u32));
	{ let i = words2(v35); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v39 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v39); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(416u32 as u32));
	{ let i = words2(v43); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v47 = add_r(a1, splat(420u32 as u32));
	{ let i = words2(v47); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v52 = 0u32;
	'l1: loop {
		v54 = add_r(add_r(a1, splat(24u32 as u32)), splat(v52 as u32));
		v56 = add64(splat64(a0 as u64), cat_w(v54, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v54); stj_u8(v2, splat(((v52 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v60 = add_r(add_r(a1, splat(88u32 as u32)), splat(v52 as u32));
		{ let i = words2(v60); stj_u8(v2, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v64 = add_r(a1, splat(152u32 as u32));
		v65 = 4u32.wrapping_mul(v52);
		v66 = add_r(v64, splat(v65 as u32));
		{ let i = words2(v66); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v71 = add_r(add_r(a1, splat(424u32 as u32)), splat(v65 as u32));
		{ let i = words2(v71); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v76 = add_r(add_r(a1, splat(680u32 as u32)), splat(v65 as u32));
		{ let i = words2(v76); stj_u32(v2, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v80 = add_r(a1, splat(936u32 as u32));
		v81 = 8u32.wrapping_mul(v52);
		v82 = add_r(v80, splat(v81 as u32));
		{ let i = words2(v82); stj_u64(v2, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v87 = add_r(add_r(a1, splat(1448u32 as u32)), splat(v65 as u32));
		{ let i = words2(v87); stj_u32(v2, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v91 = any(&v2);
		if v91 {
			v93 = v52.wrapping_add(1u32);
			if v91 {
				if ((v93 < 64u32)) {
					v52 = v93;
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

/// `layer_end`, called.
pub(super) unsafe fn ifbd28d874d0349d0(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	'b5: {
		v6 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v6) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v6, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = lda_u64(add64(a0, splat64(336u64 as u64)), v6);
				v20 = add64(a0, v18);
				v22 = lda_u32(add64(a0, splat64(444u64 as u64)), v6);
				v23 = ceq_r(v22, splat(0u32 as u32));
				v24 = v23;
				v25 = bic_r(v6, v24);
				v26 = add64(a0, splat64(392u64 as u64));
				v27 = lda_u64(v26, v25);
				v30 = orr_r(v23, eq64(v27, splat64(0u64 as u64)));
				v31 = and_r(v6, v30);
				v32 = any(&v31);
				if v32 {
					v38 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v31, v20);
					(v41, v42) = (v31, v38);
					break 'b6;
				} else {
					(v41, v42) = (v8, splat(v10 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v6, v41);
			v44 = any(&v43);
			if v44 {
				v47 = lda_u32(add64(v20, splat64(8u64 as u64)), v43);
				v48 = lda_u64(v26, v43);
				v52 = lda_u32(add64(add64(a0, v48), splat64(4u64 as u64)), v43);
				v54 = bsl_r(v43, add_r(v47, v52), v42);
				v36 = v54;
				break 'b5;
			} else {
				v36 = v42;
				break 'b5;
			}
		} else {
			v34 = i9754e98644a409e8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v11);
			v36 = splat(v34 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `ord_of`, called.
pub(super) unsafe fn ifbdc48c9136fb936(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	v2 = k;
	v19 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v22);
	v24 = fla((cx.fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = fla((cx.fp as u64).wrapping_add(11520), 80);
	i88544074d3c84a4f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v26);
	v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
	cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(27648), &v2, 80);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 144), at((cx.fp as u64).wrapping_add(11520), iota(0), 80), &v2, 80);
	v32 = fla((cx.fp as u64).wrapping_add(7008), 144);
	v33 = (cx.fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v2, splat(v34 as u32), |j| (((cx.fp as u64).wrapping_add(7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u32(v2, splat(v113 as u32), |j| (((cx.fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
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
		v45 = fla((cx.fp as u64).wrapping_add(7016), 144);
		v46 = (cx.fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(v47 as u32), |j| (((cx.fp as u64).wrapping_add(7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v49 = fla((cx.fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((cx.fp as u64).wrapping_add(19456), 104);
		cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 104), at((cx.fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((cx.fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((cx.fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((cx.fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i85c680f974e20be9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v23, splat(v50 as u32), v56, v55);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v60 = fla((cx.fp as u64).wrapping_add(7020), 144);
		v61 = fla((cx.fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((cx.fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, sub_r(v62, v64), |j| (((cx.fp as u64).wrapping_add(7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64).wrapping_add(7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v73 = fla((cx.fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((cx.fp as u64).wrapping_add(7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v83 = fla((cx.fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((cx.fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((cx.fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((cx.fp as u64).wrapping_add(7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v92 = fla((cx.fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((cx.fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((cx.fp as u64).wrapping_add(7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v98 = fla((cx.fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((cx.fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((cx.fp as u64).wrapping_add(7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v102 = fla((cx.fp as u64).wrapping_add(14336), 144);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `cache_find`, called.
pub(super) unsafe fn ifbe6ac1acf264180(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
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
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ie349f052558cd4b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `k0_pass_place_inner`, called.
pub(super) unsafe fn ifbefcd5175211bf3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u32;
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
	let mut v161: u32;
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
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v9, a5, a3, v63);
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
				v116 = fla((cx.fp as u64).wrapping_add(29696), 4);
				{ let i = words2(iota(0)); stj_u32(v104, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(29696)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v118 = fla((cx.fp as u64).wrapping_add(19968), 296);
				v119 = fla((cx.fp as u64).wrapping_add(29440), 4);
				v120 = idf665880735909d6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, splat64(v57 as u64), v71, v74, v85, v118, v119);
				v122 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v122);
				v124 = (cx.fp as u64).wrapping_add(36864);
				core::ptr::copy((v57 as u64) as *const u8, (v124 as u64) as *mut u8, 176);
				v126 = (((v74 as u64)) as *const u64).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v104, v124, ((v126 as u32)));
				v130 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v130);
				v133 = (((v128.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v134 = (v133 as u32);
				v135 = fla((cx.fp as u64).wrapping_add(31232), 152);
				zrob((cx.fp as u64).wrapping_add(31232), &v104, 152);
				zro(at((cx.fp as u64).wrapping_add(31232), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31232)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v139 = fla((cx.fp as u64).wrapping_add(31268), 152);
				zro(at((cx.fp as u64).wrapping_add(31268), iota(0), 152), &v104, 36);
				{ let i = words2(iota(0)); stj_u32(v104, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(31268)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v142 = fla((cx.fp as u64).wrapping_add(31304), 152);
				zro(at((cx.fp as u64).wrapping_add(31304), iota(0), 152), &v104, 72);
				{ let i = words2(iota(0)); stj_u64(v104, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(31304)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v145 = fla((cx.fp as u64).wrapping_add(31376), 152);
				{ let i = words2(iota(0)); stj_u8(v104, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(31376)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v147 = fla((cx.fp as u64).wrapping_add(31380), 152);
				v149 = (((v74.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v104, splat(((v149 as i32)) as u32), |j| (((cx.fp as u64).wrapping_add(31380)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				if v105 {
					v154 = 0u32;
					'l13: loop {
						v155 = add64(v135, splat64(36u64 as u64));
						v156 = (v154 as u64);
						v157 = v156.wrapping_mul(4u64);
						v158 = add64(v155, splat64(v157 as u64));
						v161 = 436u32.wrapping_add(4u32.wrapping_mul(v134.wrapping_add(1u32)));
						v165 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v85), splat(v154 as u32))));
						v168 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v104, v165), 1);
						{ let i = words2(iota(0)); stj_u32(v104, v168, |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(36u64).wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
						v170 = add64(v135, splat64(72u64 as u64));
						v171 = v156.wrapping_mul(8u64);
						v172 = add64(v170, splat64(v171 as u64));
						v177 = (((v71.wrapping_add((((4u32.wrapping_add(v154) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v57, v177);
						{ let i = words2(iota(0)); stj_u64(v104, splat64(v178 as u64), |j| (((cx.fp as u64).wrapping_add(31232).wrapping_add(72u64).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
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
			v181 = ic25a58bcebe8acdf(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v104, v118, v135, v120, v116);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_cmp`, called.
pub(super) unsafe fn ifc223f8a49416a69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: i32;
	let mut v31: R<2>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<2>;
	let mut v41: R<2>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = ia43c9a601ab6770c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `delta_runs_shape_of`, called.
pub(super) unsafe fn ifc2f35ed6fb87714(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn ifc792b36c966d331(cx: Cx) {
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
	ic95b5fd81bb40592(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_rank_put`, called.
pub(super) unsafe fn ifc8785e48fa36c0b(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `chains_place`'s chunk of every lane.
pub(super) unsafe fn ifca0f93b33e00076(cx: Cx) {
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
	ie32e5db262783596(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `replace_group`, called.
pub(super) unsafe fn ifcafd006738527c0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<2>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v40: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v41: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v83: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v97: R<2>;
	let mut v87: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v89: R<2>;
	let mut v115: R<2>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u32;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v132: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v151: R<2>;
	let mut v189: u32;
	let mut v190: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v211: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v186: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v229: u32;
	'b3: {
		v3 = k;
		v19 = 0u32;
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v30 = (v21 as u32);
		v31 = (v23 != 0u32);
		if v31 {
			v40 = 0u32;
			break 'b3;
		} else {
			v35 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v37 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v35 < v37)) {
				v40 = v35;
				break 'b3;
			} else {
				v40 = v37;
				break 'b3;
			}
		}
	}
	'b8: {
		v41 = (v25 != 0u32);
		if v41 {
			v47 = v41;
			break 'b8;
		} else {
			v47 = v31;
			break 'b8;
		}
	}
	'b11: {
		if v47 {
			v49 = (v30 != 4294967295u32);
			v52 = v49;
			break 'b11;
		} else {
			v52 = v47;
			break 'b11;
		}
	}
	'b16: {
		if v52 {
			if ((v30 == 4294967295u32)) {
				v57 = splat(0u32 as u32);
				break 'b16;
			} else {
				v60 = fla((cx.fp as u64).wrapping_add(17664), 80);
				i88544074d3c84a4f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v3, a0, v30);
				v62 = fla((cx.fp as u64).wrapping_add(29696), 80);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(29696), &v3, 80);
				v65 = ld_u32(((cx.fp as u64).wrapping_add(17664).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v57 = v65;
				break 'b16;
			}
		} else {
			v57 = splat(0u32 as u32);
			break 'b16;
		}
	}
	(v67, v68, v69) = (v3, a4, splat(0u32 as u32));
	'l17: loop {
		'b22: {
			v70 = any(&v67);
			if v70 {
				v73 = clt_r(v68, v57);
				v74 = and_r(v67, v73);
				v75 = any(&v74);
				if v75 {
					'b27: {
						if v31 {
							v81 = ic63c1e2e6e4c50c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v74, a0, v30, v68, a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
							v85 = v81;
							break 'b27;
						} else {
							v83 = i8673f9e65be71edf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v74, a0, v30, v68, a2, v27, 0u64, 0u32);
							v85 = v83;
							break 'b27;
						}
					}
					v87 = bsl_r(v74, add_r(v69, v85), v69);
					if v75 {
						v89 = add_r(v68, splat(a5 as u32));
						(v67, v68, v69) = (v74, v89, v87);
						continue 'l17;
					} else {
						(v92, v93, v94) = (v3, a4, v87);
						break 'b22;
					}
				} else {
					(v92, v93, v94) = (v3, a4, v69);
					break 'b22;
				}
			} else {
				(v92, v93, v94) = (v3, a4, v69);
				break 'b22;
			}
		}
		'l22: loop {
			'b30: {
				v95 = any(&v92);
				if v95 {
					v105 = clt_r(v93, splat(v40 as u32));
					v106 = and_r(v92, v105);
					v107 = any(&v106);
					if v107 {
						v110 = id92ecf9daf6fc4f2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, v30, a2, v93, v27, v29, 0u64, 0u32);
						v112 = bsl_r(v106, add_r(v94, v110), v94);
						if v107 {
							v115 = add_r(v93, splat(a5 as u32));
							(v92, v93, v94) = (v106, v115, v112);
							continue 'l22;
						} else {
							v97 = v112;
							break 'b30;
						}
					} else {
						v97 = v94;
						break 'b30;
					}
				} else {
					v97 = v94;
					break 'b30;
				}
			}
			'b37: {
				v98 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v97, a4, a5, a6);
				v100 = ceq_r(a4, splat(0u32 as u32));
				v101 = and_r(v3, v100);
				v102 = any(&v101);
				if v102 {
					v118 = a7.wrapping_add(0u64);
					v119 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v101, a3, v98);
					(((v118 as u64)) as *mut u32).write_unaligned(v119);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v125 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(v127, v128, v129) = (v3, 0u32, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v130 = any(&v127);
					if v130 {
						v136 = clt_r(splat(v128 as u32), v57);
						v137 = and_r(v127, v136);
						v138 = any(&v137);
						if v138 {
							'b50: {
								v141 = add_r(splat(v128 as u32), a4);
								v143 = clt_r(v141, v57);
								v144 = and_r(v137, v143);
								v145 = bic_r(v137, v143);
								v146 = any(&v144);
								if v146 {
									if v31 {
										v167 = ic63c1e2e6e4c50c7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v144, a0, v30, v141, a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
										v151 = v167;
										break 'b50;
									} else {
										v169 = i8673f9e65be71edf(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v144, a0, v30, v141, a2, v27, 0u64, 0u32);
										v151 = v169;
										break 'b50;
									}
								} else {
									v151 = splat(v19 as u32);
									break 'b50;
								}
							}
							'b58: {
								v152 = bsl_r(v145, splat(0u32 as u32), v151);
								v153 = fla((cx.fp as u64).wrapping_add(10496), 8);
								v154 = fla((cx.fp as u64).wrapping_add(10752), 8);
								ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v137, v152, a4, a5, a6);
								v156 = fla((cx.fp as u64).wrapping_add(14848), 8);
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v137, 8);
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v137, 8);
								v159 = cne_r(v152, splat(0u32 as u32));
								v162 = and_r(v159, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
								v163 = and_r(v137, v162);
								v164 = any(&v163);
								if v164 {
									v171 = add_r(splat(v125 as u32), v129);
									v172 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
									v173 = add_r(v171, v172);
									if v31 {
										v182 = i23554d6faee4fc65(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, v30, v141, a2, v27, v23.wrapping_sub(1u32), a3, v173);
										break 'b58;
									} else {
										v184 = i8043807f2861fb28(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, v30, v141, a2, v27, a3, v173);
										break 'b58;
									}
								} else {
									break 'b58;
								}
							}
							v176 = fla((cx.fp as u64).wrapping_add(10500), 8);
							v177 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
							v179 = bsl_r(v137, add_r(v129, v177), v129);
							if v138 {
								v186 = v128.wrapping_add(a5);
								(v127, v128, v129) = (v137, v186, v179);
								continue 'l38;
							} else {
								v132 = v179;
								break 'b43;
							}
						} else {
							v132 = v129;
							break 'b43;
						}
					} else {
						v132 = v129;
						break 'b43;
					}
				}
				if ((0u32 < v40)) {
					(v189, v190) = (0u32, v132);
					'l51: loop {
						'b59: {
							v191 = add_r(splat(v189 as u32), a4);
							v193 = clt_r(v191, splat(v40 as u32));
							v194 = and_r(v3, v193);
							v195 = bic_r(v3, v193);
							v196 = any(&v194);
							if v196 {
								v200 = id92ecf9daf6fc4f2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v194, a0, v30, a2, v191, v27, v29, 0u64, 0u32);
								v203 = v200;
								break 'b59;
							} else {
								v203 = splat(v19 as u32);
								break 'b59;
							}
						}
						'b64: {
							v204 = bsl_r(v195, splat(0u32 as u32), v203);
							v205 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v206 = fla((cx.fp as u64).wrapping_add(10752), 8);
							ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v204, a4, a5, a6);
							v208 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v211 = cne_r(v204, splat(0u32 as u32));
							v214 = and_r(v211, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
							v215 = and_r(v3, v214);
							v216 = any(&v215);
							if v216 {
								v218 = add_r(splat(v125 as u32), v190);
								v219 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v221 = i43dd3ae4d86dbdf3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v215, a0, v30, a2, v191, v27, v29, a3, add_r(v218, v219));
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v224 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v225 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v226 = add_r(v190, v225);
						v227 = any(&v3);
						if v227 {
							v229 = v189.wrapping_add(a5);
							if v227 {
								if ((v229 < v40)) {
									(v189, v190) = (v229, v226);
									continue 'l51;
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
	}
}

/// `wave_semi_write_inner`, called.
pub(super) unsafe fn ifcd2aac1f3fb07b1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v11, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v11, v106);
		v108 = bic_r(v11, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v61, v146);
				v148 = i10baac677206cb9f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v122, v147, v125, v89, v135, 3u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v169);
						v171 = (cx.fp as u64).wrapping_add(23040);
						i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v75, v160, v163, 8u32, v165, v167, v170);
						v173 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v173 as u64) as *const u8, (v171 as u64) as *mut u8, 56);
						core::ptr::copy((v171 as u64) as *const u8, (v157 as u64) as *mut u8, 56);
						v176 = i02122780d1020fc4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v122, v125, v89, v135);
						v177 = v176;
						v178 = and_r(v153, v177);
						v179 = bic_r(v153, v177);
						v180 = any(&v178);
						if v180 {
							v184 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v178, v61, v184);
							v188 = v185;
							break 'b17;
						} else {
							v188 = v54;
							break 'b17;
						}
					}
					'b20: {
						v189 = any(&v179);
						if v189 {
							v192 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v193 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v61, v192);
							v194 = bsl_w(v179, splat64(v193 as u64), splat64(v188 as u64));
							v197 = v194;
							break 'b20;
						} else {
							v197 = splat64(v188 as u64);
							break 'b20;
						}
					}
					v198 = and_r(v134, splat(268435455u32 as u32));
					v199 = v75.wrapping_add(8u64);
					v200 = (((v199 as u64)) as *const u32).read_unaligned();
					v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v200);
					v202 = v75.wrapping_add(12u64);
					v203 = (((v202 as u64)) as *const u32).read_unaligned();
					v204 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v203);
					v205 = (((v145 as u64)) as *const u32).read_unaligned();
					v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v205);
					v207 = (((v158 as u64)) as *const u32).read_unaligned();
					v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v207);
					v209 = i76f82182d32d19b0(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v122, v201, v204, v206, v208, v157, v125, v89, v148, 3u32);
					v210 = (((v199 as u64)) as *const u32).read_unaligned();
					v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v210);
					v212 = (((v202 as u64)) as *const u32).read_unaligned();
					v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v212);
					v214 = (((v145 as u64)) as *const u32).read_unaligned();
					v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v214);
					v216 = (((v158 as u64)) as *const u32).read_unaligned();
					v217 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v216);
					v218 = i7e267c8d0e9018f6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 3u32, v197, v198);
					v219 = add_r(v198, v218);
					(v221, v222) = (v153, v219);
					'l21: loop {
						v223 = any(&v221);
						if v223 {
							v227 = clt_r(v222, add_r(v198, v209));
							v228 = and_r(v221, v227);
							v229 = any(&v228);
							if v229 {
								icb77ad32ed57b174(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v228, v197, v222);
								v233 = bic_r(v228, v152);
								v234 = any(&v233);
								if v234 {
									v237 = add_r(v222, splat(1u32 as u32));
									(v221, v222) = (v233, v237);
									continue 'l21;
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
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `intern_scan_items_inner`, called.
pub(super) unsafe fn ifd01578104b43ba3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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

