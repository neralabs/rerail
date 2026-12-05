//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e4869872f91b238(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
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
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<2>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<2>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<2>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<2>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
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
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words2(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cache_is_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e6ae6ed727f08d1(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v33: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38) = (v28, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v27);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v47 = clt_r(v36, splat(a3 as u32));
						v48 = and_r(v35, v47);
						v49 = any(&v48);
						if v49 {
							v52 = add64(v15, splat64(8u64 as u64));
							v56 = lda_u16(add64(v52, cat_w(mul_r(splat(2u32 as u32), v36), R([vdupq_n_u32(0); 2]))), v48);
							v57 = v56;
							v61 = lda_u32(add64(a4, mul64(cat_w(v36, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v48);
							v63 = cne_r(v57, v61);
							v64 = and_r(v48, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v37);
							v66 = orr_r(v38, v64);
							v67 = bic_r(v48, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v67, v72, v65, v66);
								continue 'l3;
							} else {
								(v41, v42) = (v66, v65);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v28, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v33;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7e756a94b1124c95(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: bool, a3: u64, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v282: u64;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v290: R<4>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v324: R<2>;
	let mut v325: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v333: bool;
	let mut v390: R<4>;
	let mut v392: R<4>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v348: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v353: R<2>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v463: R<4>;
	let mut v466: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v181: bool;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v474: bool;
	let mut v526: u64;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v365: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v387: R<2>;
	let mut v496: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v544: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: bool;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v562: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: bool;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v576: R<2>;
	let mut v626: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v581: R<2>;
	let mut v583: R<2>;
	let mut v586: R<2>;
	let mut v641: R<4>;
	let mut v643: R<4>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v651: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v665: bool;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v600: R<2>;
	let mut v601: bool;
	let mut v672: R<2>;
	let mut v673: R<2>;
	let mut v674: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v608: R<2>;
	let mut v677: R<4>;
	let mut v678: R<4>;
	let mut v680: R<4>;
	let mut v683: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v781: bool;
	let mut v691: bool;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v696: R<2>;
	let mut v697: R<4>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v799: R<2>;
	let mut v711: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: bool;
	let mut v808: R<2>;
	let mut v809: R<2>;
	let mut v812: R<2>;
	let mut v722: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v729: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: bool;
	let mut v817: R<2>;
	let mut v819: R<2>;
	let mut v822: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v739: R<2>;
	let mut v823: R<2>;
	let mut v824: R<2>;
	let mut v825: bool;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v827: R<2>;
	let mut v829: R<2>;
	let mut v832: R<2>;
	let mut v744: R<2>;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: bool;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: bool;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v845: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v854: R<2>;
	let mut v771: R<2>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v3, v39), 1);
		v43 = ieda72eb577087aef(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 2])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = ie8e43bf8ba66b310(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = iaf0ece912cad49da(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v14 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = ic5c2572f3c15404b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v14 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = ia82504eb3846cd3f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v168 = fla((cx.fp as u64).wrapping_add(24320), 368);
							i787244a58974328d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v129, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v129, 368);
							ibab0f16d70d2ac32(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, splat64(a0 as u64), v167, v43, v144);
							v174 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, v167);
							(v176, v177, v178, v179, v180) = (v129, v174, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b62: {
									v181 = any(&v176);
									if v181 {
										v190 = cne_r(v177, splat(4294967295u32 as u32));
										v191 = and_r(v176, v190);
										v192 = any(&v191);
										if v192 {
											'b81: {
												v195 = and_r(v191, v133);
												v196 = any(&v195);
												if v196 {
													'b87: {
														v199 = cge_r(v177, v143);
														v200 = v199;
														v201 = bic_r(v195, v200);
														v202 = any(&v201);
														if v202 {
															v212 = ia1c096a48ccde4ca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v201, a0, v122, v177);
															v214 = bsl_r(v201, ceq_r(v212, R([vdupq_n_u32(0); 2])), v199);
															v217 = v214;
															break 'b87;
														} else {
															v217 = v199;
															break 'b87;
														}
													}
													v218 = bsl_r(v195, v217, v115);
													v205 = v218;
													break 'b81;
												} else {
													v205 = v115;
													break 'b81;
												}
											}
											'b98: {
												v206 = v205;
												v207 = and_r(v191, v206);
												v208 = bic_r(v191, v207);
												v209 = bic_r(v208, v178);
												v210 = any(&v209);
												if v210 {
													v220 = ieb8c30ea50952350(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, a0, a1, v43, v77, v177);
													v222 = ceq_r(v220, R([vdupq_n_u32(0); 2]));
													v223 = and_r(v209, v222);
													v224 = orr_r(v207, v223);
													v225 = bic_r(v209, v224);
													v226 = bic_r(v225, v178);
													v227 = any(&v226);
													if v227 {
														'b115: {
															v236 = cne_r(v144, splat(4294967295u32 as u32));
															v237 = v236;
															v238 = and_r(v226, v237);
															v239 = any(&v238);
															if v239 {
																v242 = i40ed119df743f0b1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v238, a0, v32, v78, v43, v144, v77, v177, v166);
																v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 2])), v236);
																v247 = v244;
																break 'b115;
															} else {
																v247 = v236;
																break 'b115;
															}
														}
														v248 = v247;
														v249 = and_r(v226, v248);
														v250 = orr_r(v224, v249);
														v251 = bic_r(v226, v250);
														v252 = bic_r(v251, v178);
														v253 = any(&v252);
														if v253 {
															v255 = i6b89dbf41f673738(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v252, a0, a1, v177, (1i64 as i32), a3, a4, v179);
															v256 = bsl_r(v252, v255, v179);
															if a2 {
																v259 = bsl_r(v252, v255, v180);
																v260 = orr_r(v178, v252);
																(v230, v231, v232) = (v260, v256, v259);
																break 'b98;
															} else {
																(v230, v231, v232) = (v178, v256, v180);
																break 'b98;
															}
														} else {
															(v230, v231, v232) = (v178, v179, v180);
															break 'b98;
														}
													} else {
														(v230, v231, v232) = (v178, v179, v180);
														break 'b98;
													}
												} else {
													(v230, v231, v232) = (v178, v179, v180);
													break 'b98;
												}
											}
											v233 = bic_r(v191, v230);
											v234 = any(&v233);
											if v234 {
												v263 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v233, v167);
												v264 = bsl_r(v233, v263, v177);
												(v176, v177, v178, v179, v180) = (v233, v264, v230, v231, v232);
												continue 'l47;
											} else {
												(v183, v184, v185) = (v230, v231, v232);
												break 'b62;
											}
										} else {
											(v183, v184, v185) = (v178, v179, v180);
											break 'b62;
										}
									} else {
										(v183, v184, v185) = (v178, v179, v180);
										break 'b62;
									}
								}
								v186 = bic_r(v129, v183);
								v187 = any(&v186);
								if v187 {
									'b90: {
										v268 = cne_r(v144, splat(4294967295u32 as u32));
										v269 = and_r(v186, v268);
										v270 = bic_r(v186, v268);
										v271 = any(&v269);
										if v271 {
											v274 = ife4a9879236443b4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v269, a0, a1, v144, a2, a3, a4, v184);
											v277 = v274;
											break 'b90;
										} else {
											v277 = splat(v14 as u32);
											break 'b90;
										}
									}
									v279 = bsl_r(v186, bsl_r(v270, v184, v277), v185);
									v280 = orr_r(v183, v186);
									(v86, v87, v88) = (v280, v279, v184);
									break 'b8;
								} else {
									(v86, v87, v88) = (v183, v185, v184);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v282 = a0.wrapping_add(208u64);
					v283 = ia7c5ecb452126170(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v89, v32, v282, v43);
					v285 = cne_r(v283, splat(4294967295u32 as u32));
					v286 = and_r(v89, v285);
					v287 = any(&v286);
					if v287 {
						v290 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v282 as u64); 8], &v286, 56);
						v292 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v293 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v298 = lda_u32(add64(v293, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v283)), R([vdupq_n_u32(0); 2]))), v286);
						v299 = i6dac8d13784095f0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v286, v282, v283);
						v301 = cge_r(v298, v299);
						v302 = and_r(v286, v301);
						v303 = bsl_r(v302, splat(0u32 as u32), v87);
						v304 = orr_r(v86, v302);
						v305 = bic_r(v286, v304);
						v306 = any(&v305);
						if v306 {
							v315 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v282 as u64); 8], &v305, 56);
							v317 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v318 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v319 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v324 = lda_u32(add64(v317, mul64(cat_w(add_r(v319, v283), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v305);
							v325 = i47899296dce76b3a(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v305, a0, v324);
							(v328, v329, v330, v331, v332) = (v305, v298, v304, v88, v303);
							'l26: loop {
								'b38: {
									v333 = any(&v328);
									if v333 {
										v343 = clt_r(v329, v299);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											'b48: {
												v348 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v344, a0);
												if ((v348 != 0u64)) {
													{ let b = bits(&v344); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v348.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v356 = ic0f6efdf052cd0f3(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v344, splat64(a0 as u64), a1, v325, v329);
												v358 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
												v359 = and_r(v344, v358);
												v360 = bic_r(v344, v359);
												v361 = bic_r(v360, v330);
												v362 = any(&v361);
												if v362 {
													v365 = lda_u64(add64(v325, splat64(600u64 as u64)), v361);
													v371 = lda_u32(add64(v325, add64(v365, cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 2])))), v361);
													v372 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v361, a0, a1, v329, v371, a3, a4, v331);
													v373 = bsl_r(v361, v372, v331);
													if a2 {
														v382 = bsl_r(v361, v372, v332);
														v383 = orr_r(v330, v361);
														(v376, v377, v378) = (v383, v373, v382);
														break 'b65;
													} else {
														(v376, v377, v378) = (v330, v373, v332);
														break 'b65;
													}
												} else {
													(v376, v377, v378) = (v330, v331, v332);
													break 'b65;
												}
											}
											v379 = bic_r(v344, v376);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329, v330, v331, v332) = (v379, v387, v376, v377, v378);
												continue 'l26;
											} else {
												(v335, v336, v337) = (v376, v377, v378);
												break 'b38;
											}
										} else {
											(v335, v336, v337) = (v330, v331, v332);
											break 'b38;
										}
									} else {
										(v335, v336, v337) = (v330, v331, v332);
										break 'b38;
									}
								}
								v338 = bic_r(v305, v335);
								v339 = bsl_r(v338, v336, v337);
								v340 = orr_r(v335, v338);
								(v309, v310, v311) = (v340, v339, v336);
								break 'b23;
							}
						} else {
							(v309, v310, v311) = (v304, v303, v88);
							break 'b23;
						}
					} else {
						(v309, v310, v311) = (v86, v87, v88);
						break 'b23;
					}
				}
				v312 = bic_r(v89, v309);
				v313 = any(&v312);
				if v313 {
					v390 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v282 as u64); 8], &v312, 56);
					v392 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v393 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v312, v395);
					v397 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v398 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
					v403 = and_r(v312, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v310);
					v405 = orr_r(v309, v403);
					v406 = bic_r(v312, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = ic5c2572f3c15404b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = i3a12b2b8a791463a(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, a0);
							v433 = v431;
							v434 = i4b12fb6d82ef2ea9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, v282, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 2]), v433);
							v436 = i4b12fb6d82ef2ea9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, v282, v435, splat(if v432 { u32::MAX } else { 0 }));
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 2])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v461 = fla((cx.fp as u64).wrapping_add(24576), 368);
									i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, a0, v416);
									v463 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v450, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v450, 368);
									v466 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v311, v448);
									'l49: loop {
										'b68: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b84: {
														v489 = ieb8c30ea50952350(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 2]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = i737e17d421f6d63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 2])), v490);
															v501 = v498;
															break 'b84;
														} else {
															v501 = v490;
															break 'b84;
														}
													}
													'b101: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v505, a0, a1, v470, v435, a3, a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b101;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b101;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b101;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = i754444feaa7f0e6f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l49;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b68;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b68;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b68;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v311, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v311, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b69: {
								v526 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v457, a0);
								v527 = v434;
								v528 = and_r(v457, v527);
								v529 = bic_r(v457, v527);
								v530 = any(&v528);
								if v530 {
									v533 = ic5c2572f3c15404b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v528, a0, v422);
									v536 = v533;
									break 'b69;
								} else {
									v536 = splat(v14 as u32);
									break 'b69;
								}
							}
							v537 = bsl_r(v529, v423, v536);
							(v539, v540, v541, v542, v543) = (v457, v423, v454, v455, v456);
							'l78: loop {
								'b95: {
									v544 = any(&v539);
									if v544 {
										v553 = clt_r(v540, v537);
										v554 = and_r(v539, v553);
										v555 = any(&v554);
										if v555 {
											'b112: {
												if ((v526 != 0u64)) {
													{ let b = bits(&v554); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v565 = ia1c096a48ccde4ca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v554, a0, v422, v540);
												v566 = ceq_r(v565, R([vdupq_n_u32(0); 2]));
												v567 = v566;
												v568 = bic_r(v554, v567);
												v569 = any(&v568);
												if v569 {
													v571 = ieb8c30ea50952350(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, a0, a1, v43, v422, v540);
													v573 = bsl_r(v568, ceq_r(v571, R([vdupq_n_u32(0); 2])), v566);
													v576 = v573;
													break 'b121;
												} else {
													v576 = v566;
													break 'b121;
												}
											}
											'b131: {
												v577 = v576;
												v578 = bic_r(v554, v577);
												v579 = any(&v578);
												if v579 {
													v581 = i737e17d421f6d63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v578, a0, a1, v43, v540, (1i64 as i32));
													v583 = bsl_r(v578, ceq_r(v581, R([vdupq_n_u32(0); 2])), v576);
													v586 = v583;
													break 'b131;
												} else {
													v586 = v576;
													break 'b131;
												}
											}
											'b140: {
												v587 = v586;
												v588 = and_r(v554, v587);
												v589 = bic_r(v554, v588);
												v590 = bic_r(v589, v541);
												v591 = any(&v590);
												if v591 {
													v593 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v590, a0, a1, v540, v433, a3, a4, v542);
													v594 = bsl_r(v590, v593, v542);
													if a2 {
														v603 = bsl_r(v590, v593, v543);
														v604 = orr_r(v541, v590);
														(v597, v598, v599) = (v604, v594, v603);
														break 'b140;
													} else {
														(v597, v598, v599) = (v541, v594, v543);
														break 'b140;
													}
												} else {
													(v597, v598, v599) = (v541, v542, v543);
													break 'b140;
												}
											}
											v600 = bic_r(v554, v597);
											v601 = any(&v600);
											if v601 {
												v608 = bsl_r(v600, add_r(v540, splat(1u32 as u32)), v540);
												(v539, v540, v541, v542, v543) = (v600, v608, v597, v598, v599);
												continue 'l78;
											} else {
												(v546, v547, v548) = (v597, v598, v599);
												break 'b95;
											}
										} else {
											(v546, v547, v548) = (v541, v542, v543);
											break 'b95;
										}
									} else {
										(v546, v547, v548) = (v541, v542, v543);
										break 'b95;
									}
								}
								v549 = bic_r(v457, v546);
								v550 = any(&v549);
								if v550 {
									v611 = ceq_r(v416, splat(4294967295u32 as u32));
									v614 = orr_r(v611, ceq_r(v436, R([vdupq_n_u32(0); 2])));
									v615 = and_r(v549, v614);
									v616 = bsl_r(v615, v547, v548);
									v617 = orr_r(v546, v615);
									v618 = bic_r(v549, v617);
									v619 = any(&v618);
									if v619 {
										(v624, v625) = (v618, v422);
										'l118: loop {
											'b130: {
												v626 = any(&v624);
												if v626 {
													v633 = cne_r(v625, splat(4294967295u32 as u32));
													v636 = and_r(v633, cne_r(v625, v416));
													v637 = and_r(v624, v636);
													v638 = any(&v637);
													if v638 {
														v641 = fla((cx.fp as u64).wrapping_add(13312), 80);
														i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v637, a0, v625);
														v643 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v637, 80);
														v646 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v647 = bsl_r(v637, v646, v625);
														v648 = bic_r(v637, v617);
														(v624, v625) = (v648, v647);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v629 = ceq_r(v625, v416);
												v630 = and_r(v618, v629);
												v631 = any(&v630);
												if v631 {
													v651 = bsl_r(v630, v422, v625);
													(v660, v661, v662, v663, v664) = (v630, v651, v617, v547, v616);
													'l136: loop {
														'b149: {
															v665 = any(&v660);
															if v665 {
																v672 = cne_r(v661, v416);
																v673 = and_r(v660, v672);
																v674 = any(&v673);
																if v674 {
																	v677 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v678 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v673, a0, v661);
																	v680 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v673, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v673, 80);
																	v683 = ib5c2441d277f905c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v673, v677);
																	(v686, v687, v688, v689, v690) = (v673, splat(0u32 as u32), v662, v663, v664);
																	'l151: loop {
																		'b161: {
																			v691 = any(&v686);
																			if v691 {
																				v702 = clt_r(v687, v683);
																				v703 = and_r(v686, v702);
																				v704 = any(&v703);
																				if v704 {
																					'b167: {
																						if ((v526 != 0u64)) {
																							{ let b = bits(&v703); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v714 = ic8c77cc47e2f7162(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v703, splat64(a0 as u64), v677, v687);
																						v715 = ceq_r(v714, splat(4294967295u32 as u32));
																						v717 = orr_r(v715, cge_r(v714, v423));
																						v718 = v717;
																						v719 = bic_r(v703, v718);
																						v720 = any(&v719);
																						if v720 {
																							v722 = fla((cx.fp as u64).wrapping_add(13364), 80);
																							v723 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																							v724 = ia1c096a48ccde4ca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v719, a0, v723, v714);
																							v726 = bsl_r(v719, ceq_r(v724, R([vdupq_n_u32(0); 2])), v717);
																							v729 = v726;
																							break 'b173;
																						} else {
																							v729 = v717;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v730 = v729;
																						v731 = bic_r(v703, v730);
																						v732 = any(&v731);
																						if v732 {
																							v734 = ieb8c30ea50952350(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v731, a0, a1, v43, v416, v714);
																							v736 = bsl_r(v731, ceq_r(v734, R([vdupq_n_u32(0); 2])), v729);
																							v739 = v736;
																							break 'b179;
																						} else {
																							v739 = v729;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v740 = v739;
																						v741 = bic_r(v703, v740);
																						v742 = any(&v741);
																						if v742 {
																							v744 = i737e17d421f6d63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v741, a0, a1, v43, v714, (-1i64 as i32));
																							v746 = bsl_r(v741, ceq_r(v744, R([vdupq_n_u32(0); 2])), v739);
																							v749 = v746;
																							break 'b185;
																						} else {
																							v749 = v739;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v750 = v749;
																						v751 = and_r(v703, v750);
																						v752 = bic_r(v703, v751);
																						v753 = bic_r(v752, v688);
																						v754 = any(&v753);
																						if v754 {
																							v756 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v753, a0, a1, v714, v435, a3, a4, v689);
																							v757 = bsl_r(v753, v756, v689);
																							if a2 {
																								v766 = bsl_r(v753, v756, v690);
																								v767 = orr_r(v688, v753);
																								(v760, v761, v762) = (v767, v757, v766);
																								break 'b195;
																							} else {
																								(v760, v761, v762) = (v688, v757, v690);
																								break 'b195;
																							}
																						} else {
																							(v760, v761, v762) = (v688, v689, v690);
																							break 'b195;
																						}
																					}
																					v763 = bic_r(v703, v760);
																					v764 = any(&v763);
																					if v764 {
																						v771 = bsl_r(v763, add_r(v687, splat(1u32 as u32)), v687);
																						(v686, v687, v688, v689, v690) = (v763, v771, v760, v761, v762);
																						continue 'l151;
																					} else {
																						(v693, v694, v695) = (v760, v761, v762);
																						break 'b161;
																					}
																				} else {
																					(v693, v694, v695) = (v688, v689, v690);
																					break 'b161;
																				}
																			} else {
																				(v693, v694, v695) = (v688, v689, v690);
																				break 'b161;
																			}
																		}
																		v696 = bic_r(v673, v693);
																		v697 = fla((cx.fp as u64).wrapping_add(13364), 80);
																		v698 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																		v699 = bsl_r(v696, v698, v661);
																		(v660, v661, v662, v663, v664) = (v696, v699, v693, v694, v695);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v667 = bic_r(v630, v662);
														v668 = bsl_r(v667, v663, v664);
														v669 = orr_r(v662, v667);
														(v654, v655, v656) = (v669, v663, v668);
														break 'b137;
													}
												} else {
													(v654, v655, v656) = (v617, v547, v616);
													break 'b137;
												}
											}
											v657 = bic_r(v618, v654);
											v658 = any(&v657);
											if v658 {
												(v776, v777, v778, v779, v780) = (v657, splat(0u32 as u32), v654, v655, v656);
												'l150: loop {
													'b158: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(v777, v423);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b166: {
																	if ((v526 != 0u64)) {
																		{ let b = bits(&v791); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v802 = ia1c096a48ccde4ca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v791, a0, v416, v777);
																	v803 = ceq_r(v802, R([vdupq_n_u32(0); 2]));
																	v804 = v803;
																	v805 = bic_r(v791, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = ia1c096a48ccde4ca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v805, a0, v422, v777);
																		v809 = bsl_r(v805, v808, v803);
																		v812 = v809;
																		break 'b172;
																	} else {
																		v812 = v803;
																		break 'b172;
																	}
																}
																'b178: {
																	v813 = v812;
																	v814 = bic_r(v791, v813);
																	v815 = any(&v814);
																	if v815 {
																		v817 = ieb8c30ea50952350(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v814, a0, a1, v43, v416, v777);
																		v819 = bsl_r(v814, ceq_r(v817, R([vdupq_n_u32(0); 2])), v812);
																		v822 = v819;
																		break 'b178;
																	} else {
																		v822 = v812;
																		break 'b178;
																	}
																}
																'b184: {
																	v823 = v822;
																	v824 = bic_r(v791, v823);
																	v825 = any(&v824);
																	if v825 {
																		v827 = i737e17d421f6d63d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v824, a0, a1, v43, v777, (-1i64 as i32));
																		v829 = bsl_r(v824, ceq_r(v827, R([vdupq_n_u32(0); 2])), v822);
																		v832 = v829;
																		break 'b184;
																	} else {
																		v832 = v822;
																		break 'b184;
																	}
																}
																'b192: {
																	v833 = v832;
																	v834 = and_r(v791, v833);
																	v835 = bic_r(v791, v834);
																	v836 = bic_r(v835, v778);
																	v837 = any(&v836);
																	if v837 {
																		v839 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v836, a0, a1, v777, v435, a3, a4, v779);
																		v840 = bsl_r(v836, v839, v779);
																		if a2 {
																			v849 = bsl_r(v836, v839, v780);
																			v850 = orr_r(v778, v836);
																			(v843, v844, v845) = (v850, v840, v849);
																			break 'b192;
																		} else {
																			(v843, v844, v845) = (v778, v840, v780);
																			break 'b192;
																		}
																	} else {
																		(v843, v844, v845) = (v778, v779, v780);
																		break 'b192;
																	}
																}
																v846 = bic_r(v791, v843);
																v847 = any(&v846);
																if v847 {
																	v854 = bsl_r(v846, add_r(v777, splat(1u32 as u32)), v777);
																	(v776, v777, v778, v779, v780) = (v846, v854, v843, v844, v845);
																	continue 'l150;
																} else {
																	(v783, v784, v785) = (v843, v844, v845);
																	break 'b158;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b158;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b158;
														}
													}
													v786 = bic_r(v657, v783);
													v787 = bsl_r(v786, v784, v785);
													v62 = v787;
													break 'b5;
												}
											} else {
												v62 = v656;
												break 'b5;
											}
										}
									} else {
										v62 = v616;
										break 'b5;
									}
								} else {
									v62 = v548;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v310;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7eaa7a1029ad34c9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: bool;
	v3 = k;
	v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, a1, a2, false);
	v13 = fla((cx.fp as u64).wrapping_add(46592), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(46592), &v3, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v3, 216);
	v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v18);
	v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
	ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v19, v21);
	v24 = fla((cx.fp as u64).wrapping_add(29696), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(29696), &v3, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v3, 64);
	v27 = (((v17 as u64)) as *const u32).read_unaligned();
	v28 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v27);
	v29 = ia8c1bd11fa7a3c96(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v10, v16, a5);
	v30 = fla((cx.fp as u64).wrapping_add(7616), 216);
	v31 = ld_u64(((cx.fp as u64).wrapping_add(7616)) as *const u8, iota(0), 216);
	v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v34 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, a0, v33);
	v36 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v37 = v28.wrapping_add(432u64);
	v38 = (((cx.fp as u64).wrapping_add(7616).wrapping_add(first(&v3) as u64 * 216)) as *const u64).read_unaligned();
	v39 = i003d45461aae539e(Cx { fp: cx.fp.wrapping_add(26624), ..cx }, v3, v38, v34, v36, v37);
	return v29;
}

