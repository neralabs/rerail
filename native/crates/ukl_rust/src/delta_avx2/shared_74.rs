//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff324851cead1553(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<1>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<1>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<1>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<1>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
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
					v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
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
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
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
					v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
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
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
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
					v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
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
					v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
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
					v333 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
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
					v370 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words1(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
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
				v407 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words1(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff3577c804cb50b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: i32;
	let mut v31: R<1>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<1>;
	let mut v41: R<1>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = idda4197ce97cd3db(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, a0, v17);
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

/// `work_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff39f522388ce56c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v23: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	v1 = k;
	v23 = (!63u32);
	v26 = add64(a0, splat64(((((623u32 & v23)) as u64)) as u64));
	v29 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((cx.fp as u64).wrapping_add(3072), 64);
	{ let i = words1(iota(0)); stj_u64(v1, v26, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, a1, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v29, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(64u32 as u32), |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v33, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v36, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v44, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v47, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v50, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v53, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v61, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v64, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, v67, |j| (((cx.fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
	return ;
}

/// `probe_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4500dab1feb1e7(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v183: u32;
	let mut v184: bool;
	let mut v131: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v151: R<1>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v164: i64;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: u64;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v262: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v281: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v518: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v299: u64;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v334: u64;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v502: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v390: R<1>;
	let mut v400: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v418: bool;
	let mut v408: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v453: R<1>;
	let mut v429: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v459: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: u32;
	let mut v499: u32;
	let mut v484: u32;
	let mut v470: R<2>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v471: R<2>;
	let mut v478: u32;
	let mut v482: R<1>;
	let mut v466: i64;
	let mut v468: R<2>;
	let mut v490: u32;
	let mut v493: u32;
	'b3: {
		v12 = k;
		v51 = fla((cx.fp as u64).wrapping_add(512), 80);
		v52 = fla((cx.fp as u64).wrapping_add(3072), 80);
		ib31f8af395a9755b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
		v54 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
		v58 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v62 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v72 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v75 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v12) & 7] as *const u8, (v75 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v70)[last(&v12)] as u32));
		v81 = a0.wrapping_add(328u64);
		(((v81 as u64)) as *mut u32).write_unaligned((words1(v66)[last(&v12)] as u32));
		v83 = a0.wrapping_add(332u64);
		(((v83 as u64)) as *mut u32).write_unaligned((words1(v68)[last(&v12)] as u32));
		v85 = a0.wrapping_add(320u64);
		(((v85 as u64)) as *mut u32).write_unaligned(2u32);
		v87 = ceq_r(v68, v66);
		v88 = v87;
		v89 = bic_r(v12, v88);
		v90 = a0.wrapping_add(304u64);
		v91 = (((base_on(&v89, (v90 as u64)) as u64)) as *const u32).read_unaligned();
		v92 = (v91 == 0u32);
		if v92 {
			v95 = (((base_on(&v89, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v97 = bsl_r(v89, splat(if ((v95 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
			v100 = v97;
			break 'b3;
		} else {
			v100 = splat(if v92 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v102 = orr_r(v87, v100);
	v103 = and_r(v12, v102);
	v104 = bic_r(v12, v103);
	v105 = any(&v104);
	if v105 {
		'b10: {
			v107 = v74;
			v108 = and_r(v104, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v90 as u64)) as *const u32).read_unaligned();
				if ((v112 == 0u32)) {
					v120 = orr_r(v103, v108);
					v116 = v120;
					break 'b10;
				} else {
					if v109 {
						'b19: {
							v123 = a0.wrapping_add(280u64);
							v124 = (((v123 as u64)) as *const u64).read_unaligned();
							if ((((((v124.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v131 = (((v123 as u64)) as *const u64).read_unaligned();
								v139 = lda_u64(add64(v58, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v131.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
								v142 = v139;
								break 'b19;
							} else {
								v142 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v144 = eq64(v142, splat64(0u64 as u64));
						v145 = and_r(v108, v144);
						v146 = orr_r(v103, v145);
						v147 = bic_r(v108, v146);
						v148 = any(&v147);
						if v148 {
							v151 = lda_u32(add64(v58, splat64(632u64 as u64)), v147);
							(((v85 as u64)) as *mut u32).write_unaligned(3u32);
							v153 = a0.wrapping_add(344u64);
							v155 = v142;
							(((v153 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v155, mul64(splat64(4u64 as u64), add64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v147)] as u64));
							v164 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v147, a0, 0u32);
							v177 = lda_u32(add64(v58, add64(v142, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v164 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v151)), R([vdupq_n_u32(0); 1])))), v147);
							(((v81 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v147)] as u32));
							(((v83 as u64)) as *mut u32).write_unaligned(0u32);
							v180 = orr_r(v146, v147);
							v116 = v180;
							break 'b10;
						} else {
							v116 = v146;
							break 'b10;
						}
					} else {
						v116 = v103;
						break 'b10;
					}
				}
			} else {
				v116 = v103;
				break 'b10;
			}
		}
		v117 = bic_r(v104, v116);
		v118 = any(&v117);
		if v118 {
			'b20: {
				v183 = (((v90 as u64)) as *const u32).read_unaligned();
				v184 = (v183 != 0u32);
				if v184 {
					v187 = i6442bea07cbbf351(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, a1);
					v188 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
					v191 = v188;
					break 'b20;
				} else {
					v191 = splat(if v184 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v192 = v191;
				v193 = and_r(v117, v192);
				v194 = any(&v193);
				if v194 {
					v196 = (((v81 as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v196);
					v198 = orr_r(v116, v193);
					v201 = v198;
					break 'b25;
				} else {
					v201 = v116;
					break 'b25;
				}
			}
			v202 = bic_r(v117, v201);
			v203 = any(&v202);
			if v203 {
				v205 = i4005e1b07f182a46(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v202, splat64(a0 as u64), v51);
				v206 = v205;
				v207 = and_r(v202, v206);
				v208 = orr_r(v201, v207);
				v209 = bic_r(v202, v208);
				v210 = any(&v209);
				if v210 {
					v213 = (((v90 as u64)) as *const u32).read_unaligned();
					if ((v213 == 0u32)) {
						return ;
					} else {
						if v210 {
							(v221, v222) = (v209, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v223 = any(&v221);
									if v223 {
										'b40: {
											v225 = (((v90 as u64)) as *const u32).read_unaligned();
											v226 = clt_r(v222, splat(v225 as u32));
											v228 = and_r(v226, clt_r(v222, v72));
											v229 = v228;
											v230 = and_r(v221, v229);
											v231 = any(&v230);
											if v231 {
												v236 = lda_u8(add64(v60, cat_w(v222, R([vdupq_n_u32(0); 1]))), v230);
												v237 = v236;
												v239 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v246 = bsl_r(v230, ceq_r(v237, and_r((lo::<1, 2>(shrv64(splat64(v239 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v222), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v228);
												v249 = v246;
												break 'b40;
											} else {
												v249 = v228;
												break 'b40;
											}
										}
										v250 = v249;
										v251 = and_r(v221, v250);
										v252 = any(&v251);
										if v252 {
											v255 = bsl_r(v251, add_r(v222, splat(1u32 as u32)), v222);
											v256 = bic_r(v251, v208);
											(v221, v222) = (v256, v255);
											continue 'l34;
										} else {
											(v259, v260, v261) = (v209, 0u32, v208);
											break 'b39;
										}
									} else {
										(v259, v260, v261) = (v209, 0u32, v208);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v262 = any(&v259);
										if v262 {
											'b48: {
												v268 = (v260 < 2u32);
												if v268 {
													v271 = (((v90 as u64)) as *const u32).read_unaligned();
													v273 = bsl_r(v259, clt_r(v222, splat(v271 as u32)), splat(if v268 { u32::MAX } else { 0 }));
													v276 = v273;
													break 'b48;
												} else {
													v276 = splat(if v268 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v277 = v276;
											v278 = and_r(v259, v277);
											v279 = any(&v278);
											if v279 {
												'b58: {
													v281 = (v260 == 1u32);
													if v281 {
														v284 = (((v90 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v278, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b58;
													} else {
														v289 = splat(if v281 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v291 = and_r(v289, ne64(v62, splat64(0u64 as u64)));
													v294 = and_r(v291, cne_r(v64, splat(2u32 as u32)));
													v295 = and_r(v278, v294);
													v296 = any(&v295);
													if v296 {
														v299 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v303 = i2335d2297696ed9a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v295, v62, splat(((((v299.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v305 = ne64(v303, splat64(0u64 as u64));
														v306 = and_r(v295, v305);
														v307 = any(&v306);
														if v307 {
															'b73: {
																v314 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v315 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, a0, 0u32);
																v316 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v317 = (l64(v303)[first(&v306) & 7] as u64);
																v319 = eq64(v303, splat64(v317 as u64));
																v320 = bic_r(v306, v319);
																v321 = any(&v320);
																if v321 {
																	iff8c0c70cc10b37a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v303, splat64(v315 as u64));
																	v325 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																} else {
																	ic7327d1515d7d565(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v317, v315);
																	v329 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v306, 8);
															(((v85 as u64)) as *mut u32).write_unaligned(5u32);
															v334 = a0.wrapping_add(340u64);
															v336 = add64(v303, splat64(136u64 as u64));
															v338 = sub64(v336, v62);
															(((v334 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v306)] as u32));
															v342 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v81 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v306)] as u32));
															v344 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v345 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v83 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v306)] as u32));
															v347 = orr_r(v261, v306);
															v310 = v347;
															break 'b68;
														} else {
															v310 = v261;
															break 'b68;
														}
													} else {
														v310 = v261;
														break 'b68;
													}
												}
												'b75: {
													v311 = bic_r(v278, v310);
													v312 = any(&v311);
													if v312 {
														v349 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v311, 80);
														v351 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v352 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v311, v353);
														v355 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v311, 0u32, v310);
														'l74: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(splat(v366 as u32), v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	'b84: {
																		v376 = i19bab90c717a5fd6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v51, v366);
																		v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v372);
																		v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v372);
																		v381 = (v260 == 0u32);
																		if v381 {
																			v384 = ceq_r(v380, splat(2u32 as u32));
																			v385 = v384;
																			v386 = and_r(v372, v385);
																			v387 = (((base_on(&v386, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v390 = and_r(and_r(v384, cge_r(v378, splat(v387 as u32))), splat(1));
																			v400 = v390;
																			break 'b84;
																		} else {
																			v392 = ceq_r(v380, splat(0u32 as u32));
																			v393 = v392;
																			v394 = and_r(v372, v393);
																			v395 = (((base_on(&v394, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v398 = and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1));
																			v400 = v398;
																			break 'b84;
																		}
																	}
																	v401 = cne_r(v400, R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v372, 0u32, v401);
																	'l85: loop {
																		'b90: {
																			v406 = any(&v403);
																			if v406 {
																				'b91: {
																					v417 = (((v90 as u64)) as *const u32).read_unaligned();
																					v418 = (v404 < v417);
																					if v418 {
																						v421 = bsl_r(v403, v405, splat(if v418 { u32::MAX } else { 0 }));
																						v424 = v421;
																						break 'b91;
																					} else {
																						v424 = splat(if v418 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v425 = v424;
																				v426 = and_r(v403, v425);
																				v427 = any(&v426);
																				if v427 {
																					v429 = add64(v376, splat64(8u64 as u64));
																					v433 = lda_u16(add64(v429, splat64(((2u32.wrapping_mul(v404) as u64)) as u64)), v426);
																					v434 = v433;
																					v436 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v443 = bsl_r(v426, ceq_r(v434, splat(((((v436.wrapping_shr(((4u32.wrapping_mul(v404) as u64)) as u32) as u32)) & 15u32)) as u32)), v405);
																					v444 = bic_r(v426, v367);
																					v445 = any(&v444);
																					if v445 {
																						v448 = v404.wrapping_add(1u32);
																						(v403, v404, v405) = (v444, v448, v443);
																						continue 'l85;
																					} else {
																						v408 = v443;
																						break 'b90;
																					}
																				} else {
																					v408 = v405;
																					break 'b90;
																				}
																			} else {
																				v408 = v405;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v409 = bic_r(v372, v367);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v367);
																			v415 = any(&v414);
																			if v415 {
																				if v381 {
																					(((v85 as u64)) as *mut u32).write_unaligned(4u32);
																					ic82bfe2998009937(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, splat64(a0 as u64), v376);
																					v459 = orr_r(v367, v414);
																					v453 = v459;
																					break 'b98;
																				} else {
																					if v415 {
																						'b109: {
																							if v415 {
																								v484 = (((v90 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v484)) {
																									(v464, v465) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v466 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, a0, v465);
																										v468 = i4d2c86dfba79c884(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v464, splat64(((v466 as u64)) as u64));
																										if v415 {
																											v490 = v465.wrapping_add(1u32);
																											if v415 {
																												v493 = (((v90 as u64)) as *const u32).read_unaligned();
																												if ((v490 < v493)) {
																													(v464, v465) = (v468, v490);
																													continue 'l110;
																												} else {
																													v470 = v468;
																													break 'b109;
																												}
																											} else {
																												v470 = v468;
																												break 'b109;
																											}
																										} else {
																											v470 = v468;
																											break 'b109;
																										}
																									}
																								} else {
																									v470 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v470 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v471 = i416a141ec33a856e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v366, v470);
																						(((v85 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v366);
																						(((v81 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v471, (32u64 as u32) % 64))))[last(&v414)] as u32));
																						v478 = (((v81 as u64)) as *const u32).read_unaligned();
																						(((v83 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v478 as u32), (lo::<1, 2>(v471))))[last(&v414)] as u32));
																						v482 = orr_r(v367, v414);
																						v453 = v482;
																						break 'b98;
																					} else {
																						v453 = v367;
																						break 'b98;
																					}
																				}
																			} else {
																				v453 = v367;
																				break 'b98;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v499 = v366.wrapping_add(1u32);
																			(v365, v366, v367) = (v454, v499, v453);
																			continue 'l74;
																		} else {
																			v361 = v453;
																			break 'b75;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b75;
																}
															} else {
																v361 = v367;
																break 'b75;
															}
														}
													} else {
														v361 = v310;
														break 'b75;
													}
												}
												v362 = bic_r(v278, v361);
												v363 = any(&v362);
												if v363 {
													v502 = v260.wrapping_add(1u32);
													(v259, v260, v261) = (v362, v502, v361);
													continue 'l39;
												} else {
													v264 = v361;
													break 'b47;
												}
											} else {
												v264 = v261;
												break 'b47;
											}
										} else {
											v264 = v261;
											break 'b47;
										}
									}
									v265 = bic_r(v209, v264);
									v266 = any(&v265);
									if v266 {
										v506 = ceq_r(v222, splat(0u32 as u32));
										v507 = and_r(v265, v506);
										v508 = orr_r(v264, v507);
										v509 = bic_r(v265, v508);
										v510 = any(&v509);
										if v510 {
											(v515, v516, v517) = (v509, v66, v68);
											'l57: loop {
												'b65: {
													v518 = any(&v515);
													if v518 {
														v526 = clt_r(v516, v517);
														v527 = and_r(v515, v526);
														v528 = any(&v527);
														if v528 {
															v532 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v516, v517).0[r], vdupq_n_s32(-1))));
															v533 = i692c48c5a292939b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v527, splat64(a0 as u64), v51, v532, v222);
															v535 = R(core::array::from_fn::<_, 1, _>(|r| vcltq_s32(vreinterpretq_s32_u32(v533.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v536 = and_r(v527, v535);
															v537 = bic_r(v527, v535);
															v539 = bsl_r(v536, add_r(v532, splat(1u32 as u32)), v516);
															v540 = bsl_r(v537, v532, v517);
															v541 = bic_r(v527, v508);
															(v515, v516, v517) = (v541, v539, v540);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v85 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v222)[last(&v509)] as u32));
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v516)[last(&v509)] as u32));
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

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff5355e01ce60cf8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i931d928017c48825(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i50d542366b8f6bc5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i9404ad7318548b56(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i724dac2a258c32d9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v140, a30, a31, a27, v78);
			i4123a4ccbc0576bd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff548679effbc243(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v18: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		if ((v8 == 4294967295u32)) {
			v18 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v12 = ib3d5dbaaa26f520f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, v8, 0u32, a1);
			v14 = ceq_r(v12, splat(4294967295u32 as u32));
			v15 = bic_r(v0, v14);
			v16 = any(&v15);
			if v16 {
				v20 = i4c7307c558e21349(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v8, v12);
				v21 = fla((cx.fp as u64).wrapping_add(14592), 80);
				i2202e22e08a02fbd(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, a0, v20);
				v23 = fla((cx.fp as u64).wrapping_add(26624), 80);
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v15, 80);
				v25 = id17187d43c70d98f(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v15, v21, v12, splat(1u32 as u32));
				v27 = bsl_r(v15, (lo::<1, 2>(v25)), splat(4294967295u32 as u32));
				v18 = v27;
				break 'b3;
			} else {
				v18 = splat(4294967295u32 as u32);
				break 'b3;
			}
		}
	}
	return v18;
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff6b0bd36659001c(cx: Cx) {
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
	i8bb5c05c677897aa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `perm_span`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8c0c70cc10b37a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = ia6d1f117315bd855(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla((cx.fp as u64).wrapping_add(1280), 8);
		zrob((cx.fp as u64).wrapping_add(1280), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla((cx.fp as u64).wrapping_add(1284), 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i6c565142e26d62ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i6c565142e26d62ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i6c565142e26d62ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64).wrapping_add(1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla((cx.fp as u64).wrapping_add(1536), 8);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1280), &v2, 8);
	return ;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb7534e6108f510(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v23 = i7cb11c82cca49967(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v21)));
	v29 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v35 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v37 = i7cb11c82cca49967(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v35)));
	v43 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v49 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v55 = lda_u64(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
	v57 = i7cb11c82cca49967(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, (lo::<1, 2>(v55)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v23, v29), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words1(iota(0)); stj_u64(v1, add64(v37, v43), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words1(iota(0)); stj_u64(v1, v57, |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	i6adb930c402869e1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffb9b014e026743a(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffed33fab506d177(cx: Cx) {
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
	i115c539deaef0f75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

