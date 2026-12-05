//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn ida0f5387069adb85(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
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
					v148 = v78.wrapping_add(20u64);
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
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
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
					v185 = v78.wrapping_add(24u64);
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
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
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
					v222 = v78.wrapping_add(28u64);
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
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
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
					v259 = v78.wrapping_add(32u64);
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
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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
					v296 = v78.wrapping_add(36u64);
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
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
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
					v333 = v78.wrapping_add(40u64);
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
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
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
					v370 = v78.wrapping_add(44u64);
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
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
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
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_ixhash`, called.
pub(super) unsafe fn idaacf2ccc79a02c0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v64: R<4>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 2])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = i932507cafdad7839(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v39 = lda_u32(add64(a0, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v30);
			v41 = bsl_r(v30, cne_r(v39, splat(0u32 as u32)), v28);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v28;
			break 'b3;
		}
	}
	'b6: {
		v45 = v44;
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			v49 = add64(v15, splat64(232u64 as u64));
			v50 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
			v51 = bsl_r(v46, { let w0 = words2(a3); let w1 = words2(v50); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = id277ead880d251ed(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
			v61 = bsl_w(v46, v60, splat64(0u64 as u64));
			v64 = v61;
			break 'b6;
		} else {
			v64 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	sta_u64(v26, v1, v64);
	return ;
}

/// `wave_head_claim_items`'s chunk of every lane.
pub(super) unsafe fn idac697546ede30fb(cx: Cx) {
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
	i4ce2938267f1aab1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn idb00dafe7dd0e91e(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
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
		v18 = (l64(a0)[first(&v3) & 7] as u64);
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

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn idb25021b7569f7fb(cx: Cx) {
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
	i3693441e46c1fa8b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_run_get`, called.
pub(super) unsafe fn idb4307338a91e8e2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v16);
	v19 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `house_clear`'s chunk of every lane.
