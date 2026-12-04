//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_clear_inner`, called.
pub(super) unsafe fn i86c47ba38b06ecb4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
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

/// `same_cols`, called.
pub(super) unsafe fn i86cbe6fc49365288(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<2>, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v22: R<2>;
	let mut v43: R<2>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, splat(a5 as u32));
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v31 = i56305ae3d8661d5b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, a0, a1, a2, v15);
					v32 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v27, splat64(a3 as u64), a4, v15);
					v34 = ne64(v31, v32);
					v35 = and_r(v27, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v16);
					v37 = orr_r(v17, v35);
					v38 = bic_r(v27, v37);
					v39 = any(&v38);
					if v39 {
						v43 = bsl_r(v38, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v38, v43, v36, v37);
						continue 'l1;
					} else {
						(v20, v21) = (v37, v36);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `drop_parts_drop`'s chunk of every lane.
pub(super) unsafe fn i86cf3625cfb0cdf6(cx: Cx) {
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
			v174 = i83f77d2b7fef27ab(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v8, splat64(v91 as u64), v172, v173);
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
							v204 = iff469eedd15566a5(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v193, v173, v197, v203, 0u64, splat(0u32 as u32), (0i64 as i32));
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
									v296 = iff469eedd15566a5(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v283, v173, v289, v295, 0u64, splat(0u32 as u32), (0i64 as i32));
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
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v8, 8);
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
											cpy(at((cx.fp as u64 + 202752), iota(0), 8), at((cx.fp as u64 + 201472), iota(0), 8), &v8, 8);
											(v340, v341, v342, v343) = (v275, v361, v396, v397);
											break 'b67;
										}
									}
								}
							}
							'b73: {
								v344 = fla(cx.fp as u64 + 202752, 8);
								v345 = fla(cx.fp as u64 + 198912, 8);
								cpy(at((cx.fp as u64 + 198912), iota(0), 8), at((cx.fp as u64 + 202752), iota(0), 8), &v8, 8);
								cpy(at((cx.fp as u64 + 198656), iota(0), 8), at((cx.fp as u64 + 198912), iota(0), 8), &v8, 8);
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
									v492 = iff469eedd15566a5(Cx { fp: cx.fp.wrapping_add(199680), ..cx }, v349, v173, v479, v485, v170, v488, ((v490 as i32)));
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

