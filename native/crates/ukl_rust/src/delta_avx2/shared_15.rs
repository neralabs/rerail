//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f4e4fac0c259e26(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<1>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<1>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<1>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<1>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<1>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<1>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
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
					v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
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
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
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
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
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
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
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
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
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
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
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
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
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
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words1(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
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
				v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words1(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f9372eb7163bd8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v32: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v40: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v61: u32;
	let mut v66: u32;
	let mut v68: u64;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v96: u32;
	v3 = k;
	v13 = and_r(a1, splat(7));
	v14 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v15 = a2.checked_div(8u32).unwrap_or(0);
	(v17, v18) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v19 = i9c7478b35794af6d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v17, v18);
			v21 = cge_r(v13, splat(v18 as u32));
			v22 = and_r(v3, v21);
			v24 = bsl_w(v22, add64(v17, v19), v17);
			v25 = any(&v3);
			if v25 {
				v32 = v18.wrapping_shl(1u32 as u32);
				if v25 {
					if ((v32 < 8u32)) {
						(v17, v18) = (v24, v32);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v28 = ceq_r(v13, splat(7u32 as u32));
			v29 = and_r(v3, v28);
			v30 = any(&v29);
			if v30 {
				v40 = mul_r(splat(2u32 as u32), v14);
				v43 = add64(splat64(a3 as u64), mul64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v40); stj_u32(v29, (lo::<1, 2>(v24)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v46 = add_r(v40, splat(1u32 as u32));
				v49 = add64(splat64(a3 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let i = words1(v46); stj_u32(v29, (lo::<1, 2>(shr64(v24, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v15)) {
				(v58, v59, v60) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v61 = 2u32.wrapping_mul(v58);
					v66 = (((a3.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v68 = ((v66 as u64)).wrapping_shl(32u64 as u32);
					v72 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v74 = (v68 | ((v72 as u64)));
					v76 = clt_r(splat(v58 as u32), v14);
					v77 = bic_r(v3, v76);
					v79 = add64(v59, bsl_w(v77, splat64(0u64 as u64), splat64(v74 as u64)));
					v80 = v60.wrapping_add(v74);
					if v25 {
						v96 = v58.wrapping_add(1u32);
						if v25 {
							if ((v96 < v15)) {
								(v58, v59, v60) = (v96, v79, v80);
								continue 'l14;
							} else {
								(v82, v83) = (v79, v80);
								break 'b15;
							}
						} else {
							(v82, v83) = (v79, v80);
							break 'b15;
						}
					} else {
						(v82, v83) = (v79, v80);
						break 'b15;
					}
				}
			} else {
				(v82, v83) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v85 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words1(iota(0)); stj_u64(v3, sub64(add64(v82, v24), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v89 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(v83 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `po_subset`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fc6341965207e20(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23) = (v2, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v27 = clt_r(v22, a2);
					v28 = and_r(v21, v27);
					v29 = any(&v28);
					if v29 {
						v36 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), v22), R([vdupq_n_u32(0); 1]))), v28);
						v41 = ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v42 = and_r(v28, v41);
						v45 = bsl_r(v42, orr_r(v23, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), v23);
						if v29 {
							v49 = bsl_r(v28, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v28, v49, v45);
							continue 'l3;
						} else {
							v19 = v45;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i7f5f1aef27173f59(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10, a1, a2, a3);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `wv_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3016e3d78e169d79(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	v1 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6656), 176);
	v17 = mul_r(splat(8u32 as u32), a2);
	v23 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v25 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v23)));
	v31 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v39 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v37)));
	v45 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v51 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v17, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v59 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, (lo::<1, 2>(v57)));
	v60 = fla((cx.fp as u64).wrapping_add(25344), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v25, v31), |j| (((cx.fp as u64).wrapping_add(25344)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v64 = fla((cx.fp as u64).wrapping_add(25352), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v39, v45), |j| (((cx.fp as u64).wrapping_add(25352)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(25360), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v59, |j| (((cx.fp as u64).wrapping_add(25360)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(25368), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64).wrapping_add(25368)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = fla((cx.fp as u64).wrapping_add(25376), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(25376)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v74 = ld_u64(((cx.fp as u64).wrapping_add(25352)) as *const u8, iota(0), 176);
	id8e2404e305d18e2(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v1, v74, v51, add64(v60, splat64(40u64 as u64)));
	v77 = fla((cx.fp as u64).wrapping_add(31232), 176);
	cpyb((cx.fp as u64).wrapping_add(31232), (cx.fp as u64).wrapping_add(25344), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(31232), &v1, 176);
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(12288), &v1, 176);
	v82 = fla((cx.fp as u64).wrapping_add(6688), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a4, |j| (((cx.fp as u64).wrapping_add(6688)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v84 = fla((cx.fp as u64).wrapping_add(17920), 176);
	cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(6656), &v1, 176);
	return ;
}

/// `po_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i30311be8ba47c262(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v119: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	v1 = k;
	v14 = i25053082972f322e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
	sta_u32(a4, v1, splat(1u32 as u32));
	v16 = fla((cx.fp as u64).wrapping_add(10752), 4);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v19, v20, v21, v22) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v38 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
				v39 = clt_r(v38, v14);
				v40 = v39;
				v41 = and_r(v19, v40);
				v42 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
				v45 = and_r(v39, clt_r(v42, splat(16u32 as u32)));
				v46 = and_r(v19, v45);
				v47 = any(&v46);
				if v47 {
					'b13: {
						v50 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						v51 = fla((cx.fp as u64).wrapping_add(11008), 8);
						v52 = (((cx.fp as u64).wrapping_add(10752).wrapping_add(first(&v46) as u64 * 4)) as *const u32).read_unaligned();
						v53 = i32a4f5c809e6dc9d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, a0, a1, a2, v52, v51);
						v54 = ceq_r(v53, splat(4u32 as u32));
						v57 = orr_r(v54, ceq_r(v53, splat(5u32 as u32)));
						v58 = and_r(v46, v57);
						v59 = bic_r(v46, v57);
						v60 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						v63 = bsl_r(v58, orr_r(v20, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), v20);
						v64 = any(&v59);
						if v64 {
							'b16: {
								v67 = ceq_r(v53, splat(1u32 as u32));
								v68 = v67;
								v69 = and_r(v59, v68);
								v70 = any(&v69);
								if v70 {
									v77 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
									v78 = i156f11405f04a4eb(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v69, a0, a1, v77, a3);
									v79 = bsl_r(v69, v78, v67);
									v82 = v79;
									break 'b16;
								} else {
									v82 = v67;
									break 'b16;
								}
							}
							v83 = v82;
							v84 = and_r(v59, v83);
							v85 = bic_r(v59, v83);
							v86 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
							v89 = bsl_r(v84, orr_r(v63, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v86.0[r], vdupq_n_u32(31))))))), v63);
							v90 = any(&v85);
							if v90 {
								'b24: {
									v92 = and_r(v85, v68);
									v93 = bic_r(v85, v68);
									v94 = any(&v92);
									if v94 {
										sta_u32(a4, v92, splat(0u32 as u32));
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v101 = ceq_r(v53, splat(6u32 as u32));
								v102 = and_r(v93, v101);
								v103 = bic_r(v93, v101);
								v104 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
								v107 = bsl_r(v102, orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v104.0[r], vdupq_n_u32(31))))))), v21);
								v108 = ceq_r(v53, splat(0u32 as u32));
								v109 = v108;
								v110 = and_r(v103, v109);
								v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
								v115 = and_r(v108, clt_r(add_r(v111, splat(1u32 as u32)), v14));
								v116 = and_r(v103, v115);
								v117 = bsl_r(v116, splat(1u32 as u32), v22);
								(v73, v74, v75) = (v89, v107, v117);
								break 'b13;
							} else {
								(v73, v74, v75) = (v89, v21, v22);
								break 'b13;
							}
						} else {
							(v73, v74, v75) = (v63, v21, v22);
							break 'b13;
						}
					}
					if v47 {
						v119 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						{ let i = words1(iota(0)); stj_u32(v46, add_r(v119, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v19, v20, v21, v22) = (v46, v73, v74, v75);
						continue 'l1;
					} else {
						(v25, v26, v27) = (v75, v73, v74);
						break 'b6;
					}
				} else {
					(v25, v26, v27) = (v22, v20, v21);
					break 'b6;
				}
			} else {
				(v25, v26, v27) = (v22, v20, v21);
				break 'b6;
			}
		}
		v28 = i58b50e3fc5a70676(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
		v29 = lda_u64(a1, v1);
		v31 = lda_u32(add64(v29, splat64(440u64 as u64)), v1);
		v34 = eq64(v28, cat_w(v31, R([vdupq_n_u32(0); 1])));
		v35 = and_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b19: {
				v124 = ceq_r(v25, splat(0u32 as u32));
				v125 = v124;
				v126 = and_r(v35, v125);
				v127 = any(&v126);
				if v127 {
					v130 = lda_u64(a1, v126);
					v131 = ic98319bcfe9c402d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v126, a0, a1, a2);
					v132 = i2568d2c57ccccd57(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v126, v130, v131, v14, v26, v27, v16);
					v134 = bsl_r(v126, cne_r(v132, splat(4294967295u32 as u32)), v124);
					v137 = v134;
					break 'b19;
				} else {
					v137 = v124;
					break 'b19;
				}
			}
			v138 = v137;
			v139 = bic_r(v35, v138);
			sta_u32(a4, v35, bsl_r(v139, splat(0u32 as u32), splat(1u32 as u32)));
			return v26;
		} else {
			return v26;
		}
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i307e9a43d62835a3(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = i24f9c0e9f43aaf30(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, mul_r(a3, splat(776u32 as u32))), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = i4f2823da95cfe187(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `enc_form`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3111462fb6eaa0d4(cx: Cx, k: R<1>, a0: u32, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = sar64(a1, ((18i64 as i64) as u32) % 64);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = and_r(a1, splat64((262143i64 as i64) as u64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = a1;
						v29 = sub64(v26, a2);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = sar64(a1, ((18i64 as i64) as u32) % 64);
							v38 = sub64(v34, sar64(a2, ((18i64 as i64) as u32) % 64));
							v16 = v38;
							break 'b3;
						} else {
							v40 = and_r(a1, splat64((262143i64 as i64) as u64));
							v42 = sub64(v40, and_r(a2, splat64((262143i64 as i64) as u64)));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `replace_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31275bc5a359e425(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v39: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v40: bool;
	let mut v46: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v74: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v89: R<1>;
	let mut v78: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v81: R<1>;
	let mut v108: R<1>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v125: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v144: R<1>;
	let mut v183: u32;
	let mut v184: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v180: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: u32;
	'b3: {
		v3 = k;
		v18 = 0u32;
		v20 = (((a1 as u64)) as *const u64).read_unaligned();
		v22 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v29 = (v20 as u32);
		v30 = (v22 != 0u32);
		if v30 {
			v39 = 0u32;
			break 'b3;
		} else {
			v34 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v34 < v36)) {
				v39 = v34;
				break 'b3;
			} else {
				v39 = v36;
				break 'b3;
			}
		}
	}
	'b8: {
		v40 = (v24 != 0u32);
		if v40 {
			v46 = v40;
			break 'b8;
		} else {
			v46 = v30;
			break 'b8;
		}
	}
	'b11: {
		if v46 {
			v48 = (v29 != 4294967295u32);
			v51 = v48;
			break 'b11;
		} else {
			v51 = v46;
			break 'b11;
		}
	}
	'b14: {
		if v51 {
			v53 = i721ac3fb850bcf6c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, a0, v29);
			v56 = v53;
			break 'b14;
		} else {
			v56 = splat(0u32 as u32);
			break 'b14;
		}
	}
	(v58, v59, v60) = (v3, a4, splat(0u32 as u32));
	'l15: loop {
		'b20: {
			v61 = any(&v58);
			if v61 {
				v64 = clt_r(v59, v56);
				v65 = and_r(v58, v64);
				v66 = any(&v65);
				if v66 {
					'b25: {
						if v30 {
							v72 = i72f4ef003791f918(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v65, a0, v29, v59, a2, v26, v22.wrapping_sub(1u32), 0u64, 0u32);
							v76 = v72;
							break 'b25;
						} else {
							v74 = i1409d908ee1dfccc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v65, a0, v29, v59, a2, v26, 0u64, 0u32);
							v76 = v74;
							break 'b25;
						}
					}
					v78 = bsl_r(v65, add_r(v60, v76), v60);
					if v66 {
						v81 = bsl_r(v65, add_r(v59, splat(a5 as u32)), v59);
						(v58, v59, v60) = (v65, v81, v78);
						continue 'l15;
					} else {
						(v84, v85, v86) = (v3, a4, v78);
						break 'b20;
					}
				} else {
					(v84, v85, v86) = (v3, a4, v60);
					break 'b20;
				}
			} else {
				(v84, v85, v86) = (v3, a4, v60);
				break 'b20;
			}
		}
		'l20: loop {
			'b28: {
				v87 = any(&v84);
				if v87 {
					v97 = clt_r(v85, splat(v39 as u32));
					v98 = and_r(v84, v97);
					v99 = any(&v98);
					if v99 {
						v102 = i9b237d4964316726(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v98, a0, v29, a2, v85, v26, v28, 0u64, 0u32);
						v104 = bsl_r(v98, add_r(v86, v102), v86);
						if v99 {
							v108 = bsl_r(v98, add_r(v85, splat(a5 as u32)), v85);
							(v84, v85, v86) = (v98, v108, v104);
							continue 'l20;
						} else {
							v89 = v104;
							break 'b28;
						}
					} else {
						v89 = v86;
						break 'b28;
					}
				} else {
					v89 = v86;
					break 'b28;
				}
			}
			'b35: {
				v90 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v89, a4, a5, a6);
				v92 = ceq_r(a4, splat(0u32 as u32));
				v93 = and_r(v3, v92);
				v94 = any(&v93);
				if v94 {
					v111 = a7.wrapping_add(0u64);
					v112 = ie3bb0a52dd84dcdd(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v93, a3, v90);
					(((v111 as u64)) as *mut u32).write_unaligned((words1(v112)[last(&v93)] as u32));
					break 'b35;
				} else {
					break 'b35;
				}
			}
			v118 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(v120, v121, v122) = (v3, splat(0u32 as u32), splat(0u32 as u32));
			'l36: loop {
				'b41: {
					v123 = any(&v120);
					if v123 {
						v129 = clt_r(v121, v56);
						v130 = and_r(v120, v129);
						v131 = any(&v130);
						if v131 {
							'b48: {
								v134 = add_r(v121, a4);
								v136 = clt_r(v134, v56);
								v137 = and_r(v130, v136);
								v138 = bic_r(v130, v136);
								v139 = any(&v137);
								if v139 {
									if v30 {
										v160 = i72f4ef003791f918(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, v29, v134, a2, v26, v22.wrapping_sub(1u32), 0u64, 0u32);
										v144 = v160;
										break 'b48;
									} else {
										v162 = i1409d908ee1dfccc(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v137, a0, v29, v134, a2, v26, 0u64, 0u32);
										v144 = v162;
										break 'b48;
									}
								} else {
									v144 = splat(v18 as u32);
									break 'b48;
								}
							}
							'b56: {
								v145 = bsl_r(v138, splat(0u32 as u32), v144);
								v146 = fla((cx.fp as u64).wrapping_add(10496), 8);
								v147 = fla((cx.fp as u64).wrapping_add(10752), 8);
								icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v130, v145, a4, a5, a6);
								v149 = fla((cx.fp as u64).wrapping_add(14848), 8);
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v130, 8);
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v130, 8);
								v152 = cne_r(v145, splat(0u32 as u32));
								v155 = and_r(v152, splat(if ((v118 != 4294967295u32)) { u32::MAX } else { 0 }));
								v156 = and_r(v130, v155);
								v157 = any(&v156);
								if v157 {
									v164 = add_r(splat(v118 as u32), v122);
									v165 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
									v166 = add_r(v164, v165);
									if v30 {
										v175 = ie420e286e2767377(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v156, a0, v29, v134, a2, v26, v22.wrapping_sub(1u32), a3, v166);
										break 'b56;
									} else {
										v177 = i8ab3acfff0aefeed(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v156, a0, v29, v134, a2, v26, a3, v166);
										break 'b56;
									}
								} else {
									break 'b56;
								}
							}
							v169 = fla((cx.fp as u64).wrapping_add(10500), 8);
							v170 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
							v172 = bsl_r(v130, add_r(v122, v170), v122);
							if v131 {
								v180 = bsl_r(v130, add_r(v121, splat(a5 as u32)), v121);
								(v120, v121, v122) = (v130, v180, v172);
								continue 'l36;
							} else {
								v125 = v172;
								break 'b41;
							}
						} else {
							v125 = v122;
							break 'b41;
						}
					} else {
						v125 = v122;
						break 'b41;
					}
				}
				if ((0u32 < v39)) {
					(v183, v184) = (0u32, v125);
					'l49: loop {
						'b57: {
							v185 = add_r(splat(v183 as u32), a4);
							v187 = clt_r(v185, splat(v39 as u32));
							v188 = and_r(v3, v187);
							v189 = bic_r(v3, v187);
							v190 = any(&v188);
							if v190 {
								v194 = i9b237d4964316726(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v188, a0, v29, a2, v185, v26, v28, 0u64, 0u32);
								v197 = v194;
								break 'b57;
							} else {
								v197 = splat(v18 as u32);
								break 'b57;
							}
						}
						'b62: {
							v198 = bsl_r(v189, splat(0u32 as u32), v197);
							v199 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v200 = fla((cx.fp as u64).wrapping_add(10752), 8);
							icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v198, a4, a5, a6);
							v202 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v205 = cne_r(v198, splat(0u32 as u32));
							v208 = and_r(v205, splat(if ((v118 != 4294967295u32)) { u32::MAX } else { 0 }));
							v209 = and_r(v3, v208);
							v210 = any(&v209);
							if v210 {
								v212 = add_r(splat(v118 as u32), v184);
								v213 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v215 = id08741965857761f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v209, a0, v29, a2, v185, v26, v28, a3, add_r(v212, v213));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v218 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v219 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v220 = add_r(v184, v219);
						v221 = any(&v3);
						if v221 {
							v223 = v183.wrapping_add(a5);
							if v221 {
								if ((v223 < v39)) {
									(v183, v184) = (v223, v220);
									continue 'l49;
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

/// `po_estimate`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i314048b0adeb1530(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v21: u32;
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
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v164: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v155: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v166: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v167: R<2>;
	let mut v115: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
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
	let mut v207: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	'b3: {
		v3 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = i1fb9c5a2a91658b1(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
		(((a6 as u64)) as *mut u32).write_unaligned(3u32);
		v25 = ceq_r(a4, splat(0u32 as u32));
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v29 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v26, a5, 65536u64);
			(v32, v33) = (v26, v29);
			break 'b3;
		} else {
			(v32, v33) = (v13, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b7: {
		v34 = bic_r(v3, v32);
		v35 = any(&v34);
		if v35 {
			(v41, v42, v43, v44, v45, v46, v47) = (v34, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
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
										v72 = fla((cx.fp as u64).wrapping_add(11776), 8);
										v73 = (words1(v42)[first(&v68) & 7] as u32);
										v74 = i32a4f5c809e6dc9d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), splat64(a1 as u64), a2, v73, v72);
										v75 = fla((cx.fp as u64).wrapping_add(13056), 24);
										i77b32e5966cad65d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v68, splat64(a0 as u64), a3, v73, v75);
										v77 = ceq_r(v74, splat(4u32 as u32));
										v79 = orr_r(v77, ceq_r(v74, splat(5u32 as u32)));
										v80 = v79;
										v81 = and_r(v68, v80);
										v82 = any(&v81);
										if v82 {
											v93 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
											v94 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v95 = (words1(v42)[first(&v81) & 7] as u32);
											v96 = i458d0f7a9fef511e(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v81, splat64(a0 as u64), a3, v95, v93, v94);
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
											v106 = fla((cx.fp as u64).wrapping_add(12288), 8);
											v107 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
											v108 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v102, v107, 65536u64);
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
												v117 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
												v119 = eq64(v117, splat64(0u64 as u64));
												v120 = and_r(v103, v119);
												v121 = bic_r(v103, v119);
												v122 = any(&v120);
												if v122 {
													v136 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, a5, 65536u64);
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
												v145 = fla((cx.fp as u64).wrapping_add(13072), 24);
												v146 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
												v147 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v121, v146, 65536u64);
												v148 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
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
					(v161, v162, v163) = (v34, splat(0u32 as u32), v50);
					'l20: loop {
						'b30: {
							v164 = any(&v161);
							if v164 {
								v169 = clt_r(v162, v22);
								v172 = and_r(v169, clt_r(v162, splat(16u32 as u32)));
								v173 = and_r(v161, v172);
								v174 = any(&v173);
								if v174 {
									'b36: {
										v179 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v162.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v182 = orr_r(v179, ceq_r(v162, v52));
										v183 = and_r(v173, v182);
										v184 = bic_r(v173, v183);
										v185 = bic_r(v184, v32);
										v186 = any(&v185);
										if v186 {
											v189 = fla((cx.fp as u64).wrapping_add(11776), 24);
											v190 = (words1(v162)[first(&v185) & 7] as u32);
											i77b32e5966cad65d(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, splat64(a0 as u64), a3, v190, v189);
											v192 = fla((cx.fp as u64).wrapping_add(11784), 24);
											v193 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
											v195 = lt64(splat64(1u64 as u64), v193);
											v196 = bic_r(v185, v195);
											v197 = bsl_w(v196, splat64(1u64 as u64), v193);
											v199 = bsl_w(v185, bsl_w(v185, { let w0 = l64(v163); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v163);
											v202 = v199;
											break 'b36;
										} else {
											v202 = v163;
											break 'b36;
										}
									}
									v203 = bic_r(v173, v32);
									v204 = any(&v203);
									if v204 {
										v207 = bsl_r(v203, add_r(v162, splat(1u32 as u32)), v162);
										(v161, v162, v163) = (v203, v207, v202);
										continue 'l20;
									} else {
										v166 = v202;
										break 'b30;
									}
								} else {
									v166 = v163;
									break 'b30;
								}
							} else {
								v166 = v163;
								break 'b30;
							}
						}
						v167 = bsl_w(v34, v166, v33);
						v39 = v167;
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

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3147d4b7d2b664b0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: i64;
	let mut v87: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v78: R<1>;
	let mut v120: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v122: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v190: bool;
	let mut v147: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v192: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v241: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v182: R<1>;
	let mut v256: R<1>;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ifd23a64dea8f2220(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v78 = bsl_r(v73, add_r(v50, splat(1u32 as u32)), v50);
										(v49, v50, v51, v52) = (v73, v78, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v81 = lda_u64(a1, v46);
					v82 = lda_u64(a1, v46);
					v85 = (((112u32 & ((!7u32)))) as i64);
					v87 = lda_u32(add64(v82, splat64(112u64 as u64)), v46);
					v93 = add64(v81, cat_w((lo::<1, 2>(add64(splat64(v85 as u64), mul64(sx64(v87), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v95 = lda_u32(add64(v93, splat64(0u64 as u64)), v46);
					v97 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
					v99 = cne_r(v97, splat(0u32 as u32));
					v100 = and_r(v46, v99);
					v101 = any(&v100);
					if v101 {
						v105 = lda_u16(add64(v93, splat64(8u64 as u64)), v100);
						v106 = v105;
						v107 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v100, a0, a2, v106);
						v108 = lda_u32(v22, v100);
						v109 = lda_u32(v20, v100);
						(v117, v118, v119) = (v100, v108, v109);
						'l19: loop {
							'b27: {
								v120 = any(&v117);
								if v120 {
									v125 = clt_r(v118, v119);
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(v118, v119).0[r], vdupq_n_s32(-1))));
										v132 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v126, a1, v131, v106);
										v134 = lt64s(v132, v107);
										v135 = and_r(v126, v134);
										v136 = bic_r(v126, v134);
										v138 = bsl_r(v135, add_r(v131, splat(1u32 as u32)), v118);
										v139 = bsl_r(v136, v131, v119);
										v140 = bic_r(v126, v44);
										(v117, v118, v119) = (v140, v138, v139);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v122 = bic_r(v100, v44);
							(v143, v144, v145, v146) = (v122, v118, v45, v44);
							'l29: loop {
								'b39: {
									v147 = any(&v143);
									if v147 {
										'b43: {
											v155 = lda_u32(v20, v143);
											v156 = clt_r(v144, v155);
											v157 = v156;
											v158 = and_r(v143, v157);
											v159 = any(&v158);
											if v159 {
												v162 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v158, a1, v144, v106);
												v164 = bsl_r(v158, eq64(v162, v107), v156);
												v167 = v164;
												break 'b43;
											} else {
												v167 = v156;
												break 'b43;
											}
										}
										v168 = v167;
										v169 = and_r(v143, v168);
										v170 = any(&v169);
										if v170 {
											v172 = ifd23a64dea8f2220(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v169, a0, a1, v144, a2);
											v173 = v172;
											v174 = and_r(v169, v173);
											v175 = bsl_r(v174, v144, v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v169, v176);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_r(v177, add_r(v144, splat(1u32 as u32)), v144);
												(v143, v144, v145, v146) = (v177, v182, v175, v176);
												continue 'l29;
											} else {
												(v149, v150) = (v176, v175);
												break 'b39;
											}
										} else {
											(v149, v150) = (v146, v145);
											break 'b39;
										}
									} else {
										(v149, v150) = (v146, v145);
										break 'b39;
									}
								}
								v151 = bic_r(v122, v149);
								v152 = bsl_r(v151, splat(4294967295u32 as u32), v150);
								v153 = orr_r(v149, v151);
								(v112, v113) = (v153, v152);
								break 'b20;
							}
						}
					} else {
						(v112, v113) = (v44, v45);
						break 'b20;
					}
				}
				v114 = bic_r(v46, v112);
				v115 = any(&v114);
				if v115 {
					(v187, v188, v189) = (v114, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v190 = any(&v187);
							if v190 {
								v198 = clt_r(v188, v95);
								v199 = and_r(v187, v198);
								v200 = any(&v199);
								if v200 {
									v203 = lda_u64(a1, v199);
									v204 = add64(v93, splat64(8u64 as u64));
									v208 = lda_u16(add64(v204, cat_w(mul_r(splat(2u32 as u32), v188), R([vdupq_n_u32(0); 1]))), v199);
									v210 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v199, a0, a2, v208);
									v212 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v199, v203, 0u32, v189, v210);
									v213 = bsl_w(v199, v212, v189);
									v214 = bic_r(v199, v112);
									v215 = any(&v214);
									if v215 {
										v219 = bsl_r(v214, add_r(v188, splat(1u32 as u32)), v188);
										(v187, v188, v189) = (v214, v219, v213);
										continue 'l28;
									} else {
										v192 = v213;
										break 'b36;
									}
								} else {
									v192 = v189;
									break 'b36;
								}
							} else {
								v192 = v189;
								break 'b36;
							}
						}
						v193 = lda_u64(a1, v114);
						v194 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v114, v193, 0u32, 0u32, v192);
						v195 = v194;
						(v222, v223, v224, v225) = (v114, splat(0u32 as u32), v113, v112);
						'l42: loop {
							'b50: {
								v226 = any(&v222);
								if v226 {
									v233 = v195;
									v236 = clt_r(v223, (lo::<1, 2>(v233)));
									v237 = and_r(v222, v236);
									v238 = any(&v237);
									if v238 {
										v241 = lda_u64(a1, v237);
										v245 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v237, v241, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v233, (32u64 as u32) % 64))), v223));
										v246 = ifd23a64dea8f2220(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v237, a0, a1, v245, a2);
										v247 = v246;
										v248 = and_r(v237, v247);
										v249 = bsl_r(v248, v245, v224);
										v250 = orr_r(v225, v248);
										v251 = bic_r(v237, v250);
										v252 = any(&v251);
										if v252 {
											v256 = bsl_r(v251, add_r(v223, splat(1u32 as u32)), v223);
											(v222, v223, v224, v225) = (v251, v256, v249, v250);
											continue 'l42;
										} else {
											(v228, v229) = (v250, v249);
											break 'b50;
										}
									} else {
										(v228, v229) = (v225, v224);
										break 'b50;
									}
								} else {
									(v228, v229) = (v225, v224);
									break 'b50;
								}
							}
							v230 = bic_r(v114, v228);
							v231 = bsl_r(v230, splat(4294967295u32 as u32), v229);
							v39 = v231;
							break 'b5;
						}
					}
				} else {
					v39 = v113;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3177894a882144b1(cx: Cx) {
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
	ief87deccb2c3c887(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ac96214b45afa3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `k0_pass_keep_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31c328260744472a(cx: Cx) {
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
	i920bf0cbde42ba4f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_hash`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i31ce2715ccb9c526(cx: Cx) {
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
	i54efb37488e1a5c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3242b8e8354e99e1(cx: Cx) {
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
	i491a8588713105c0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3273add54b1f5b3e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ld_u32((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = i3fc5354a578e16a8(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v1, a0, v12);
	return v13;
}

/// `wv_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32992f35410c4e2e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v19: u32;
	let mut v29: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v110: u32;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v29 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v33 = ceq_r(v32, splat(6u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(8u32 as u32)));
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v40 = id97f38dfdf695464(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v37, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v3, v43);
		v46 = any(&v45);
		if v46 {
			'b11: {
				v48 = a7.wrapping_add(324u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v53 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v49 as u32), a8), splat(0u32 as u32))));
				v56 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v45, v53), 1);
				v58 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v60 = add_r(splat(v58 as u32), mul_r(splat(4u32 as u32), v56));
				v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v60), 1);
				v64 = add_r(v63, splat(20u32 as u32));
				v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v64), 1);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v45, v69);
				v71 = any(&v70);
				if v71 {
					v76 = ceq_r(v32, splat(3u32 as u32));
					v79 = orr_r(v76, ceq_r(v32, splat(4u32 as u32)));
					v80 = and_r(v70, v79);
					v81 = bsl_r(v80, splat(1u32 as u32), v44);
					v82 = orr_r(v43, v80);
					v83 = bic_r(v70, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v92 = cne_r(v32, splat(1u32 as u32));
							v95 = and_r(v92, cne_r(v32, splat(2u32 as u32)));
							v96 = and_r(v83, v95);
							v97 = any(&v96);
							if v97 {
								v100 = id97f38dfdf695464(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v101 = bsl_r(v96, v100, v81);
								v102 = orr_r(v82, v96);
								(v105, v106) = (v102, v101);
								break 'b16;
							} else {
								(v105, v106) = (v82, v81);
								break 'b16;
							}
						}
						v107 = bic_r(v83, v105);
						v108 = any(&v107);
						if v108 {
							v110 = (((v48 as u64)) as *const u32).read_unaligned();
							v114 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v110 as u32), a8), splat(1u32 as u32))));
							v117 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v107, v114), 1);
							v118 = fla((cx.fp as u64).wrapping_add(10240), 176);
							v119 = fla((cx.fp as u64).wrapping_add(15872), 176);
							ie8de01535276ab84(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v107, a0, a2, v117, a3, v29);
							v121 = fla((cx.fp as u64).wrapping_add(47616), 176);
							cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(47616), &v107, 176);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(15872), &v107, 176);
							v127 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v117), splat(0u32 as u32))));
							v130 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v107, v127), 1);
							v132 = i2537e88bedeb63de(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v107, splat64(a1 as u64), v118, v130, splat64(a7 as u64), a8, a9);
							v133 = bsl_r(v107, v132, v106);
							v134 = orr_r(v105, v107);
							(v87, v88) = (v134, v133);
							break 'b11;
						} else {
							(v87, v88) = (v105, v106);
							break 'b11;
						}
					} else {
						(v87, v88) = (v82, v81);
						break 'b11;
					}
				} else {
					(v87, v88) = (v43, v44);
					break 'b11;
				}
			}
			v89 = bic_r(v45, v87);
			v90 = any(&v89);
			if v90 {
				'b21: {
					v138 = ceq_r(v32, splat(1u32 as u32));
					v139 = and_r(v89, v138);
					v140 = any(&v139);
					if v140 {
						v143 = fla((cx.fp as u64).wrapping_add(9984), 288);
						if1e58b12a78778f8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v139, a0, a1, a4, a7, a8, a6);
						v145 = fla((cx.fp as u64).wrapping_add(47616), 288);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(47616), &v139, 288);
						v147 = i92ad3aee67e08f8c(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v139, v143, a9);
						v148 = bsl_r(v139, v147, v88);
						v149 = orr_r(v87, v139);
						(v152, v153) = (v149, v148);
						break 'b21;
					} else {
						(v152, v153) = (v87, v88);
						break 'b21;
					}
				}
				v154 = bic_r(v89, v152);
				v155 = any(&v154);
				if v155 {
					'b26: {
						v158 = ceq_r(v32, splat(2u32 as u32));
						v159 = and_r(v154, v158);
						v160 = any(&v159);
						if v160 {
							v163 = fla((cx.fp as u64).wrapping_add(19200), 4);
							{ let i = words1(iota(0)); stj_u32(v159, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v165 = fla((cx.fp as u64).wrapping_add(19456), 4);
							{ let i = words1(iota(0)); stj_u32(v159, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19456)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v167 = fla((cx.fp as u64).wrapping_add(19712), 288);
							if1e58b12a78778f8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v159, a0, a1, a4, a7, a8, a6);
							v169 = fla((cx.fp as u64).wrapping_add(47616), 288);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(47616), &v159, 288);
							v171 = i2f33c03f523b4ff3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v159, v167, a9, v163, v165);
							v172 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(8 * r))));
							v173 = bsl_r(v159, v172, v153);
							v174 = orr_r(v152, v159);
							(v177, v178) = (v174, v173);
							break 'b26;
						} else {
							(v177, v178) = (v152, v153);
							break 'b26;
						}
					}
					v179 = bic_r(v154, v177);
					v180 = any(&v179);
					if v180 {
						v182 = ceq_r(v32, splat(3u32 as u32));
						v185 = orr_r(v182, ceq_r(v32, splat(4u32 as u32)));
						v186 = and_r(v179, v185);
						v187 = bsl_r(v186, splat(1u32 as u32), v178);
						v188 = orr_r(v177, v186);
						v189 = bic_r(v179, v188);
						v190 = any(&v189);
						if v190 {
							v193 = id97f38dfdf695464(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v189, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v194 = bsl_r(v189, v193, v187);
							v74 = v194;
							break 'b8;
						} else {
							v74 = v187;
							break 'b8;
						}
					} else {
						v74 = v178;
						break 'b8;
					}
				} else {
					v74 = v153;
					break 'b8;
				}
			} else {
				v74 = v88;
				break 'b8;
			}
		} else {
			v74 = v44;
			break 'b8;
		}
	}
	return v74;
}