pub(super) unsafe fn idb75d7c37dc7ebcd(cx: Cx) {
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
	i656d007e82081f0e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_column`, called.
pub(super) unsafe fn idb8223f19ff052f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v47: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v16 = mul_r(a4, splat(v15 as u32));
		v21 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = add_r(v16, splat(v21 as u32));
		if ((a3 == 0u32)) {
			v47 = v22;
			break 'b3;
		} else {
			v30 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(splat(v30 as u32), R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
			v34 = clt_r(v32, splat(1024u32 as u32));
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, splat(1024u32 as u32), v32);
			v43 = (((a1.wrapping_add((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v45 = add_r(v22, mul_r(v36, splat(v43 as u32)));
			v47 = v45;
			break 'b3;
		}
	}
	return v47;
}

/// `ix_rank`, called.
pub(super) unsafe fn idbae48e965b04380(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i2fd450be3a85a74c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `clif_tape_parent`, called.
pub(super) unsafe fn idbffe2530f711401(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v29: R<2>;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = if501d498e7fd9892(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0, a1, a2, a3);
			v23 = v19;
			break 'b3;
		} else {
			v21 = i732a4934e4de82ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, a0, a1, a2, a3);
			(v25, v26) = (v3, v21);
			'l4: loop {
				'b9: {
					v27 = any(&v25);
					if v27 {
						v34 = ne64(and_r(v26, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
						v35 = and_r(v25, v34);
						v36 = any(&v35);
						if v36 {
							v40 = i732a4934e4de82ba(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v35, a0, a1, a2, (lo::<2, 4>(v26)));
							v41 = bsl_w(v35, v40, v26);
							(v25, v26) = (v35, v41);
							continue 'l4;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v29 = lo::<2, 4>(v26);
				v23 = v29;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn idc24685cdcc858ee(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); let b = bits(&v14); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `src_place`, called.
pub(super) unsafe fn idc3d6d31c9860e81(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v97: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = R(core::array::from_fn(|r| vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1))));
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 2]))), v72);
											v83 = ia92275bb24b0ad14(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v72, a0, v82, v21);
											v84 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `merge_ranges_items`'s chunk of every lane.
pub(super) unsafe fn idc66515a2fdd0add(cx: Cx) {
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
	i30568ccfe873eaa9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `one_level`, called.
pub(super) unsafe fn idc7091e3bba14628(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v14: bool;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v68: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v63: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v103: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v96: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v137: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: R<2>;
	let mut v157: R<4>;
	let mut v161: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<4>;
	let mut v177: R<4>;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<4>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v210: R<4>;
	let mut v214: R<4>;
	let mut v217: R<4>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v224: R<2>;
	let mut v242: R<4>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v256: R<4>;
	let mut v257: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v275: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v272: R<2>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v14 = false;
	v18 = add64(a0, splat64(184u64 as u64));
	v19 = lda_u64(v18, v3);
	v21 = lda_u32(add64(v19, splat64(0u64 as u64)), v3);
	v22 = sub_r(v21, splat(1u32 as u32));
	v23 = lda_u64(a1, v3);
	v24 = add64(a1, splat64(36u64 as u64));
	v25 = lda_u32(v24, v3);
	v30 = lda_u32(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v3);
	v31 = add_r(a2, splat(1u32 as u32));
	v32 = lda_u64(v18, v3);
	v33 = i6b1e467a9725cc44(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v3, v32, v22);
	(v35, v36) = (v3, a2);
	'l1: loop {
		'b6: {
			v37 = any(&v35);
			if v37 {
				'b7: {
					v39 = cgt_r(v36, splat(0u32 as u32));
					v40 = v39;
					v41 = and_r(v35, v40);
					v42 = any(&v41);
					if v42 {
						v45 = lda_u64(a1, v41);
						v46 = lda_u32(v24, v41);
						v52 = lda_u32(add64(v45, cat_w(add_r(v46, mul_r(splat(4u32 as u32), sub_r(v36, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v41);
						v53 = i9ae6f86f3a388c85(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v41, a0, v33, v22, v52, v30);
						v54 = bsl_r(v41, v53, v39);
						v57 = v54;
						break 'b7;
					} else {
						v57 = v39;
						break 'b7;
					}
				}
				v58 = v57;
				v59 = and_r(v35, v58);
				v60 = any(&v59);
				if v60 {
					v63 = bsl_r(v59, sub_r(v36, splat(1u32 as u32)), v36);
					(v35, v36) = (v59, v63);
					continue 'l1;
				} else {
					(v66, v67) = (v3, v31);
					break 'b6;
				}
			} else {
				(v66, v67) = (v3, v31);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v68 = any(&v66);
				if v68 {
					'b15: {
						v70 = lda_u64(a1, v66);
						v72 = lda_u32(add64(v70, splat64(0u64 as u64)), v66);
						v73 = clt_r(v67, v72);
						v74 = v73;
						v75 = and_r(v66, v74);
						v76 = any(&v75);
						if v76 {
							v79 = lda_u64(a1, v75);
							v80 = lda_u32(v24, v75);
							v85 = lda_u32(add64(v79, cat_w(add_r(v80, mul_r(splat(4u32 as u32), v67)), R([vdupq_n_u32(0); 2]))), v75);
							v86 = i9ae6f86f3a388c85(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v75, a0, v33, v22, v85, v30);
							v87 = bsl_r(v75, v86, v73);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v73;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v66, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v67, splat(1u32 as u32)), v67);
						(v66, v67) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v36, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v67);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v119 = lda_u64(a1, v118);
							v121 = lda_u32(add64(a1, splat64(40u64 as u64)), v118);
							v126 = lda_u32(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 2]))), v118);
							v129 = and_r(v116, ceq_r(v126, splat(1u32 as u32)));
							v130 = and_r(v112, v129);
							v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v101);
							v132 = orr_r(v102, v130);
							v133 = bic_r(v112, v132);
							v134 = any(&v133);
							if v134 {
								v137 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v133, v137, v131, v132);
								continue 'l14;
							} else {
								(v105, v106) = (v132, v131);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b29: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						'b30: {
							v140 = fla((cx.fp as u64).wrapping_add(10240), 352);
							v141 = add64(a0, splat64(200u64 as u64));
							v142 = lda_u32(v141, v107);
							v144 = lda_u64(add64(a0, splat64(176u64 as u64)), v107);
							v145 = fla((cx.fp as u64).wrapping_add(41216), 352);
							v146 = fla((cx.fp as u64).wrapping_add(52480), 352);
							v147 = (l64(a0)[first(&v107) & 7] as u64);
							v149 = eq64(a0, splat64(v147 as u64));
							v150 = bic_r(v107, v149);
							v151 = any(&v150);
							if v151 {
								i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v107, a0, v142);
								v157 = fla((cx.fp as u64).wrapping_add(92672), 352);
								cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(92672), &v107, 352);
								break 'b30;
							} else {
								i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v107, v147, v142);
								v161 = fla((cx.fp as u64).wrapping_add(92672), 352);
								cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(92672), &v107, 352);
								break 'b30;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(41216), (cx.fp as u64).wrapping_add(52480), &v107, 352);
						v165 = fla((cx.fp as u64).wrapping_add(41516), 352);
						{ let i = words2(iota(0)); stj_u32(v107, v22, |j| (((cx.fp as u64).wrapping_add(41516)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v167 = fla((cx.fp as u64).wrapping_add(41392), 352);
						{ let i = words2(iota(0)); stj_u64(v107, v144, |j| (((cx.fp as u64).wrapping_add(41392)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v169 = fla((cx.fp as u64).wrapping_add(41512), 352);
						{ let i = words2(iota(0)); stj_u32(v107, v30, |j| (((cx.fp as u64).wrapping_add(41512)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(41496), 352);
						{ let i = words2(iota(0)); stj_u64(v107, v33, |j| (((cx.fp as u64).wrapping_add(41496)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v173 = fla((cx.fp as u64).wrapping_add(41504), 352);
						{ let i = words2(iota(0)); stj_u64(v107, v33, |j| (((cx.fp as u64).wrapping_add(41504)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v175 = fla((cx.fp as u64).wrapping_add(64000), 352);
						cpyb((cx.fp as u64).wrapping_add(64000), (cx.fp as u64).wrapping_add(41216), &v107, 352);
						v177 = fla((cx.fp as u64).wrapping_add(21504), 352);
						cpyb((cx.fp as u64).wrapping_add(21504), (cx.fp as u64).wrapping_add(64000), &v107, 352);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(21504), &v107, 352);
						v180 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v107, v140);
						(v182, v183, v184, v185) = (v107, v180, v105, v106);
						'l31: loop {
							'b36: {
								v186 = any(&v182);
								if v186 {
									v194 = cne_r(v183, splat(4294967295u32 as u32));
									v195 = and_r(v182, v194);
									v196 = any(&v195);
									if v196 {
										'b39: {
											v199 = lda_u32(v141, v195);
											v200 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a0, v199, v183);
											v201 = fla((cx.fp as u64).wrapping_add(40704), 80);
											v202 = (l64(a0)[first(&v195) & 7] as u64);
											v204 = eq64(a0, splat64(v202 as u64));
											v205 = bic_r(v195, v204);
											v206 = any(&v205);
											if v206 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, a0, v200);
												v210 = fla((cx.fp as u64).wrapping_add(52736), 80);
												cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v195, 80);
												break 'b39;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, v202, v200);
												v214 = fla((cx.fp as u64).wrapping_add(52736), 80);
												cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52736), &v195, 80);
												break 'b39;
											}
										}
										v217 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v195, v201, v183, v22);
										(v219, v220, v221) = (v195, v36, splat(if false { u32::MAX } else { 0 }));
										'l40: loop {
											'b45: {
												v222 = any(&v219);
												if v222 {
													v234 = clt_r(v220, v67);
													v237 = and_r(v234, ceq_r(v221, R([vdupq_n_u32(0); 2])));
													v238 = and_r(v219, v237);
													v239 = any(&v238);
													if v239 {
														'b50: {
															v242 = lda_u64(a1, v238);
															v244 = lda_u32(add64(a1, splat64(40u64 as u64)), v238);
															v245 = mul_r(splat(4u32 as u32), v220);
															v249 = lda_u32(add64(v242, cat_w(add_r(v244, v245), R([vdupq_n_u32(0); 2]))), v238);
															v250 = cne_r(v249, splat(1u32 as u32));
															v251 = v250;
															v252 = and_r(v238, v251);
															v253 = any(&v252);
															if v253 {
																v256 = lda_u64(a1, v252);
																v257 = lda_u32(v24, v252);
																v261 = lda_u32(add64(v256, cat_w(add_r(v257, v245), R([vdupq_n_u32(0); 2]))), v252);
																v262 = i9a2aa153e249a1c1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v252, a0, v261, v22);
																v264 = bsl_r(v252, eq64(v262, v217), v250);
																v267 = v264;
																break 'b50;
															} else {
																v267 = v250;
																break 'b50;
															}
														}
														v268 = bsl_r(v238, v267, v221);
														v269 = bic_r(v238, v184);
														v270 = any(&v269);
														if v270 {
															v272 = add_r(v220, splat(1u32 as u32));
															(v219, v220, v221) = (v269, v272, v268);
															continue 'l40;
														} else {
															v224 = v268;
															break 'b45;
														}
													} else {
														v224 = v221;
														break 'b45;
													}
												} else {
													v224 = v221;
													break 'b45;
												}
											}
											v225 = bic_r(v195, v184);
											v227 = ceq_r(v224, R([vdupq_n_u32(0); 2]));
											v228 = and_r(v225, v227);
											v229 = bsl_r(v228, splat(if false { u32::MAX } else { 0 }), v185);
											v230 = orr_r(v184, v228);
											v231 = bic_r(v195, v230);
											v232 = any(&v231);
											if v232 {
												v275 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v231, v140);
												(v182, v183, v184, v185) = (v231, v275, v230, v229);
												continue 'l31;
											} else {
												(v188, v189) = (v230, v229);
												break 'b36;
											}
										}
									} else {
										(v188, v189) = (v184, v185);
										break 'b36;
									}
								} else {
									(v188, v189) = (v184, v185);
									break 'b36;
								}
							}
							v190 = bic_r(v107, v188);
							v191 = bsl_r(v190, splat(if true { u32::MAX } else { 0 }), v189);
							v154 = v191;
							break 'b29;
						}
					} else {
						v154 = v106;
						break 'b29;
					}
				}
				return v154;
			}
		}
	}
}

/// `chains_finish_items`'s chunk of every lane.
pub(super) unsafe fn idd0d962d4d157dda(cx: Cx) {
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
	i73311698856e2854(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_given`, called.
pub(super) unsafe fn idd1dd62b6f6f1f09(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v141: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v213: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = i742e79d5191b0b74(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v37);
			v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v37);
			v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v60 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v62 = bsl_r(v37, cne_r(v60, v34), v35);
			v65 = v62;
			break 'b3;
		} else {
			v65 = v35;
			break 'b3;
		}
	}
	'b6: {
		v66 = v65;
		v67 = bic_r(v4, v66);
		v68 = any(&v67);
		if v68 {
			v70 = add64(a0, splat64(208u64 as u64));
			v71 = add64(a0, splat64(192u64 as u64));
			v72 = lda_u64(v71, v67);
			v73 = lda_u64(v71, v67);
			v75 = lda_u32(add64(a0, splat64(200u64 as u64)), v67);
			v77 = lda_u32(add64(v73, splat64(324u64 as u64)), v67);
			v84 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
			v85 = i2cc8f737c58f5a4f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v67, v70, v84);
			v87 = bsl_r(v67, ceq_r(v85, R([vdupq_n_u32(0); 2])), v65);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v65;
			break 'b6;
		}
	}
	'b11: {
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v96 = lda_u64(v26, v93);
			v103 = lda_u32(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
			v119 = ceq_r(v103, splat(4294967295u32 as u32));
			v120 = and_r(v93, v119);
			v121 = orr_r(v92, v120);
			v122 = bic_r(v93, v121);
			v123 = any(&v122);
			if v123 {
				(v130, v131, v132, v133) = (v122, 0u32, splat(if false { u32::MAX } else { 0 }), v121);
				'l12: loop {
					'b17: {
						v134 = any(&v130);
						if v134 {
							v141 = lda_u64(v28, v130);
							v145 = lda_u32(add64(v141, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
							v147 = clt_r(splat(v131 as u32), v145);
							v148 = and_r(v130, v147);
							v149 = any(&v148);
							if v149 {
								'b20: {
									v155 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32));
									v156 = lda_u64(v28, v148);
									v159 = lda_u32(add64(v156, cat_w(v155, R([vdupq_n_u32(0); 2]))), v148);
									v160 = ceq_r(v159, splat(3u32 as u32));
									v161 = v160;
									v162 = and_r(v148, v161);
									v163 = any(&v162);
									if v163 {
										v166 = lda_u64(v26, v162);
										v167 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v176 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v168, v34, v103, v117, and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v178 = bsl_r(v162, ne64(v167, v176), v160);
										v181 = v178;
										break 'b20;
									} else {
										v181 = v160;
										break 'b20;
									}
								}
								'b25: {
									v182 = v181;
									v183 = and_r(v148, v182);
									v184 = bsl_r(v183, splat(if false { u32::MAX } else { 0 }), v132);
									v185 = orr_r(v133, v183);
									v186 = bic_r(v148, v185);
									v187 = any(&v186);
									if v187 {
										'b26: {
											v189 = ceq_r(v159, splat(4u32 as u32));
											v191 = orr_r(v189, ceq_r(v159, splat(5u32 as u32)));
											v192 = v191;
											v193 = and_r(v186, v192);
											v194 = any(&v193);
											if v194 {
												v202 = lda_u64(v26, v193);
												v203 = i0afed3af78318ebb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v193, a0, v202, v34, v103, v117, splat(v131 as u32));
												v204 = lda_u64(v28, v193);
												v208 = lda_u32(add64(v204, cat_w(add_r(v155, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
												v209 = cat_w(v208, R([vdupq_n_u32(0); 2]));
												v213 = lda_u32(add64(v204, cat_w(add_r(v155, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
												v219 = bsl_r(v193, ne64(v203, orr_r(v209, shl64(cat_w(v213, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v191);
												v222 = v219;
												break 'b26;
											} else {
												v222 = v191;
												break 'b26;
											}
										}
										v223 = v222;
										v224 = and_r(v186, v223);
										v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v184);
										v226 = orr_r(v185, v224);
										(v197, v198) = (v226, v225);
										break 'b25;
									} else {
										(v197, v198) = (v185, v184);
										break 'b25;
									}
								}
								v199 = bic_r(v148, v197);
								v200 = any(&v199);
								if v200 {
									v228 = v131.wrapping_add(1u32);
									(v130, v131, v132, v133) = (v199, v228, v198, v197);
									continue 'l12;
								} else {
									(v136, v137) = (v197, v198);
									break 'b17;
								}
							} else {
								(v136, v137) = (v133, v132);
								break 'b17;
							}
						} else {
							(v136, v137) = (v133, v132);
							break 'b17;
						}
					}
					v138 = bic_r(v122, v136);
					v139 = bsl_r(v138, splat(if true { u32::MAX } else { 0 }), v137);
					v126 = v139;
					break 'b11;
				}
			} else {
				v126 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v126 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v126;
}

/// `atom_hash`, called.
pub(super) unsafe fn idd2f8be3a4c1d931(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v12 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = ib9ef3be3f03b100c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `probe_cmp`, called.
pub(super) unsafe fn idd37822f4da55e09(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = iefc90873eb621fc6(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `runs_index`, called.
pub(super) unsafe fn idd52bda4627cb907(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v124: u64;
	let mut v179: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v188: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v144: R<2>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v157: u64;
	let mut v215: u32;
	let mut v298: u64;
	let mut v300: R<2>;
	let mut v164: u32;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: u8;
	let mut v223: bool;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v304: R<4>;
	let mut v305: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v317: R<2>;
	let mut v234: R<2>;
	let mut v240: R<2>;
	let mut v238: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: u64;
	let mut v250: u64;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: R<2>;
	let mut v260: u64;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v267: R<2>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v277: R<2>;
	let mut v280: u64;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v287: R<2>;
	let mut v290: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v38 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = and_r((lo::<2, 4>(v38)), splat(v44 as u32));
	(v48, v49, v50, v51) = (v18, v46, splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v55 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v48); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let a = at(0u64.wrapping_add((v42 as u64)), v49, 4); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = iebd1136bc6127476(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v103 = mul_r(splat(4u32 as u32), a1);
				v104 = cat_w(v103, R([vdupq_n_u32(0); 2]));
				{ let i = words2(v103); stj_u32(v18, v96, |j| ((0u64.wrapping_add((v102 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v135 = (v124 as u64);
											v136 = a0.wrapping_add(v135);
											v137 = if338e60b710b9b91(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v110, a0, a1, v119);
											v144 = and_r((lo::<2, 4>(shr64(mul64(v137, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v44 as u32));
											v147 = add64(splat64(v136 as u64), mul64(cat_w(v144, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v149 = { let a = at(0u64.wrapping_add((v136 as u64)), v144, 4); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v110); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v150 = (v135 as u64);
											v157 = v150.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
											{ let i = words2(v103); stj_u32(v110, v149, |j| ((0u64.wrapping_add((v157 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v164 = v119.wrapping_add(1u32);
									if v111 {
										if ((v164 < v114)) {
											v119 = v164;
											continue 'l19;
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
					} else {
						break 'b14;
					}
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					v173 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v174 = and_r(v18, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v175 {
							if ((0u32 < v179)) {
								v215 = 0u32;
								'l36: loop {
									'b44: {
										v216 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v174, splat64(a0 as u64), a1, splat(v215 as u32));
										v217 = v216;
										v221 = (((a0.wrapping_add(((376u32.wrapping_add(v215) as u64))) as u64)) as *const u8).read_unaligned();
										v223 = (((v221 as u32)) == 1u32);
										v224 = v217;
										v226 = eor_r(v224, splat64(9223372036854775808u64 as u64));
										if v223 {
											v234 = lo::<2, 4>(v226);
											v240 = v234;
											break 'b44;
										} else {
											v238 = eor_r(((lo::<2, 4>(v224))), splat(2147483648u32 as u32));
											v240 = v238;
											break 'b44;
										}
									}
									'b47: {
										if v223 {
											v243 = lo::<2, 4>(shr64(v226, (32u64 as u32) % 64));
											v246 = v243;
											break 'b47;
										} else {
											v246 = splat(0u32 as u32);
											break 'b47;
										}
									}
									'b50: {
										v247 = a0.wrapping_add(776u64);
										v250 = v247.wrapping_add(((16u32.wrapping_mul(v215) as u64)));
										v251 = { let a = [(v250 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v253 = clt_r(v240, v251);
										v254 = and_r(v174, v253);
										v255 = any(&v254);
										if v255 {
											{ let b = bits(&v254); let xs = words2(v240); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v250 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v260 = v250.wrapping_add(4u64);
										v261 = { let a = [(v260 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v263 = cgt_r(v240, v261);
										v264 = and_r(v174, v263);
										v265 = any(&v264);
										if v265 {
											{ let b = bits(&v264); let xs = words2(v240); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v260 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v270 = v250.wrapping_add(8u64);
										v271 = { let a = [(v270 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v273 = clt_r(v246, v271);
										v274 = and_r(v174, v273);
										v275 = any(&v274);
										if v275 {
											{ let b = bits(&v274); let xs = words2(v246); let mut t = u32::MAX; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.min(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v270 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v280 = v250.wrapping_add(12u64);
										v281 = { let a = [(v280 as u64); 8]; let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v174); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v283 = cgt_r(v246, v281);
										v284 = and_r(v174, v283);
										v285 = any(&v284);
										if v285 {
											{ let b = bits(&v284); let xs = words2(v246); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v175 {
										v290 = v215.wrapping_add(1u32);
										if v175 {
											if ((v290 < v179)) {
												v215 = v290;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v183 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v185 = a0.wrapping_add(((v183 as u64)));
					v188 = add64(splat64(v185 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v190 = { let a = at(0u64.wrapping_add((v185 as u64)), v96, 4); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v193 = v190;
					v194 = ceq_r(v193, splat((0i64 as i32) as u32));
					v197 = and_r(v194, cne_r(a2, splat((0i64 as i32) as u32)));
					v198 = bic_r(v18, v197);
					v199 = bsl_r(v198, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v200 = cne_r(v193, splat((0i64 as i32) as u32));
					v204 = and_r(v200, ceq_r(add_r(v193, a2), splat((0i64 as i32) as u32)));
					v205 = bic_r(v18, v204);
					v209 = sub_r(v199, bsl_r(v205, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v211 = cne_r(v209, splat((0i64 as i32) as u32));
					v212 = and_r(v18, v211);
					v213 = any(&v212);
					if v213 {
						v298 = a0.wrapping_add(644u64);
						{ let a = [(v298 as u64); 8]; let xs = words2(v209); let ys = [0; 8]; let b = bits(&v212); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v304 = mul64(v38, sx64(a2));
				v305 = a0.wrapping_add(636u64);
				v306 = lo::<2, 4>(v304);
				v307 = { let a = [(v305 as u64); 8]; let xs = words2(v306); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v310 = clt_r(add_r(v307, v306), v307);
				v311 = bic_r(v18, v310);
				v312 = bsl_r(v311, splat(0u32 as u32), splat(1u32 as u32));
				v313 = a0.wrapping_add(640u64);
				{ let a = [(v313 as u64); 8]; let xs = words2(add_r((lo::<2, 4>(shr64(v304, (32u64 as u32) % 64))), v312)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn idd5a8d59e0a96789(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v110: R<2>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<2>;
	let mut v123: R<4>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 2])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words2(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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

/// `clif_rows_at`, called.
pub(super) unsafe fn idd811de641ee87f7(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v12 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = lda_u32(add64(a0, cat_w(v13, R([vdupq_n_u32(0); 2]))), v1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i2438a872eb476190(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `wv_outputs`, called.
pub(super) unsafe fn iddcda6492aa9f250(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v92: R<4>;
	let mut v94: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v144: R<4>;
	let mut v148: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v182: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v183: R<2>;
	let mut v237: bool;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v239: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v264: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v286: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v40 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v6);
		v41 = ceq_r(v40, splat(6u32 as u32));
		v44 = orr_r(v41, ceq_r(v40, splat(8u32 as u32)));
		v45 = and_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			v49 = ne64(a11, splat64(0u64 as u64));
			v50 = and_r(v45, v49);
			v51 = any(&v50);
			if v51 {
				ief540ceddeb6e2bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v50, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
				(v54, v55) = (v45, 1u32);
				break 'b5;
			} else {
				(v54, v55) = (v45, 1u32);
				break 'b5;
			}
		} else {
			(v54, v55) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			'b11: {
				v62 = add64(a7, splat64(324u64 as u64));
				v63 = lda_u32(v62, v56);
				v70 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
				v72 = lda_u32(add64(a1, splat64(488u64 as u64)), v56);
				v77 = lda_u32(add64(a1, cat_w(add_r(v72, mul_r(splat(4u32 as u32), v70)), R([vdupq_n_u32(0); 2]))), v56);
				v81 = lda_u32(add64(a1, cat_w(add_r(v77, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
				v83 = cne_r(v81, splat(0u32 as u32));
				v84 = and_r(v56, v83);
				v85 = any(&v84);
				if v85 {
					v90 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), l64(a0), &v84, 176);
					v92 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words2(iota(0)); stj_u64(v84, a1, |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v94 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words2(iota(0)); stj_u64(v84, a4, |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v96 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words2(iota(0)); stj_u64(v84, a7, |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v98 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words2(iota(0)); stj_u32(v84, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), l64(a6), &v84, 48);
					v102 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v84, 256);
					v104 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v84, 256);
					v106 = i9eeb126890d02064(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v84, v104, a5, a9, a11, a12);
					v107 = bsl_r(v84, v106, splat(v55 as u32));
					v108 = orr_r(v54, v84);
					(v111, v112) = (v108, v107);
					break 'b11;
				} else {
					(v111, v112) = (v54, splat(v55 as u32));
					break 'b11;
				}
			}
			v113 = bic_r(v56, v111);
			v114 = any(&v113);
			if v114 {
				'b16: {
					v116 = lda_u32(v62, v113);
					v123 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v116, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v113);
					v124 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v125 = fla((cx.fp as u64).wrapping_add(23808), 168);
					v126 = (l64(a0)[first(&v113) & 7] as u64);
					v128 = eq64(a0, splat64(v126 as u64));
					v129 = bic_r(v113, v128);
					v130 = (l64(a2)[first(&v113) & 7] as u64);
					v132 = eq64(a2, splat64(v130 as u64));
					v133 = bic_r(v113, v132);
					v134 = orr_r(v129, v133);
					v135 = (l64(a3)[first(&v113) & 7] as u64);
					v137 = eq64(a3, splat64(v135 as u64));
					v138 = bic_r(v113, v137);
					v139 = orr_r(v134, v138);
					v140 = any(&v139);
					if v140 {
						i92327abeb9b1f155(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, a0, a2, v123, a3);
						v144 = fla((cx.fp as u64).wrapping_add(43520), 168);
						cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v113, 168);
						break 'b16;
					} else {
						ibd7110fae0c3e100(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, v126, v130, v123, v135);
						v148 = fla((cx.fp as u64).wrapping_add(43520), 168);
						cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v113, 168);
						break 'b16;
					}
				}
				'b19: {
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v113, 168);
					v158 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v123), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v113);
					v159 = v158;
					if ((a10 == 1u32)) {
						break 'b19;
					} else {
						if ((a10 == 2u32)) {
							break 'b19;
						} else {
							if v114 {
								'b33: {
									if ((a10 == 3u32)) {
										v220 = i41f88828936c03c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, a1, v124, v159, a7, a8, a9);
										v221 = lo::<2, 4>(v220);
										v223 = lo::<2, 4>(shr64(v220, (32u64 as u32) % 64));
										v224 = ie534b0150bce84ea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, v124, v223, v221);
										(v233, v234, v235, v236) = (v113, v224, splat(if false { u32::MAX } else { 0 }), v20);
										'l32: loop {
											'b45: {
												v237 = any(&v233);
												if v237 {
													v242 = cne_r(v234, splat(4294967295u32 as u32));
													v243 = and_r(v233, v242);
													v244 = any(&v243);
													if v244 {
														v247 = ic370623c1d5e9d9b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v243, a1, v124, v159, a7, a8, a9, v234);
														v248 = v247;
														v249 = and_r(v243, v248);
														v250 = bsl_r(v249, splat(if true { u32::MAX } else { 0 }), v235);
														v251 = orr_r(v236, v249);
														v252 = bic_r(v243, v251);
														v253 = bic_r(v252, v111);
														v254 = any(&v253);
														if v254 {
															v257 = i809819079a687442(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v253, v124, v223, v221, v234);
															(v233, v234, v235, v236) = (v253, v257, v250, v251);
															continue 'l32;
														} else {
															v239 = v250;
															break 'b45;
														}
													} else {
														v239 = v235;
														break 'b45;
													}
												} else {
													v239 = v235;
													break 'b45;
												}
											}
											if v114 {
												v260 = and_r(v239, splat(1));
												v264 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v113);
												v270 = cne_r(v260, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v264.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v271 = bic_r(v113, v270);
												v272 = bsl_r(v271, splat(0u32 as u32), splat(1u32 as u32));
												v231 = v272;
												break 'b33;
											} else {
												v231 = splat(0u32 as u32);
												break 'b33;
											}
										}
									} else {
										v226 = i8830cafcf5c7d086(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, a1, v124, v159, a7, a8, a9);
										v227 = v226;
										v228 = bic_r(v113, v227);
										v229 = bsl_r(v228, splat(0u32 as u32), splat(1u32 as u32));
										v231 = v229;
										break 'b33;
									}
								}
								if v114 {
									'b55: {
										v275 = ceq_r(v231, splat(1u32 as u32));
										v278 = and_r(v275, ne64(a11, splat64(0u64 as u64)));
										v279 = and_r(v113, v278);
										v280 = any(&v279);
										if v280 {
											ief540ceddeb6e2bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v279, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
											break 'b55;
										} else {
											break 'b55;
										}
									}
									v286 = bsl_r(v113, v231, v112);
									v88 = v286;
									break 'b10;
								} else {
									v88 = v112;
									break 'b10;
								}
							} else {
								v88 = v112;
								break 'b10;
							}
						}
					}
				}
				v165 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v113);
				v166 = i41f88828936c03c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, a1, v124, v159, a7, a8, a9);
				v167 = lo::<2, 4>(v166);
				v169 = lo::<2, 4>(shr64(v166, (32u64 as u32) % 64));
				v170 = ie534b0150bce84ea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v113, v124, v169, v167);
				(v177, v178, v179) = (v113, v170, splat(0u32 as u32));
				'l22: loop {
					'b31: {
						v180 = any(&v177);
						if v180 {
							v186 = cne_r(v178, splat(4294967295u32 as u32));
							v187 = and_r(v177, v186);
							v188 = any(&v187);
							if v188 {
								'b42: {
									v191 = ic370623c1d5e9d9b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v187, a1, v124, v159, a7, a8, a9, v178);
									v192 = v191;
									v193 = and_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										'b48: {
											v198 = ne64(a11, splat64(0u64 as u64));
											v199 = and_r(v193, v198);
											v200 = any(&v199);
											if v200 {
												ief540ceddeb6e2bf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v199, a7, a8, a11, add_r(a12, v179), splat((1i64 as i32) as u32), v165, v178);
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v212 = bsl_r(v193, add_r(v179, splat(1u32 as u32)), v179);
										v203 = v212;
										break 'b42;
									} else {
										v203 = v179;
										break 'b42;
									}
								}
								v204 = bic_r(v187, v111);
								v205 = any(&v204);
								if v205 {
									v214 = i809819079a687442(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v204, v124, v169, v167, v178);
									(v177, v178, v179) = (v204, v214, v203);
									continue 'l22;
								} else {
									v182 = v203;
									break 'b31;
								}
							} else {
								v182 = v179;
								break 'b31;
							}
						} else {
							v182 = v179;
							break 'b31;
						}
					}
					v183 = bsl_r(v113, v182, v112);
					v88 = v183;
					break 'b10;
				}
			} else {
				v88 = v112;
				break 'b10;
			}
		} else {
			v88 = splat(v55 as u32);
			break 'b10;
		}
	}
	return v88;
}

/// `wv_rhead`, called.
pub(super) unsafe fn ide60d1f50b78fb3d(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 48);
				v46 = (cx.fp as u64).wrapping_add(9760);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(9764);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i621eb1366089a0b3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