/// `cache_open_open_items`'s chunk of every lane.
pub(super) unsafe fn i86fe439ef1f0434c(cx: Cx) {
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
	i9c7b54a5125f0dc2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_passes_again_inner`, called.
pub(super) unsafe fn i8701c04f4de42e1b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
									v134 = i971df32cd0bc6b69(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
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
										v163 = i0e96d5119b713207(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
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

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe fn i870b4e3e08bdcead(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = icadbd9a609c30c02(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i1ffcb449ebb69a85(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `drop_parts_drop_items_inner`, called.
pub(super) unsafe fn i87188db7efdfb40e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v35: u32;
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
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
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
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words2(v141)[first(&v53)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `wave_filter_scan_inner`, called.
pub(super) unsafe fn i872f3e6e19ee6dda(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v42: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v194: u32;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: R<2>;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v308: u32;
	let mut v309: R<2>;
	let mut v314: R<2>;
	let mut v316: R<4>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v327: bool;
	let mut v346: R<2>;
	let mut v329: u32;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v337: R<4>;
	let mut v342: R<2>;
	v12 = k;
	v42 = 0u32;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 41984);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v12)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v12, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v12, v108);
		v110 = bic_r(v12, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v132 = 4u32.wrapping_add(v131);
			v133 = (((v80 as u64)) as *const u32).read_unaligned();
			(v136, v137, v138, v139, v140, v141) = (v110, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v142 = any(&v136);
					if v142 {
						v148 = clt_r(v137, splat(v129 as u32));
						v149 = and_r(v136, v148);
						v150 = any(&v149);
						if v150 {
							'b21: {
								v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v149, splat(v154 as u32), v138);
								v160 = bsl_r(v149, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v155, v137), splat(3u32 as u32)))), v139);
								v163 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v149, v160), 1);
								v166 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
								v167 = and_r(v149, v166);
								v168 = bic_r(v149, v167);
								v169 = bic_r(v168, v109);
								v170 = any(&v169);
								if v170 {
									v173 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v169, splat64(v124 as u64), splat64(v127 as u64), v137, v133);
									v174 = v173;
									v175 = and_r(v169, v174);
									v176 = bic_r(v169, v174);
									v177 = and_r(v163, splat(268435455u32 as u32));
									v179 = bsl_r(v175, add_r(v140, v177), v140);
									v181 = bsl_r(v176, add_r(v141, v177), v141);
									(v184, v185) = (v179, v181);
									break 'b21;
								} else {
									(v184, v185) = (v140, v141);
									break 'b21;
								}
							}
							v186 = bic_r(v149, v109);
							v187 = any(&v186);
							if v187 {
								v190 = bsl_r(v186, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137, v138, v139, v140, v141) = (v186, v190, v155, v160, v184, v185);
								continue 'l11;
							} else {
								(v144, v145) = (v185, v184);
								break 'b16;
							}
						} else {
							(v144, v145) = (v141, v140);
							break 'b16;
						}
					} else {
						(v144, v145) = (v141, v140);
						break 'b16;
					}
				}
				if v111 {
					'b26: {
						v194 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v194 != 0u32)) {
							v205 = 0u32;
							break 'b26;
						} else {
							v200 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v200);
							v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v205 = v203;
							break 'b26;
						}
					}
					v206 = v77.wrapping_add(28u64);
					v207 = (((v206 as u64)) as *const u32).read_unaligned();
					v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v207);
					v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v211 = 4u32.wrapping_mul(v132);
					v216 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v88, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v144))), R([vdupq_n_u32(0); 2])));
					v218 = ceq_r(v216, R([vdupq_n_u32(0); 2]));
					v219 = and_r(v110, v218);
					v220 = orr_r(v109, v219);
					v221 = bic_r(v110, v220);
					v222 = any(&v221);
					if v222 {
						v228 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v221, v88, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v145))), R([vdupq_n_u32(0); 2])));
						v230 = ceq_r(v228, R([vdupq_n_u32(0); 2]));
						v231 = and_r(v221, v230);
						v232 = orr_r(v220, v231);
						v233 = bic_r(v221, v232);
						v234 = any(&v233);
						if v234 {
							v238 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v63, v238);
							ib57ac5d414769541(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v124, v127, v239, v129, v133, 5u32);
							v242 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v63, v242);
							v244 = (((v206 as u64)) as *const u32).read_unaligned();
							v245 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v63, v244);
							v247 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v248 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v233, v63, v247);
							(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v233, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v210 as u32), splat(v42 as u32), splat(v42 as u32), splat(v205 as u32));
							'l31: loop {
								'b36: {
									v261 = any(&v251);
									if v261 {
										v267 = clt_r(v252, splat(v129 as u32));
										v268 = and_r(v251, v267);
										v269 = any(&v268);
										if v269 {
											'b43: {
												v272 = v127.wrapping_add(324u64);
												v273 = (((v272 as u64)) as *const u32).read_unaligned();
												v274 = bsl_r(v268, splat(v273 as u32), v253);
												v279 = bsl_r(v268, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v274, v252), splat(3u32 as u32)))), v254);
												v282 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v268, v279), 1);
												v285 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v282.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
												v286 = and_r(v268, v285);
												v287 = bic_r(v268, v286);
												v288 = bic_r(v287, v232);
												v289 = any(&v288);
												if v289 {
													'b44: {
														v292 = i440bdfa0b58b7f57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v288, splat64(v124 as u64), splat64(v127 as u64), v252, v133);
														v293 = v292;
														v294 = and_r(v288, v293);
														v295 = bic_r(v288, v293);
														v296 = any(&v294);
														if v296 {
															v308 = (((v272 as u64)) as *const u32).read_unaligned();
															v309 = bsl_r(v294, splat(v308 as u32), v255);
															v314 = bsl_r(v294, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v309, v252), splat(3u32 as u32)))), v256);
															v316 = add64(splat64(v127 as u64), cat_w(v314, R([vdupq_n_u32(0); 2])));
															{ let i = words2(v314); stj_u32(v294, orr_r(splat(1342177280u32 as u32), v257), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v321 = bsl_r(v294, add_r(v257, and_r(v282, splat(268435455u32 as u32))), v257);
															(v324, v325, v326) = (v309, v314, v321);
															break 'b44;
														} else {
															(v324, v325, v326) = (v255, v256, v257);
															break 'b44;
														}
													}
													v327 = any(&v295);
													if v327 {
														v329 = (((v272 as u64)) as *const u32).read_unaligned();
														v330 = bsl_r(v295, splat(v329 as u32), v258);
														v335 = bsl_r(v295, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v330, v252), splat(3u32 as u32)))), v259);
														v337 = add64(splat64(v127 as u64), cat_w(v335, R([vdupq_n_u32(0); 2])));
														{ let i = words2(v335); stj_u32(v295, orr_r(splat(1342177280u32 as u32), v260), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v342 = bsl_r(v295, add_r(v260, and_r(v282, splat(268435455u32 as u32))), v260);
														(v299, v300, v301, v302, v303, v304) = (v324, v325, v326, v330, v335, v342);
														break 'b43;
													} else {
														(v299, v300, v301, v302, v303, v304) = (v324, v325, v326, v258, v259, v260);
														break 'b43;
													}
												} else {
													(v299, v300, v301, v302, v303, v304) = (v255, v256, v257, v258, v259, v260);
													break 'b43;
												}
											}
											v305 = bic_r(v268, v232);
											v306 = any(&v305);
											if v306 {
												v346 = bsl_r(v305, add_r(v252, splat(1u32 as u32)), v252);
												(v251, v252, v253, v254, v255, v256, v257, v258, v259, v260) = (v305, v346, v274, v279, v299, v300, v301, v302, v303, v304);
												continue 'l31;
											} else {
												(v263, v264) = (v304, v301);
												break 'b36;
											}
										} else {
											(v263, v264) = (v260, v257);
											break 'b36;
										}
									} else {
										(v263, v264) = (v260, v257);
										break 'b36;
									}
								}
								if v234 {
									(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v263)[last(&v233)] as u32));
									(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v264)[last(&v233)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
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

/// `probe_open`, called.
pub(super) unsafe fn i875694250de6c918(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v13: R<2>;
	let mut v31: u32;
	let mut v43: i32;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v51: u64;
	let mut v55: u64;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v59: u64;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v172: u32;
	let mut v173: bool;
	let mut v117: R<4>;
	let mut v118: u64;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v137: R<4>;
	let mut v139: R<2>;
	let mut v141: u64;
	let mut v143: R<4>;
	let mut v152: R<4>;
	let mut v153: i64;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: u32;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v229: R<4>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v236: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v267: bool;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v269: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v307: R<4>;
	let mut v309: u64;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: bool;
	let mut v326: R<4>;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: u64;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v560: R<2>;
	let mut v337: R<4>;
	let mut v341: R<4>;
	let mut v362: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v561: bool;
	let mut v346: u64;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v351: R<4>;
	let mut v355: R<2>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v392: bool;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v543: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v400: u32;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v447: u32;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: bool;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v455: R<4>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v463: u64;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v477: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v484: R<2>;
	let mut v490: R<2>;
	let mut v493: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v539: R<2>;
	let mut v523: u32;
	let mut v507: R<4>;
	let mut v500: R<4>;
	let mut v501: u32;
	let mut v508: R<4>;
	let mut v509: u32;
	let mut v510: R<4>;
	let mut v517: u32;
	let mut v521: R<2>;
	let mut v502: R<4>;
	let mut v503: R<4>;
	let mut v505: R<4>;
	let mut v529: u32;
	let mut v532: u32;
	'b3: {
		v13 = k;
		v31 = 0u32;
		v43 = 0i32;
		v45 = fla(cx.fp as u64 + 512, 80);
		v46 = fla(cx.fp as u64 + 3072, 80);
		ia986bba64b979f88(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v48 = fla(cx.fp as u64 + 17408, 80);
		cpy(at((cx.fp as u64 + 3072), iota(0), 80), at((cx.fp as u64 + 17408), iota(0), 80), &v13, 80);
		cpy(at((cx.fp as u64 + 512), iota(0), 80), at((cx.fp as u64 + 3072), iota(0), 80), &v13, 80);
		v51 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64 + 512), iota(0), 80); core::ptr::copy(f[first(&v13)] as *const u8, (v51 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
		v55 = a0.wrapping_add(316u64);
		v56 = fla(cx.fp as u64 + 564, 80);
		v57 = ld_u32(((cx.fp as u64 + 564)) as *const u8, iota(0), 80);
		(((v55 as u64)) as *mut u32).write_unaligned((words2(v57)[last(&v13)] as u32));
		v59 = a0.wrapping_add(328u64);
		v60 = fla(cx.fp as u64 + 556, 80);
		v61 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		(((v59 as u64)) as *mut u32).write_unaligned((words2(v61)[last(&v13)] as u32));
		v63 = a0.wrapping_add(332u64);
		v64 = fla(cx.fp as u64 + 560, 80);
		v65 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		(((v63 as u64)) as *mut u32).write_unaligned((words2(v65)[last(&v13)] as u32));
		v67 = a0.wrapping_add(320u64);
		(((v67 as u64)) as *mut u32).write_unaligned(2u32);
		v69 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
		v71 = ceq_r(v69, v70);
		v72 = v71;
		v73 = bic_r(v13, v72);
		v74 = a0.wrapping_add(304u64);
		v75 = (((base_on(&v73, (v74 as u64)) as u64)) as *const u32).read_unaligned();
		v76 = (v75 == 0u32);
		if v76 {
			v79 = (((base_on(&v73, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v81 = bsl_r(v73, splat(if ((v79 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v76 { u32::MAX } else { 0 }));
			v84 = v81;
			break 'b3;
		} else {
			v84 = splat(if v76 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v86 = orr_r(v71, v84);
	v87 = and_r(v13, v86);
	v88 = bic_r(v13, v87);
	v89 = any(&v88);
	if v89 {
		'b10: {
			v91 = fla(cx.fp as u64 + 576, 80);
			v92 = cne_r(ld_u8(((cx.fp as u64 + 576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
			v93 = v92;
			v94 = and_r(v88, v93);
			v95 = any(&v94);
			if v95 {
				v98 = (((v74 as u64)) as *const u32).read_unaligned();
				if ((v98 == 0u32)) {
					v106 = orr_r(v87, v94);
					v102 = v106;
					break 'b10;
				} else {
					if v95 {
						'b19: {
							v109 = a0.wrapping_add(280u64);
							v110 = (((v109 as u64)) as *const u64).read_unaligned();
							if ((((((v110.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v117 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
								v118 = (((v109 as u64)) as *const u64).read_unaligned();
								v126 = lda_u64(add64(v117, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v118.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v94);
								v129 = v126;
								break 'b19;
							} else {
								v129 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v131 = eq64(v129, splat64(0u64 as u64));
						v132 = and_r(v94, v131);
						v133 = orr_r(v87, v132);
						v134 = bic_r(v94, v133);
						v135 = any(&v134);
						if v135 {
							v137 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v139 = lda_u32(add64(v137, splat64(632u64 as u64)), v134);
							(((v67 as u64)) as *mut u32).write_unaligned(3u32);
							v141 = a0.wrapping_add(344u64);
							v143 = v129;
							(((v141 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v143, mul64(splat64(4u64 as u64), add64(cat_w(v139, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v134)] as u64));
							v152 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
							v153 = i6fa7e84a90514410(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v134, a0, 0u32);
							v166 = lda_u32(add64(v152, add64(v129, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v153 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v139)), R([vdupq_n_u32(0); 2])))), v134);
							(((v59 as u64)) as *mut u32).write_unaligned((words2(v166)[last(&v134)] as u32));
							(((v63 as u64)) as *mut u32).write_unaligned(0u32);
							v169 = orr_r(v133, v134);
							v102 = v169;
							break 'b10;
						} else {
							v102 = v133;
							break 'b10;
						}
					} else {
						v102 = v87;
						break 'b10;
					}
				}
			} else {
				v102 = v87;
				break 'b10;
			}
		}
		v103 = bic_r(v88, v102);
		v104 = any(&v103);
		if v104 {
			'b20: {
				v172 = (((v74 as u64)) as *const u32).read_unaligned();
				v173 = (v172 != 0u32);
				if v173 {
					v176 = i969aa1898795c483(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, a1);
					v178 = bsl_r(v103, ceq_r(v176, R([vdupq_n_u32(0); 2])), splat(if v173 { u32::MAX } else { 0 }));
					v181 = v178;
					break 'b20;
				} else {
					v181 = splat(if v173 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v182 = v181;
				v183 = and_r(v103, v182);
				v184 = any(&v183);
				if v184 {
					v186 = (((v59 as u64)) as *const u32).read_unaligned();
					(((v63 as u64)) as *mut u32).write_unaligned(v186);
					v188 = orr_r(v102, v183);
					v191 = v188;
					break 'b25;
				} else {
					v191 = v102;
					break 'b25;
				}
			}
			v192 = bic_r(v103, v191);
			v193 = any(&v192);
			if v193 {
				v195 = iee3393f8c39f80d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v192, splat64(a0 as u64), v45);
				v196 = v195;
				v197 = and_r(v192, v196);
				v198 = orr_r(v191, v197);
				v199 = bic_r(v192, v198);
				v200 = any(&v199);
				if v200 {
					v203 = (((v74 as u64)) as *const u32).read_unaligned();
					if ((v203 == 0u32)) {
						return ;
					} else {
						if v200 {
							(v211, v212, v213) = (v199, splat(0u32 as u32), splat(v31 as u32));
							'l34: loop {
								'b39: {
									v214 = any(&v211);
									if v214 {
										'b40: {
											v216 = (((v74 as u64)) as *const u32).read_unaligned();
											v217 = clt_r(v212, splat(v216 as u32));
											v218 = v217;
											v219 = and_r(v211, v218);
											v220 = fla(cx.fp as u64 + 568, 80);
											v221 = ld_u32(((cx.fp as u64 + 568)) as *const u8, iota(0), 80);
											v223 = and_r(v217, clt_r(v212, v221));
											v224 = v223;
											v225 = and_r(v211, v224);
											v226 = any(&v225);
											if v226 {
												v229 = fla(cx.fp as u64 + 536, 80);
												v230 = ld_u64(((cx.fp as u64 + 536)) as *const u8, iota(0), 80);
												v233 = lda_u8(add64(v230, cat_w(v212, R([vdupq_n_u32(0); 2]))), v225);
												v234 = v233;
												v236 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v242 = bsl_r(v225, and_r((lo::<2, 4>(shrv64(splat64(v236 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v212), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v213);
												v244 = bsl_r(v225, ceq_r(v234, v242), v223);
												(v247, v248) = (v244, v242);
												break 'b40;
											} else {
												(v247, v248) = (v223, v213);
												break 'b40;
											}
										}
										v249 = v247;
										v250 = and_r(v211, v249);
										v251 = any(&v250);
										if v251 {
											v254 = bsl_r(v250, add_r(v212, splat(1u32 as u32)), v212);
											v255 = bic_r(v250, v198);
											(v211, v212, v213) = (v255, v254, v248);
											continue 'l34;
										} else {
											(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
											break 'b39;
										}
									} else {
										(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v199, splat(0u32 as u32), splat(v31 as u32), v198, splat(v31 as u32), splat(v31 as u32), splat(v43 as u32), splat(v31 as u32), splat(v31 as u32));
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v267 = any(&v258);
										if v267 {
											v273 = clt_r(v259, splat(2u32 as u32));
											v274 = v273;
											v275 = and_r(v258, v274);
											v276 = (((base_on(&v275, (v74 as u64)) as u64)) as *const u32).read_unaligned();
											v279 = and_r(v273, clt_r(v212, splat(v276 as u32)));
											v280 = and_r(v258, v279);
											v281 = any(&v280);
											if v281 {
												'b54: {
													v284 = ceq_r(v259, splat(1u32 as u32));
													v285 = v284;
													v286 = and_r(v280, v285);
													v287 = (((base_on(&v286, (v74 as u64)) as u64)) as *const u32).read_unaligned();
													v289 = and_r(v284, splat(if ((v287 == 1u32)) { u32::MAX } else { 0 }));
													v290 = v289;
													v291 = and_r(v280, v290);
													v292 = fla(cx.fp as u64 + 544, 80);
													v293 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
													v295 = and_r(v289, ne64(v293, splat64(0u64 as u64)));
													v296 = v295;
													v297 = and_r(v280, v296);
													v298 = fla(cx.fp as u64 + 552, 80);
													v299 = ld_u32(((cx.fp as u64 + 552)) as *const u8, iota(0), 80);
													v302 = and_r(v295, cne_r(v299, splat(2u32 as u32)));
													v303 = and_r(v280, v302);
													v304 = any(&v303);
													if v304 {
														v307 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
														v309 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v313 = bsl_r(v303, splat(((((v309.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v260);
														v314 = ie683718d4ef0de9e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v303, v307, v313);
														v316 = ne64(v314, splat64(0u64 as u64));
														v317 = and_r(v303, v316);
														v318 = any(&v317);
														if v318 {
															'b62: {
																v326 = fla(cx.fp as u64 + 6400, 8);
																v327 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, splat64(a0 as u64), 0u32);
																v328 = fla(cx.fp as u64 + 6656, 8);
																v329 = (l64(v314)[first(&v317)] as u64);
																v331 = eq64(v314, splat64(v329 as u64));
																v332 = bic_r(v317, v331);
																v333 = any(&v332);
																if v333 {
																	i47258c492e92bd70(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v314, v327);
																	v337 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																} else {
																	ic8983afed1aaf506(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v317, v329, v327);
																	v341 = fla(cx.fp as u64 + 10240, 8);
																	cpy(at((cx.fp as u64 + 6656), iota(0), 8), at((cx.fp as u64 + 10240), iota(0), 8), &v317, 8);
																	break 'b62;
																}
															}
															cpy(at((cx.fp as u64 + 6400), iota(0), 8), at((cx.fp as u64 + 6656), iota(0), 8), &v317, 8);
															(((v67 as u64)) as *mut u32).write_unaligned(5u32);
															v346 = a0.wrapping_add(340u64);
															v348 = add64(v314, splat64(136u64 as u64));
															v349 = ld_u64(((cx.fp as u64 + 544)) as *const u8, iota(0), 80);
															v351 = sub64(v348, v349);
															(((v346 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v351); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v317)] as u32));
															v355 = ld_u32(((cx.fp as u64 + 6400)) as *const u8, iota(0), 8);
															(((v59 as u64)) as *mut u32).write_unaligned((words2(v355)[last(&v317)] as u32));
															v357 = fla(cx.fp as u64 + 6404, 8);
															v358 = ld_u32(((cx.fp as u64 + 6404)) as *const u8, iota(0), 8);
															(((v63 as u64)) as *mut u32).write_unaligned((words2(v358)[last(&v317)] as u32));
															v360 = orr_r(v261, v317);
															(v321, v322) = (v360, v313);
															break 'b54;
														} else {
															(v321, v322) = (v261, v313);
															break 'b54;
														}
													} else {
														(v321, v322) = (v261, v260);
														break 'b54;
													}
												}
												'b64: {
													v323 = bic_r(v280, v321);
													v324 = any(&v323);
													if v324 {
														v362 = fla(cx.fp as u64 + 8704, 80);
														cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 512), iota(0), 80), &v323, 80);
														v364 = fla(cx.fp as u64 + 8768, 80);
														v365 = cne_r(ld_u8(((cx.fp as u64 + 8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
														v366 = v365;
														v367 = and_r(v323, v366);
														v368 = bic_r(v323, v366);
														v369 = bsl_r(v367, splat(0u32 as u32), v262);
														v370 = ld_u64(((cx.fp as u64 + 8704)) as *const u8, iota(0), 80);
														v372 = lda_u32(add64(v370, splat64(36u64 as u64)), v368);
														v373 = bsl_r(v368, v372, v369);
														v374 = bsl_r(v323, v373, v263);
														(v386, v387, v388, v389, v390, v391) = (v323, splat(0u32 as u32), v264, v265, v266, v321);
														'l63: loop {
															v392 = any(&v386);
															if v392 {
																v395 = clt_r(v387, v374);
																v396 = and_r(v386, v395);
																v397 = any(&v396);
																if v397 {
																	v400 = (words2(v387)[first(&v396)] as u32);
																	v401 = ib8659f7e7c6c2fee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v396, v45, v400);
																	v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v396);
																	v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v396);
																	v407 = ceq_r(v259, splat(0u32 as u32));
																	v408 = and_r(v396, v407);
																	v409 = bic_r(v396, v407);
																	v410 = ceq_r(v405, splat(2u32 as u32));
																	v411 = v410;
																	v412 = and_r(v408, v411);
																	v413 = (((base_on(&v412, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v417 = bsl_r(v408, and_r(and_r(v410, cge_r(v403, splat(v413 as u32))), splat(1)), v388);
																	v418 = ceq_r(v405, splat(0u32 as u32));
																	v419 = v418;
																	v420 = and_r(v409, v419);
																	v421 = (((base_on(&v420, (v74 as u64)) as u64)) as *const u32).read_unaligned();
																	v425 = bsl_r(v409, and_r(and_r(v418, ceq_r(v403, splat(v421 as u32))), splat(1)), v417);
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 2]));
																	(v429, v430, v431, v432, v433) = (v396, splat(0u32 as u32), v426, v389, v390);
																	'l76: loop {
																		'b81: {
																			v434 = any(&v429);
																			if v434 {
																				v447 = (((v74 as u64)) as *const u32).read_unaligned();
																				v450 = and_r(clt_r(v430, splat(v447 as u32)), v431);
																				v451 = and_r(v429, v450);
																				v452 = any(&v451);
																				if v452 {
																					v455 = add64(v401, splat64(8u64 as u64));
																					v459 = lda_u16(add64(v455, cat_w(mul_r(splat(2u32 as u32), v430), R([vdupq_n_u32(0); 2]))), v451);
																					v461 = bsl_r(v451, v459, v432);
																					v463 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v469 = bsl_r(v451, and_r((lo::<2, 4>(shrv64(splat64(v463 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v430), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v433);
																					v471 = bsl_r(v451, ceq_r(v461, v469), v431);
																					v472 = bic_r(v451, v391);
																					v473 = any(&v472);
																					if v473 {
																						v477 = bsl_r(v472, add_r(v430, splat(1u32 as u32)), v430);
																						(v429, v430, v431, v432, v433) = (v472, v477, v471, v461, v469);
																						continue 'l76;
																					} else {
																						(v436, v437, v438) = (v471, v461, v469);
																						break 'b81;
																					}
																				} else {
																					(v436, v437, v438) = (v431, v432, v433);
																					break 'b81;
																				}
																			} else {
																				(v436, v437, v438) = (v431, v432, v433);
																				break 'b81;
																			}
																		}
																		'b88: {
																			v439 = bic_r(v396, v391);
																			v441 = ceq_r(v436, R([vdupq_n_u32(0); 2]));
																			v442 = and_r(v439, v441);
																			v443 = bic_r(v439, v442);
																			v444 = bic_r(v443, v391);
																			v445 = any(&v444);
																			if v445 {
																				'b89: {
																					v480 = and_r(v444, v407);
																					v481 = any(&v480);
																					if v481 {
																						(((v67 as u64)) as *mut u32).write_unaligned(4u32);
																						i2d18b11ba4c1c3d0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v480, splat64(a0 as u64), v401);
																						v490 = orr_r(v391, v480);
																						v493 = v490;
																						break 'b89;
																					} else {
																						v493 = v391;
																						break 'b89;
																					}
																				}
																				v494 = bic_r(v444, v442);
																				v495 = bic_r(v494, v493);
																				v496 = any(&v495);
																				if v496 {
																					'b98: {
																						if v496 {
																							v523 = (((v74 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v523)) {
																								(v500, v501) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v502 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																									v503 = id089bf0b1e29a071(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, splat64(a0 as u64), v501);
																									v505 = ie813978ce3be84b1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v502, 0u32, v500, v503);
																									if v496 {
																										v529 = v501.wrapping_add(1u32);
																										if v496 {
																											v532 = (((v74 as u64)) as *const u32).read_unaligned();
																											if ((v529 < v532)) {
																												(v500, v501) = (v505, v529);
																												continue 'l99;
																											} else {
																												v507 = v505;
																												break 'b98;
																											}
																										} else {
																											v507 = v505;
																											break 'b98;
																										}
																									} else {
																										v507 = v505;
																										break 'b98;
																									}
																								}
																							} else {
																								v507 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v507 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v508 = ld_u64(((cx.fp as u64 + 512)) as *const u8, iota(0), 80);
																					v509 = (words2(v387)[first(&v495)] as u32);
																					v510 = i60f67929296d798f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v495, v508, 0u32, v509, v507);
																					(((v67 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v387)[last(&v495)] as u32));
																					(((v59 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v510, (32u64 as u32) % 64))))[last(&v495)] as u32));
																					v517 = (((v59 as u64)) as *const u32).read_unaligned();
																					(((v63 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v517 as u32), (lo::<2, 4>(v510))))[last(&v495)] as u32));
																					v521 = orr_r(v493, v495);
																					v484 = v521;
																					break 'b88;
																				} else {
																					v484 = v493;
																					break 'b88;
																				}
																			} else {
																				v484 = v391;
																				break 'b88;
																			}
																		}
																		v485 = bic_r(v396, v484);
																		v486 = any(&v485);
																		if v486 {
																			v539 = bsl_r(v485, add_r(v387, splat(1u32 as u32)), v387);
																			(v386, v387, v388, v389, v390, v391) = (v485, v539, v425, v437, v438, v484);
																			continue 'l63;
																		} else {
																			(v377, v378, v379, v380, v381, v382) = (v484, v373, v374, v425, v437, v438);
																			break 'b64;
																		}
																	}
																} else {
																	(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																	break 'b64;
																}
															} else {
																(v377, v378, v379, v380, v381, v382) = (v391, v373, v374, v388, v389, v390);
																break 'b64;
															}
														}
													} else {
														(v377, v378, v379, v380, v381, v382) = (v321, v262, v263, v264, v265, v266);
														break 'b64;
													}
												}
												v383 = bic_r(v280, v377);
												v384 = any(&v383);
												if v384 {
													v543 = bsl_r(v383, add_r(v259, splat(1u32 as u32)), v259);
													(v258, v259, v260, v261, v262, v263, v264, v265, v266) = (v383, v543, v322, v377, v378, v379, v380, v381, v382);
													continue 'l39;
												} else {
													v269 = v377;
													break 'b47;
												}
											} else {
												v269 = v261;
												break 'b47;
											}
										} else {
											v269 = v261;
											break 'b47;
										}
									}
									v270 = bic_r(v199, v269);
									v271 = any(&v270);
									if v271 {
										v547 = ceq_r(v212, splat(0u32 as u32));
										v548 = and_r(v270, v547);
										v549 = orr_r(v269, v548);
										v550 = bic_r(v270, v549);
										v551 = any(&v550);
										if v551 {
											v554 = ld_u32(((cx.fp as u64 + 556)) as *const u8, iota(0), 80);
											v555 = ld_u32(((cx.fp as u64 + 560)) as *const u8, iota(0), 80);
											(v558, v559, v560) = (v550, v554, v555);
											'l61: loop {
												'b73: {
													v561 = any(&v558);
													if v561 {
														v569 = clt_r(v559, v560);
														v570 = and_r(v558, v569);
														v571 = any(&v570);
														if v571 {
															v575 = R(core::array::from_fn(|r| vshlq_u32(add_r(v559, v560).0[r], vdupq_n_s32(-1))));
															v576 = i15a730909b907fa0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v570, splat64(a0 as u64), v45, v575, v212);
															v578 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v576.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v579 = and_r(v570, v578);
															v580 = bic_r(v570, v578);
															v582 = bsl_r(v579, add_r(v575, splat(1u32 as u32)), v559);
															v583 = bsl_r(v580, v575, v560);
															v584 = bic_r(v570, v549);
															(v558, v559, v560) = (v584, v582, v583);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v67 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words2(v212)[last(&v550)] as u32));
												(((v59 as u64)) as *mut u32).write_unaligned((words2(v559)[last(&v550)] as u32));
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
}

/// `wv_known_mask`, called.
pub(super) unsafe fn i876484710c5a5a4c(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