/// `po_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32a4f5c809e6dc9d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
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
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a4)[first(&v1) & 7] as u64);
		v22 = eq64(a4, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(a1, v1);
			v28 = add64(a1, splat64(24u64 as u64));
			v29 = lda_u64(v28, v1);
			v30 = add64(a1, splat64(32u64 as u64));
			v31 = lda_u64(v30, v1);
			v32 = lda_u64(v28, v1);
			v33 = lda_u64(v30, v1);
			v34 = ibfc5808997a74f0b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v32, v33, a2);
			v35 = i9161811bf632b1c9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v27, v29, v31, v34, splat(a3 as u32));
			sta_u64(a4, v1, splat64((0i64 as i64) as u64));
			v38 = ceq_r(v35, splat(4294967295u32 as u32));
			v39 = and_r(v1, v38);
			v40 = bic_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v47 = lda_u64(v28, v40);
				v49 = i68cf4ba30936a211(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, a0, v47, cat_w(v35, R([vdupq_n_u32(0); 1])), a4);
				v50 = bsl_r(v40, v49, splat(0u32 as u32));
				v45 = v50;
				break 'b5;
			} else {
				v45 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v43 = i46e02bd069b0b358(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, a2, a3, v20);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32c571bda306fdb9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v15 = v14;
			v16 = and_r(v1, v15);
			v17 = bic_r(v1, v15);
			v19 = lda_u32(add64(a0, splat64(48u64 as u64)), v16);
			v21 = lda_u32(add64(a0, splat64(44u64 as u64)), v16);
			v22 = sub_r(v19, v21);
			v23 = any(&v17);
			if v23 {
				v29 = add64(a0, splat64(16u64 as u64));
				v30 = lda_u64(v29, v17);
				v31 = i9403162b5acd01c2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v17, v30);
				v32 = lda_u64(v29, v17);
				v34 = lda_u32(add64(v32, splat64(8u64 as u64)), v17);
				v36 = bsl_r(v17, sub_r(v31, v34), v22);
				v27 = v36;
				break 'b5;
			} else {
				v27 = v22;
				break 'b5;
			}
		} else {
			v25 = i7c8e1d5105a55b3e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i32f3e672b1b85980(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v4, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v4, v93);
		v95 = bic_r(v4, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 144);
			v108 = fla((cx.fp as u64).wrapping_add(24576), 144);
			i4004cd0d4c19d82f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v62, v65);
			v110 = fla((cx.fp as u64).wrapping_add(44544), 144);
			cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(44544), &v95, 144);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(24576), &v95, 144);
			v114 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v48, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20092), 144);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20092)) as *const u8, iota(0), 144);
			v119 = add_r(v117, mul_r(splat(8u32 as u32), v76));
			v121 = add64(splat64(v115 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
			v122 = fla((cx.fp as u64).wrapping_add(20088), 144);
			v123 = ld_u32(((cx.fp as u64).wrapping_add(20088)) as *const u8, iota(0), 144);
			v126 = add_r(v123, mul_r(mul_r(splat(4u32 as u32), v76), splat(64u32 as u32)));
			v129 = ld_u32((0u64.wrapping_add((v115 as u64))) as *const u8, ix_on(v95, v126), 1);
			v130 = fla((cx.fp as u64).wrapping_add(20048), 144);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(20048)) as *const u8, iota(0), 144);
			v132 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v95, v107, v129, v131);
			{ let i = words1(v119); stj_u64(v95, v132, |j| ((0u64.wrapping_add((v115 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i333f8871fe7b8dd9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	v1 = k;
	v16 = (l64(a0)[first(&v1) & 7] as u64);
	v18 = eq64(a0, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = (l64(a1)[first(&v1) & 7] as u64);
	v22 = eq64(a1, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		'b5: {
			v27 = cne_r(a3, splat(4294967295u32 as u32));
			v28 = v27;
			v29 = and_r(v1, v28);
			v30 = any(&v29);
			if v30 {
				v34 = add64(a0, splat64(208u64 as u64));
				v35 = fla((cx.fp as u64).wrapping_add(10752), 56);
				cpy(at((cx.fp as u64).wrapping_add(10752), iota(0), 56), l64(v34), &v29, 56);
				v37 = fla((cx.fp as u64).wrapping_add(10804), 56);
				v38 = ld_u32(((cx.fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
				v39 = ceq_r(v38, splat(4u32 as u32));
				v40 = v39;
				v41 = and_r(v29, v40);
				v42 = fla((cx.fp as u64).wrapping_add(10796), 56);
				v43 = ld_u32(((cx.fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
				v46 = bsl_r(v29, and_r(v39, ceq_r(v43, splat(1u32 as u32))), v27);
				v49 = v46;
				break 'b5;
			} else {
				v49 = v27;
				break 'b5;
			}
		}
		v50 = v49;
		v51 = and_r(v1, v50);
		v52 = any(&v51);
		if v52 {
			v55 = lda_u64(add64(a0, splat64(184u64 as u64)), v51);
			v62 = lda_u32(add64(v55, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
			v63 = sub_r(v62, splat(1u32 as u32));
			v65 = lda_u32(add64(a0, splat64(256u64 as u64)), v51);
			v67 = add64(cat_w(v65, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
			sta_u32(add64(a1, splat64(352u64 as u64)), v51, v63);
			sta_u64(add64(a1, splat64(360u64 as u64)), v51, v67);
			return ;
		} else {
			return ;
		}
	} else {
		i4dd89c1c89f327a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2, a3);
		return ;
	}
}

/// `wv_px_code`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33698f5b171fa9b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v30: bool;
	let mut v28: bool;
	let mut v60: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v47: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v78: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v93: u32;
	'b3: {
		v1 = k;
		v20 = ic4247d331e9abaa8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a3);
		v21 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v20, a4);
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v25 = (v24 == 6u32);
		if v25 {
			v30 = v25;
			break 'b3;
		} else {
			v28 = (v24 == 8u32);
			v30 = v28;
			break 'b3;
		}
	}
	'b6: {
		if v30 {
			v60 = 0u32;
			break 'b6;
		} else {
			v35 = a0.wrapping_add(((v21.wrapping_add(12u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((((v36 & 255u32)) != 255u32)) {
				v60 = 0u32;
				break 'b6;
			} else {
				if ((v24 == 7u32)) {
					v60 = 0u32;
					break 'b6;
				} else {
					if ((v24 == 5u32)) {
						v60 = 0u32;
						break 'b6;
					} else {
						v47 = (((v35 as u64)) as *const u32).read_unaligned();
						if ((((v47.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v60 = 0u32;
							break 'b6;
						} else {
							v56 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v57 = ic91cb562959180e3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a1, v56);
							if ((v57 == 4294967295u32)) {
								v60 = 0u32;
								break 'b6;
							} else {
								v69 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v57).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v69 == 4294967295u32)) {
									v60 = 0u32;
									break 'b6;
								} else {
									if ((v69.checked_div(8u32).unwrap_or(0) != a2)) {
										v60 = 0u32;
										break 'b6;
									} else {
										v78 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v84 = (((a1.wrapping_add(((v78.wrapping_add(128u32.wrapping_mul(v69)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v84 != 0u32)))) {
											v60 = 0u32;
											break 'b6;
										} else {
											v89 = v69.checked_rem(8u32).unwrap_or(0);
											v90 = ib208c9d62ee5ee03(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v21);
											v93 = ((v89 | v90.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v60 = v93;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v60;
}

/// `probe_past`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i338056a62b356de1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v14: i64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(352u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		v9 = (v8 != 4294967295u32);
		if v9 {
			v11 = (((v7 as u64)) as *const u32).read_unaligned();
			v12 = i2b6aef79b2012656(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a1, a2, v11);
			v14 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
			v15 = ge64s(v12, splat64(v14 as u64));
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33b5501eb23574e4(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v59: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v104: R<2>;
	let mut v67: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	'b4: {
		v2 = k;
		v12 = 0u32;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = fla((cx.fp as u64).wrapping_add(1280), 4);
			v21 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			{ let i = words1(iota(0)); stj_u32(v2, v21, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v28, v29, v30, v31, v32) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v33 = any(&v28);
					if v33 {
						v41 = fla((cx.fp as u64).wrapping_add(1536), 4);
						v42 = i7cd21c528e97d4b0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, a0, v19, v41);
						v43 = bsl_r(v28, v42, v29);
						v44 = cne_r(v42, splat(0u32 as u32));
						v47 = and_r(v44, cne_r(v43, splat(4294967295u32 as u32)));
						v48 = and_r(v28, v47);
						v49 = any(&v48);
						if v49 {
							(v54, v55, v56, v57, v58) = (v48, splat(0u32 as u32), v30, v31, v32);
							'l10: loop {
								v59 = any(&v54);
								if v59 {
									v62 = clt_r(v55, v43);
									v63 = and_r(v54, v62);
									v64 = any(&v63);
									if v64 {
										'b20: {
											v67 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(8 * r))));
											v71 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v67.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v55).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
											v72 = and_r(v56, splat(7));
											v77 = bsl_w(v63, orr_r(v57, shlv64(v71, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v72), R([vdupq_n_u32(0); 1]))), splat(63)))), v57);
											v79 = ceq_r(v72, splat(7u32 as u32));
											v80 = and_r(v63, v79);
											v81 = any(&v80);
											if v81 {
												v84 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v80, 0u64, 0u32, v58, v77);
												v85 = bsl_w(v80, v84, v58);
												v86 = bsl_w(v80, splat64(0u64 as u64), v77);
												(v89, v90) = (v86, v85);
												break 'b20;
											} else {
												(v89, v90) = (v77, v58);
												break 'b20;
											}
										}
										if v64 {
											v93 = bsl_r(v63, add_r(v55, splat(1u32 as u32)), v55);
											v95 = bsl_r(v63, add_r(v56, splat(1u32 as u32)), v56);
											(v54, v55, v56, v57, v58) = (v63, v93, v95, v89, v90);
											continue 'l10;
										} else {
											(v28, v29, v30, v31, v32) = (v48, v43, v56, v89, v90);
											continue 'l3;
										}
									} else {
										(v28, v29, v30, v31, v32) = (v48, v43, v56, v57, v58);
										continue 'l3;
									}
								} else {
									(v28, v29, v30, v31, v32) = (v48, v43, v56, v57, v58);
									continue 'l3;
								}
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v37 = cne_r(and_r(v30, splat(7)), splat(0u32 as u32));
					v38 = and_r(v2, v37);
					v39 = any(&v38);
					if v39 {
						v98 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v38, 0u64, 0u32, v32, v31);
						v99 = bsl_w(v38, v98, v32);
						v102 = v99;
						break 'b15;
					} else {
						v102 = v32;
						break 'b15;
					}
				}
				v104 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v102, cat_w(v30, R([vdupq_n_u32(0); 1])));
				v26 = v104;
				break 'b4;
			}
		} else {
			v24 = i24617b343b78fe69(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13);
			v26 = v24;
			break 'b4;
		}
	}
	return v26;
}