/// `merge_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ec21fab3a905dea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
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
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v161: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v174: R<4>;
	let mut v178: R<4>;
	let mut v170: u32;
	let mut v182: u32;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v185: R<2>;
	let mut v187: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v61, v114);
							if v116 {
								'b28: {
									v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
									v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
									v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
									cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
									v148 = fla((cx.fp as u64).wrapping_add(27904), 216);
									v149 = fla((cx.fp as u64).wrapping_add(34816), 216);
									i96f23cd4db2f8843(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, v142, v145, false);
									v151 = fla((cx.fp as u64).wrapping_add(66560), 216);
									cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(66560), &v115, 216);
									cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(34816), &v115, 216);
									v154 = fla((cx.fp as u64).wrapping_add(41728), 64);
									v155 = v142.wrapping_add(4u64);
									v156 = (((v155 as u64)) as *const u32).read_unaligned();
									v157 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v156 as u32));
									v158 = fla((cx.fp as u64).wrapping_add(28116), 216);
									v159 = ld_u32(((cx.fp as u64).wrapping_add(28116)) as *const u8, iota(0), 216);
									v160 = fla((cx.fp as u64).wrapping_add(43776), 64);
									v161 = (l64(v157)[first(&v115) & 7] as u64);
									v163 = eq64(v157, splat64(v161 as u64));
									v164 = bic_r(v115, v163);
									v165 = any(&v164);
									if v165 {
										id67d94a687c7c233(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v157, v159);
										v174 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									} else {
										ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v161, v159);
										v178 = fla((cx.fp as u64).wrapping_add(49664), 64);
										cpyb((cx.fp as u64).wrapping_add(43776), (cx.fp as u64).wrapping_add(49664), &v115, 64);
										break 'b28;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v182 = (((v155 as u64)) as *const u32).read_unaligned();
								v183 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v146, splat(v182 as u32));
								v184 = fla((cx.fp as u64).wrapping_add(41740), 64);
								v185 = ld_u32(((cx.fp as u64).wrapping_add(41740)) as *const u8, iota(0), 64);
								v168 = v185;
								break 'b27;
							} else {
								v168 = splat(v44 as u32);
								break 'b27;
							}
						}
						v170 = (words2(bsl_r(v137, splat(0u32 as u32), v168))[first(&v61) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v170);
						if v62 {
							v187 = v85.wrapping_add(1u32);
							if v62 {
								if ((v187 < v47)) {
									v85 = v187;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7efce79ee6df0477(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	'b3: {
		v2 = k;
		v9 = 0u32;
		v21 = fla((cx.fp as u64).wrapping_add(4096), 32);
		v22 = add64(a0, splat64(68u64 as u64));
		v23 = lda_u32(v22, v2);
		v25 = clt_r(a1, v23);
		v26 = bic_r(v2, v25);
		v27 = lda_u32(v22, v26);
		v28 = add64(a0, splat64(80u64 as u64));
		v29 = lda_u32(v28, v26);
		v32 = clt_r(a1, add_r(v27, v29));
		v33 = bic_r(v26, v32);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v26, bsl_r(v33, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), |j| (((cx.fp as u64).wrapping_add(4096)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(4100), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a1, |j| (((cx.fp as u64).wrapping_add(4100)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(4104), 32);
		{ let i = words2(iota(0)); stj_u32(v2, a2, |j| (((cx.fp as u64).wrapping_add(4104)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(4108), 32);
		v42 = lda_u32(v22, v2);
		v44 = clt_r(a1, v42);
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = lda_u32(v22, v45);
			v49 = lda_u32(v28, v45);
			v52 = clt_r(a1, add_r(v48, v49));
			v53 = and_r(v45, v52);
			v54 = bic_r(v45, v52);
			v55 = lda_u32(v22, v53);
			v56 = sub_r(a1, v55);
			v57 = lda_u32(v22, v54);
			v58 = sub_r(a1, v57);
			v59 = lda_u32(v28, v54);
			v62 = bsl_r(v45, bsl_r(v54, sub_r(v58, v59), v56), splat(0u32 as u32));
			v65 = v62;
			break 'b3;
		} else {
			v65 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		{ let i = words2(iota(0)); stj_u32(v2, v65, |j| (((cx.fp as u64).wrapping_add(4108)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v67 = fla((cx.fp as u64).wrapping_add(4112), 32);
		v68 = add64(a0, splat64(72u64 as u64));
		v69 = lda_u32(v68, v2);
		v71 = ceq_r(v69, splat(2u32 as u32));
		v72 = bic_r(v2, v71);
		{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v72, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32)))))), |j| (((cx.fp as u64).wrapping_add(4112)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v76 = fla((cx.fp as u64).wrapping_add(4116), 32);
		v77 = lda_u32(v68, v2);
		v79 = ceq_r(v77, splat(2u32 as u32));
		v80 = and_r(v2, v79);
		v81 = bic_r(v2, v79);
		v82 = any(&v80);
		if v82 {
			v85 = lda_u32(add64(a0, splat64(64u64 as u64)), v80);
			v86 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
			v87 = sub_r(v85, v86);
			v89 = clt_r(splat(4096u32 as u32), v87);
			v90 = bic_r(v80, v89);
			v91 = bsl_r(v90, v87, splat(4096u32 as u32));
			v94 = v91;
			break 'b6;
		} else {
			v94 = splat(v9 as u32);
			break 'b6;
		}
	}
	v96 = lda_u32(add64(a0, splat64(64u64 as u64)), v81);
	{ let i = words2(iota(0)); stj_u32(v2, bsl_r(v81, v96, v94), |j| (((cx.fp as u64).wrapping_add(4116)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v99 = fla((cx.fp as u64).wrapping_add(4120), 32);
	v100 = ld_u32(((cx.fp as u64).wrapping_add(4112)) as *const u8, iota(0), 32);
	v101 = R(core::array::from_fn(|r| vshlq_u32(v100.0[r], vdupq_n_s32(-7))));
	v103 = lda_u32(add64(a0, splat64(36u64 as u64)), v2);
	v105 = lda_u32(add64(a0, splat64(88u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, add_r(v103, mul_r(add_r(mul_r(add_r(mul_r(a1, v105), v101), splat(6u32 as u32)), a2), splat(64u32 as u32))), |j| (((cx.fp as u64).wrapping_add(4120)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v113 = fla((cx.fp as u64).wrapping_add(4124), 32);
	{ let i = words2(iota(0)); stj_u32(v2, splat(384u32 as u32), |j| (((cx.fp as u64).wrapping_add(4124)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
	v115 = fla((cx.fp as u64).wrapping_add(5120), 32);
	cpyb((cx.fp as u64).wrapping_add(5120), (cx.fp as u64).wrapping_add(4096), &v2, 32);
	return ;
}

/// `phase_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f12682b8cd153da(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v14: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v120: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v149: R<4>;
	let mut v153: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v186: R<4>;
	let mut v190: u64;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v223: R<4>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v244: u32;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v274: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v285: u32;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v307: u64;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v313: R<2>;
	let mut v315: R<2>;
	v14 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v14);
	v42 = lda_u32(add64(v40, splat64(0u64 as u64)), v14);
	v43 = lda_u64(a1, v14);
	v45 = lda_u32(add64(v43, splat64(0u64 as u64)), v14);
	v46 = lda_u64(a1, v14);
	v48 = lda_u32(add64(v46, splat64(4u64 as u64)), v14);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v14, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(v52, v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((cx.fp as u64).wrapping_add(14080), 64);
					v105 = add64(v102, mul64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, cat_w(add_r(splat(32u32 as u32), v52), R([vdupq_n_u32(0); 2]))), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					sta_u32(v105, v98, bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)));
					if v99 {
						v120 = bsl_r(v98, add_r(v52, splat(1u32 as u32)), v52);
						(v51, v52) = (v98, v120);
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
		v55 = (cx.fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (cx.fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (cx.fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (cx.fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (cx.fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (cx.fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (cx.fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((cx.fp as u64).wrapping_add(14080), 64);
		v74 = lda_u64(v39, v14);
		v76 = lda_u8(add64(v74, splat64(48u64 as u64)), v14);
		v77 = v76;
		v78 = (words2(v42)[first(&v14) & 7] as u32);
		v79 = (words2(v77)[first(&v14) & 7] as u32);
		v80 = (words2(v48)[first(&v14) & 7] as u32);
		v81 = iac5895a17e7c95d9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v73, v78, v79, v80);
		v82 = (words2(v45)[first(&v14) & 7] as u32);
		v83 = i95d3bb28e4b6c833(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v14) & 7] as u32);
		v85 = i95d3bb28e4b6c833(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v14, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v14, v91);
		v93 = bic_r(v14, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v123 = add64(a0, splat64(208u64 as u64));
				v124 = lda_u32(v123, v93);
				v126 = cne_r(v124, splat(4294967295u32 as u32));
				v127 = and_r(v93, v126);
				v128 = any(&v127);
				if v128 {
					'b16: {
						v131 = fla((cx.fp as u64).wrapping_add(17920), 80);
						v132 = lda_u32(v123, v127);
						v133 = fla((cx.fp as u64).wrapping_add(20480), 80);
						v134 = (l64(a0)[first(&v127) & 7] as u64);
						v136 = eq64(a0, splat64(v134 as u64));
						v137 = bic_r(v127, v136);
						v138 = any(&v137);
						if v138 {
							idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v127, a0, v132);
							v149 = fla((cx.fp as u64).wrapping_add(34816), 80);
							cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(34816), &v127, 80);
							break 'b16;
						} else {
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v127, v134, v132);
							v153 = fla((cx.fp as u64).wrapping_add(34816), 80);
							cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(34816), &v127, 80);
							break 'b16;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(20480), &v127, 80);
					v157 = lda_u32(v123, v127);
					v158 = lda_u32(v123, v127);
					v159 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v127, a0, v158);
					v161 = lda_u64(add64(v159, splat64(336u64 as u64)), v127);
					v162 = lo::<2, 4>(v161);
					v163 = fla((cx.fp as u64).wrapping_add(17968), 80);
					v164 = ld_u32(((cx.fp as u64).wrapping_add(17968)) as *const u8, iota(0), 80);
					v165 = add_r(v81, splat(8u32 as u32));
					{ let i = words2(v165); stj_u32(v127, v164, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v169 = add_r(v81, splat(208u32 as u32));
					{ let i = words2(v169); stj_u32(v127, v157, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v173 = add_r(v81, splat(144u32 as u32));
					v175 = add64(splat64(a2 as u64), cat_w(v173, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v173); stj_u64(v127, cat_w(v162, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v178 = add_r(v81, splat(4u32 as u32));
					v180 = add64(splat64(a2 as u64), cat_w(v178, R([vdupq_n_u32(0); 2])));
					v181 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v127, v178), 1);
					{ let i = words2(v178); stj_u32(v127, orr_r(v181, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v141 = fla((cx.fp as u64).wrapping_add(17920), 216);
				v142 = (l64(a0)[first(&v93) & 7] as u64);
				v144 = eq64(a0, splat64(v142 as u64));
				v145 = bic_r(v93, v144);
				v146 = any(&v145);
				if v146 {
					id837c129d66a54bd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, a0);
					v186 = fla((cx.fp as u64).wrapping_add(41984), 216);
					cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(41984), &v93, 216);
					break 'b19;
				} else {
					i946a3d3226d15dc3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, v142);
					v190 = (cx.fp as u64).wrapping_add(41984);
					cpy(at((cx.fp as u64).wrapping_add(17920), iota(0), 216), [(v190 as u64); 8], &v93, 216);
					break 'b19;
				}
			}
			'b22: {
				v193 = ld_u32(((cx.fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v194 = (((cx.fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v195 = i269f9abae31e7586(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v93, a2, a5, 1u32, v81, v194, true);
				v196 = ceq_r(v195, R([vdupq_n_u32(0); 2]));
				v197 = v196;
				v198 = bic_r(v93, v197);
				v199 = any(&v198);
				if v199 {
					v201 = i269f9abae31e7586(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v198, a2, a5, 1u32, v83, 0u32, false);
					v203 = bsl_r(v198, ceq_r(v201, R([vdupq_n_u32(0); 2])), v196);
					v206 = v203;
					break 'b22;
				} else {
					v206 = v196;
					break 'b22;
				}
			}
			'b25: {
				v207 = v206;
				v208 = bic_r(v93, v207);
				v209 = any(&v208);
				if v209 {
					v211 = i269f9abae31e7586(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v208, a2, a5, 1u32, v85, 0u32, false);
					v213 = bsl_r(v208, ceq_r(v211, R([vdupq_n_u32(0); 2])), v206);
					v216 = v213;
					break 'b25;
				} else {
					v216 = v206;
					break 'b25;
				}
			}
			v217 = v216;
			v218 = and_r(v93, v217);
			v219 = orr_r(v92, v218);
			v220 = bic_r(v93, v219);
			v221 = any(&v220);
			if v221 {
				'b30: {
					v223 = lda_u64(v39, v220);
					v225 = lda_u32(add64(v223, splat64(12u64 as u64)), v220);
					v226 = cne_r(v225, splat(0u32 as u32));
					v227 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
					v228 = v227;
					v229 = and_r(v220, v228);
					v230 = any(&v229);
					if v230 {
						v233 = (words2(v48)[first(&v229) & 7] as u32);
						v234 = i4d0b91a5053382e5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v229, a2, a5, 1u32, v81, v233);
						v236 = bsl_r(v229, ceq_r(v234, R([vdupq_n_u32(0); 2])), v227);
						v239 = v236;
						break 'b30;
					} else {
						v239 = v227;
						break 'b30;
					}
				}
				'b33: {
					v240 = v239;
					v241 = bic_r(v220, v240);
					v242 = any(&v241);
					if v242 {
						v244 = (words2(v49)[first(&v241) & 7] as u32);
						v245 = i4d0b91a5053382e5(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v241, a2, a5, 1u32, v85, v244);
						v247 = bsl_r(v241, ceq_r(v245, R([vdupq_n_u32(0); 2])), v239);
						v250 = v247;
						break 'b33;
					} else {
						v250 = v239;
						break 'b33;
					}
				}
				v251 = v250;
				v252 = and_r(v220, v251);
				v253 = orr_r(v219, v252);
				v254 = bic_r(v220, v253);
				v255 = any(&v254);
				if v255 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v263 = a2.wrapping_add(336u64);
						(((v263 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						v266 = a2.wrapping_add(344u64);
						(((v266 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						v269 = a2.wrapping_add(352u64);
						(((v269 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v254)] as u64));
						if v255 {
							v274 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v274 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v255 {
									v285 = v274.wrapping_add(4u32);
									if v255 {
										if ((v285 < 432u32)) {
											v274 = v285;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v279 = v226;
						v280 = and_r(v254, v279);
						v281 = any(&v280);
						if v281 {
							v293 = (words2(v48)[first(&v280) & 7] as u32);
							v294 = i57b4da2fa40a55e9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v280, a0, a2, v293, a5);
							v296 = ceq_r(v294, splat(4294967295u32 as u32));
							v297 = and_r(v280, v296);
							v298 = orr_r(v253, v297);
							v299 = bic_r(v280, v298);
							v300 = any(&v299);
							if v300 {
								v307 = a2.wrapping_add(392u64);
								(((v307 as u64)) as *mut u64).write_unaligned((l64(cat_w(v294, R([vdupq_n_u32(0); 2])))[last(&v299)] as u64));
								v303 = v298;
								break 'b48;
							} else {
								v303 = v298;
								break 'b48;
							}
						} else {
							v303 = v253;
							break 'b48;
						}
					}
					v304 = bic_r(v254, v303);
					v305 = any(&v304);
					if v305 {
						v313 = lda_u32(add64(a3, splat64(32u64 as u64)), v304);
						v315 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v304, a5, a4, cat_w(v313, R([vdupq_n_u32(0); 2])));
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
	}
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f34f300ae1240c1(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ia8de328ebc2c75a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `own_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7f801749bf29f0ed(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ib5c6e8034d2831aa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i84634076ed41b79f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i7ff7603e5de00cdd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = (l64(a2)[first(&v1) & 7] as u64);
		v21 = eq64(a2, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i29f5d4e88567486b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
			v28 = lo::<2, 4>(shr64(v26, (32u64 as u32) % 64));
			v29 = lo::<2, 4>(v26);
			v30 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v28, splat(0u32 as u32), 4u32);
			v31 = lo::<2, 4>(v30);
			(v37, v38, v39) = (v1, splat(1u32 as u32), v31);
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v43 = cle_r(v38, v29);
					v44 = and_r(v37, v43);
					v45 = any(&v44);
					if v45 {
						v50 = id7754576868b835c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v44, a0, a1, a2, v28, v38, 1u32, 2u32, add_r(sub_r(a3, v29), v38));
						v52 = bsl_r(v44, add_r(v39, v50), v39);
						if v45 {
							v56 = bsl_r(v44, add_r(v38, splat(1u32 as u32)), v38);
							(v37, v38, v39) = (v44, v56, v52);
							continue 'l3;
						} else {
							v35 = v52;
							break 'b4;
						}
					} else {
						v35 = v39;
						break 'b4;
					}
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i730aae69982e1d5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14, v19, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8013231fb68c2570(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: u32;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i21acf5ae5b510a24(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v113 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20180), 216);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ibaea3367ecf5a70b(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v127 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
			v128 = fla((cx.fp as u64).wrapping_add(33808), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(33808)) as *const u8, iota(0), 64);
			v130 = fla((cx.fp as u64).wrapping_add(33812), 64);
			v131 = ld_u32(((cx.fp as u64).wrapping_add(33812)) as *const u8, iota(0), 64);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
			v133 = (((cx.fp as u64).wrapping_add(33808).wrapping_add(first(&v95) as u64 * 64)) as *const u32).read_unaligned();
			i0e01d7dcbe1ae4dd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v126, 12u32, v127, v133, v131, v132, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i802477b4cda94e39(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) {
	let mut v3: R<2>;
	let mut v13: R<4>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<2, 4>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 2])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 2]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<2, 4>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<2, 4>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 2]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<2, 4>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<2, 4>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `rr_lang_name`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8033b2ea833f4286(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (cx.fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (cx.fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (cx.fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (cx.fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (cx.fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i803aa747e981cb81(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

