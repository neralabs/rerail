//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacbe0f8e63d9b73d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v115: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v153: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v170: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v184: R<1>;
	let mut v190: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v207: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v227: u32;
	let mut v233: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v237: u32;
	let mut v239: u32;
	let mut v241: u32;
	let mut v244: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v264: u32;
	let mut v270: u32;
	let mut v271: u64;
	let mut v273: u32;
	let mut v274: u32;
	let mut v276: u32;
	let mut v278: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u32;
	let mut v295: R<1>;
	let mut v301: u32;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	let mut v311: u32;
	let mut v313: u32;
	let mut v315: u32;
	let mut v318: u32;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v332: R<1>;
	let mut v338: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v347: u32;
	let mut v348: u32;
	let mut v350: u32;
	let mut v352: u32;
	let mut v355: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: u64;
	let mut v367: u32;
	let mut v369: R<1>;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v392: u32;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v398: u64;
	let mut v399: u32;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: R<1>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v12);
	v65 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v12, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v12, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v12, v109);
			v111 = bic_r(v12, v110);
			v112 = any(&v111);
			if v112 {
				'b12: {
					v114 = v79.wrapping_add(20u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v115.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v122 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v123 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v122);
						v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v126 = 320u32.wrapping_add(v125);
						v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
						v133 = v130;
						break 'b12;
					} else {
						v133 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v135 = clt_r(v102, splat(v133 as u32));
					v136 = and_r(v111, v135);
					v137 = any(&v136);
					if v137 {
						v139 = v76.wrapping_add(8u64);
						v140 = (((v139 as u64)) as *const u32).read_unaligned();
						v141 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v136, v62, v140);
						v142 = (((v139 as u64)) as *const u32).read_unaligned();
						v143 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v136, v62, v142);
						v145 = (((v143.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v147 = add_r(splat(v145 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v141 as u64))) as *mut u8, v147, 1, v136, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v153 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v153.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v159 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v160 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v159);
						v162 = (((v160.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v163 = 320u32.wrapping_add(v162);
						v165 = (((v160.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v167 = v163.wrapping_sub(v165).checked_div(4u32).unwrap_or(0);
						v170 = v167;
						break 'b18;
					} else {
						v170 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v172 = clt_r(v102, splat(v170 as u32));
					v173 = and_r(v111, v172);
					v174 = any(&v173);
					if v174 {
						v176 = v76.wrapping_add(12u64);
						v177 = (((v176 as u64)) as *const u32).read_unaligned();
						v178 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v173, v62, v177);
						v179 = (((v176 as u64)) as *const u32).read_unaligned();
						v180 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v173, v62, v179);
						v182 = (((v180.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v184 = add_r(splat(v182 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v178 as u64))) as *mut u8, v184, 1, v173, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v190 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v190.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v196 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v197 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v196);
						v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v200 = 320u32.wrapping_add(v199);
						v202 = (((v197.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v204 = v200.wrapping_sub(v202).checked_div(4u32).unwrap_or(0);
						v207 = v204;
						break 'b24;
					} else {
						v207 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v209 = clt_r(v102, splat(v207 as u32));
					v210 = and_r(v111, v209);
					v211 = any(&v210);
					if v211 {
						v213 = v76.wrapping_add(16u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v210, v62, v214);
						v216 = (((v213 as u64)) as *const u32).read_unaligned();
						v217 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v210, v62, v216);
						v219 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v221 = add_r(splat(v219 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v215 as u64))) as *mut u8, v221, 1, v210, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v227 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v227.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v233 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v234 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v233);
						v236 = (((v234.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v237 = 320u32.wrapping_add(v236);
						v239 = (((v234.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v241 = v237.wrapping_sub(v239).checked_div(4u32).unwrap_or(0);
						v244 = v241;
						break 'b30;
					} else {
						v244 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v246 = clt_r(v102, splat(v244 as u32));
					v247 = and_r(v111, v246);
					v248 = any(&v247);
					if v248 {
						v250 = v76.wrapping_add(20u64);
						v251 = (((v250 as u64)) as *const u32).read_unaligned();
						v252 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v247, v62, v251);
						v253 = (((v250 as u64)) as *const u32).read_unaligned();
						v254 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v247, v62, v253);
						v256 = (((v254.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v258 = add_r(splat(v256 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v252 as u64))) as *mut u8, v258, 1, v247, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v264 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v264.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v270 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v271 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v270);
						v273 = (((v271.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v274 = 320u32.wrapping_add(v273);
						v276 = (((v271.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v278 = v274.wrapping_sub(v276).checked_div(4u32).unwrap_or(0);
						v281 = v278;
						break 'b36;
					} else {
						v281 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v283 = clt_r(v102, splat(v281 as u32));
					v284 = and_r(v111, v283);
					v285 = any(&v284);
					if v285 {
						v287 = v76.wrapping_add(24u64);
						v288 = (((v287 as u64)) as *const u32).read_unaligned();
						v289 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v284, v62, v288);
						v290 = (((v287 as u64)) as *const u32).read_unaligned();
						v291 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v284, v62, v290);
						v293 = (((v291.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v295 = add_r(splat(v293 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v289 as u64))) as *mut u8, v295, 1, v284, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v301 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v307 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v308 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v307);
						v310 = (((v308.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v311 = 320u32.wrapping_add(v310);
						v313 = (((v308.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v315 = v311.wrapping_sub(v313).checked_div(4u32).unwrap_or(0);
						v318 = v315;
						break 'b42;
					} else {
						v318 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v320 = clt_r(v102, splat(v318 as u32));
					v321 = and_r(v111, v320);
					v322 = any(&v321);
					if v322 {
						v324 = v76.wrapping_add(28u64);
						v325 = (((v324 as u64)) as *const u32).read_unaligned();
						v326 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v321, v62, v325);
						v327 = (((v324 as u64)) as *const u32).read_unaligned();
						v328 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v321, v62, v327);
						v330 = (((v328.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v332 = add_r(splat(v330 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v326 as u64))) as *mut u8, v332, 1, v321, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v338 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v338.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v344 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v345 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v344);
						v347 = (((v345.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v348 = 320u32.wrapping_add(v347);
						v350 = (((v345.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v352 = v348.wrapping_sub(v350).checked_div(4u32).unwrap_or(0);
						v355 = v352;
						break 'b48;
					} else {
						v355 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v357 = clt_r(v102, splat(v355 as u32));
					v358 = and_r(v111, v357);
					v359 = any(&v358);
					if v359 {
						v361 = v76.wrapping_add(32u64);
						v362 = (((v361 as u64)) as *const u32).read_unaligned();
						v363 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v358, v62, v362);
						v364 = (((v361 as u64)) as *const u32).read_unaligned();
						v365 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v358, v62, v364);
						v367 = (((v365.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v369 = add_r(splat(v367 as u32), mul_r(splat(4u32 as u32), v102));
						stg_u32_o((0u64.wrapping_add((v363 as u64))) as *mut u8, v369, 1, v358, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v375 = (((v114 as u64)) as *const u32).read_unaligned();
					if ((((v375.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v381 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v382 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v111, v62, v381);
						v384 = (((v382.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v385 = 320u32.wrapping_add(v384);
						v387 = (((v382.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v389 = v385.wrapping_sub(v387).checked_div(4u32).unwrap_or(0);
						v392 = v389;
						break 'b54;
					} else {
						v392 = 0u32;
						break 'b54;
					}
				}
				v394 = clt_r(v102, splat(v392 as u32));
				v395 = and_r(v111, v394);
				v396 = any(&v395);
				if v396 {
					v398 = v76.wrapping_add(36u64);
					v399 = (((v398 as u64)) as *const u32).read_unaligned();
					v400 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v395, v62, v399);
					v401 = (((v398 as u64)) as *const u32).read_unaligned();
					v402 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v395, v62, v401);
					v404 = (((v402.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v406 = add_r(splat(v404 as u32), mul_r(splat(4u32 as u32), v102));
					stg_u32_o((0u64.wrapping_add((v400 as u64))) as *mut u8, v406, 1, v395, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `intern_made_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaceb25e7c414d3e0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i6e5d9dfdc950fbec(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad60fffd3474c54f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = ica2e75ba799b2ecc(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v9 = i3b801c533cee4ea9(cx, fp.wrapping_add(2048), v0, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `drop_parts_drop_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iada9467d56ca3a4f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v108: R<1>;
	let mut v105: u32;
	let mut v106: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v122: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: u32;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v147: u32;
	let mut v166: R<1>;
	let mut v169: u64;
	let mut v170: u32;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v216: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: i64;
	let mut v225: i32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v230: R<2>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: u32;
	v7 = k;
	v48 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(191488), v7);
	v59 = (fp as u64).wrapping_add(208384);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(191488), v7, a29);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(191488), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v82 = a29.wrapping_sub(v66);
			v84 = ceq_r(a30, splat(0u32 as u32));
			v85 = and_r(v7, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v88 = a27.wrapping_add(0u64);
					v93 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v94 = (v82 >= v93);
					if v94 {
						v108 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v105 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v106 = (v105 != 0u32);
							if v106 {
								v121 = splat(if v106 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v117 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v119 = bsl_r(v85, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
								v121 = v119;
								break 'b13;
							}
						}
						v122 = bsl_r(v85, v121, splat(if v94 { u32::MAX } else { 0 }));
						v108 = v122;
						break 'b8;
					}
				}
				v109 = v108;
				v110 = bic_r(v85, v109);
				v112 = (words1(bsl_r(v110, splat(0u32 as u32), splat(1u32 as u32)))[first(&v85) & 7] as u32);
				(((v88 as u64)) as *mut u32).write_unaligned(v112);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v99 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v100 = (v99 != 0u32);
		if v100 {
			return ;
		} else {
			v125 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v73 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
			v128 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i66e97e4abdc83e73(cx, fp.wrapping_add(191488), v7, v56, v128);
			v131 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i66e97e4abdc83e73(cx, fp.wrapping_add(191488), v7, v56, v131);
			v133 = (((v125 as u64)) as *const u64).read_unaligned();
			v134 = (v133 as u32);
			v135 = fla((fp as u64).wrapping_add(22016), 5200);
			v136 = i8eb34f71486cbeb3(cx, fp.wrapping_add(191488), v7, splat64(v56 as u64), v134, v135);
			v138 = (((v129.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v139 = (v138 as u32);
			(v141, v142, v143) = (v7, a30, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v144 = any(&v141);
					if v144 {
						v150 = clt_r(v142, splat(v139 as u32));
						v151 = and_r(v141, v150);
						v152 = any(&v151);
						if v152 {
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v142));
							v159 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v151, v156), 1);
							v160 = (words1(v136)[first(&v151) & 7] as u32);
							v161 = i188bb57f4a453d9c(cx, fp.wrapping_add(191488), v151, v135, v160, v159, 0u64, splat(0u32 as u32), (0i64 as i32));
							v163 = bsl_r(v151, add_r(v143, v161), v143);
							if v152 {
								v166 = add_r(v142, splat(a31 as u32));
								(v141, v142, v143) = (v151, v166, v163);
								continue 'l14;
							} else {
								v146 = v163;
								break 'b19;
							}
						} else {
							v146 = v143;
							break 'b19;
						}
					} else {
						v146 = v143;
						break 'b19;
					}
				}
				'b24: {
					v147 = ia43636c3b758e0e4(cx, fp.wrapping_add(191488), v7, v146, a30, a31, a27);
					if v86 {
						v169 = a28.wrapping_add(0u64);
						v170 = i30699617d0fb6e4e(cx, fp.wrapping_add(191488), v85, v132, v147);
						(((v169 as u64)) as *mut u32).write_unaligned(v170);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v176 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v176 == 4294967295u32)) {
					return ;
				} else {
					if ((0u32 < v139)) {
						(v182, v183) = (0u32, splat(0u32 as u32));
						'l29: loop {
							'b32: {
								v184 = add_r(splat(v182 as u32), a30);
								v186 = clt_r(v184, splat(v139 as u32));
								v187 = and_r(v7, v186);
								v188 = bic_r(v7, v186);
								v189 = any(&v187);
								if v189 {
									v194 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v197 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v187, v194), 1);
									v198 = (words1(v136)[first(&v187) & 7] as u32);
									v199 = i188bb57f4a453d9c(cx, fp.wrapping_add(191488), v187, v135, v198, v197, 0u64, splat(0u32 as u32), (0i64 as i32));
									v202 = v199;
									break 'b32;
								} else {
									v202 = splat(v48 as u32);
									break 'b32;
								}
							}
							'b35: {
								v203 = bsl_r(v188, splat(0u32 as u32), v202);
								v204 = fla((fp as u64).wrapping_add(190464), 8);
								v205 = fla((fp as u64).wrapping_add(190720), 8);
								i2ee68e75e51aa43e(cx, fp.wrapping_add(191488), v7, v203, a30, a31, a27);
								v207 = fla((fp as u64).wrapping_add(194560), 8);
								cpyb((fp as u64).wrapping_add(190720), (fp as u64).wrapping_add(194560), &v7, 8);
								cpyb((fp as u64).wrapping_add(190464), (fp as u64).wrapping_add(190720), &v7, 8);
								v211 = cne_r(v203, splat(0u32 as u32));
								v212 = and_r(v7, v211);
								v213 = any(&v212);
								if v213 {
									v216 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v184));
									v219 = ld_u64((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v212, v216), 1);
									v220 = add_r(splat(v176 as u32), v183);
									v221 = ld_u32(((fp as u64).wrapping_add(190464)) as *const u8, iota(0), 8);
									v222 = add_r(v220, v221);
									v223 = (fp as u64).wrapping_add(21000);
									v224 = (((v223 as u64)) as *const i64).read_unaligned();
									v225 = (v224 as i32);
									v226 = (words1(v136)[first(&v212) & 7] as u32);
									v227 = i188bb57f4a453d9c(cx, fp.wrapping_add(191488), v212, v135, v226, v219, v132, v222, v225);
									break 'b35;
								} else {
									break 'b35;
								}
							}
							v230 = fla((fp as u64).wrapping_add(190468), 8);
							v231 = ld_u32(((fp as u64).wrapping_add(190468)) as *const u8, iota(0), 8);
							v232 = add_r(v183, v231);
							v233 = any(&v7);
							if v233 {
								v235 = v182.wrapping_add(a31);
								if v233 {
									if ((v235 < v139)) {
										(v182, v183) = (v235, v232);
										continue 'l29;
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
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iada94e96ace69ef7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = i013eacc1fedd3e2a(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = i013eacc1fedd3e2a(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = i661884df094f6da1(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i661884df094f6da1(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i8f47d2376fc35110(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `runs_first`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadb44487dcdbb175(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v2); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `enc_sampled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadf286a6a38b92ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae48f59639ac331d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i32;
	let mut v17: i32;
	let mut v20: u32;
	let mut v25: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i32);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v20 = (v14.wrapping_add(v17.wrapping_mul((8i64 as i32))) as u32);
	v25 = (((v8.wrapping_add(((v20.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `k0_regex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae4991df8c978d15(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v88: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v113: R<1>;
	let mut v114: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: u64;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v307: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v260: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<1>;
	let mut v288: R<1>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: i64;
	let mut v302: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v293: R<1>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a7)[first(&v2) & 7] as u64);
		v41 = eq64(a7, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			'b7: {
				v46 = if8caebb08d86f953(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					v56 = add64(a0, splat64(8u64 as u64));
					v57 = lda_u64(v56, v49);
					v58 = add64(a0, splat64(40u64 as u64));
					v59 = lda_u64(v56, v49);
					v60 = i4134f4f4946c6a9d(cx, fp.wrapping_add(7680), v49, v57, v58, v59, v46);
					(v84, v85, v86, v87) = (v49, v60, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l6: loop {
						v88 = any(&v84);
						if v88 {
							v91 = cne_r(v85, splat(4294967295u32 as u32));
							v92 = and_r(v84, v91);
							v93 = any(&v92);
							if v93 {
								v96 = icbbaaa781bb4849e(cx, fp.wrapping_add(6656), v92, a0, v85);
								v97 = v96;
								v98 = and_r(v92, v97);
								v100 = ceq_r(v86, splat(0u32 as u32));
								v101 = and_r(v98, v100);
								v102 = bsl_r(v101, v85, v87);
								v104 = bsl_r(v98, add_r(v86, splat(1u32 as u32)), v86);
								if v93 {
									v107 = i52292fda7f7fe1a5(cx, fp.wrapping_add(6656), v92, a0, v46, v85);
									(v84, v85, v86, v87) = (v92, v107, v104, v102);
									continue 'l6;
								} else {
									(v63, v64) = (v104, v102);
									break 'b7;
								}
							} else {
								(v63, v64) = (v86, v87);
								break 'b7;
							}
						} else {
							(v63, v64) = (v86, v87);
							break 'b7;
						}
					}
				} else {
					(v63, v64) = (splat(0u32 as u32), splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			'b14: {
				v65 = ne64(a5, splat64((0i64 as i64) as u64));
				v66 = v65;
				v67 = and_r(v2, v66);
				v69 = lda_u64(add64(a0, splat64(264u64 as u64)), v67);
				v70 = eq64(a5, v69);
				v71 = v70;
				v72 = bic_r(v67, v71);
				v73 = add64(a0, splat64(256u64 as u64));
				v74 = lda_u64(v73, v72);
				v75 = eq64(a5, v74);
				v80 = and_r(v65, orr_r(v70, and_r(v75, ceq_r(v63, splat(3u32 as u32)))));
				v81 = and_r(v2, v80);
				v82 = any(&v81);
				if v82 {
					sta_u32(a7, v81, a4);
					(v113, v114) = (v81, 19u32);
					break 'b14;
				} else {
					(v113, v114) = (v11, v17);
					break 'b14;
				}
			}
			v115 = bic_r(v2, v113);
			v116 = any(&v115);
			if v116 {
				'b21: {
					v118 = ceq_r(v64, splat(4294967295u32 as u32));
					v119 = v118;
					v120 = bic_r(v115, v119);
					v121 = any(&v120);
					if v121 {
						v124 = fla((fp as u64).wrapping_add(3072), 24);
						v125 = i5a0ee3bc7781e8b4(cx, fp.wrapping_add(6656), v120, a0, v64, v124);
						v127 = bsl_r(v120, ceq_r(v125, R([vdupq_n_u32(0); 1])), v118);
						v130 = v127;
						break 'b21;
					} else {
						v130 = v118;
						break 'b21;
					}
				}
				v131 = v130;
				v132 = and_r(v115, v131);
				v133 = bsl_r(v132, splat(4294967295u32 as u32), splat(v114 as u32));
				v134 = orr_r(v113, v132);
				v135 = bic_r(v115, v134);
				v136 = any(&v135);
				if v136 {
					'b26: {
						v138 = and_r(v135, v66);
						v139 = add64(a0, splat64(248u64 as u64));
						v140 = lda_u64(v139, v138);
						v141 = eq64(a5, v140);
						v142 = v141;
						v143 = bic_r(v138, v142);
						v144 = lda_u64(v73, v143);
						v147 = and_r(v65, orr_r(v141, eq64(a5, v144)));
						v148 = v147;
						v149 = and_r(v135, v148);
						v150 = any(&v149);
						if v150 {
							v153 = fla((fp as u64).wrapping_add(3072), 24);
							v154 = ie58c0f0616175b73(cx, fp.wrapping_add(6656), v149, v153);
							v155 = bsl_r(v149, v154, v147);
							v158 = v155;
							break 'b26;
						} else {
							v158 = v147;
							break 'b26;
						}
					}
					'b29: {
						v159 = v158;
						v160 = and_r(v135, v159);
						v161 = any(&v160);
						if v161 {
							sta_u32(a7, v160, a4);
							v164 = bsl_r(v160, splat(20u32 as u32), v133);
							v165 = orr_r(v134, v160);
							(v168, v169) = (v165, v164);
							break 'b29;
						} else {
							(v168, v169) = (v134, v133);
							break 'b29;
						}
					}
					v170 = bic_r(v135, v168);
					v171 = any(&v170);
					if v171 {
						v173 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
						v175 = orr_r(v173, eq64(a5, splat64((0i64 as i64) as u64)));
						v176 = v175;
						v177 = bic_r(v170, v176);
						v178 = lda_u64(v139, v177);
						v179 = ne64(a5, v178);
						v180 = v179;
						v181 = and_r(v177, v180);
						v182 = lda_u64(v73, v181);
						v186 = orr_r(v175, and_r(v179, ne64(a5, v182)));
						v187 = and_r(v170, v186);
						v188 = bsl_r(v187, splat(4294967295u32 as u32), v169);
						v189 = orr_r(v168, v187);
						v190 = bic_r(v170, v189);
						v191 = any(&v190);
						if v191 {
							v194 = add64(a0, splat64(8u64 as u64));
							v195 = lda_u64(v194, v190);
							v196 = add64(a0, splat64(40u64 as u64));
							v197 = lda_u64(v194, v190);
							v198 = i9bbd44fbc619c48e(cx, fp.wrapping_add(6656), v190, v195, v196, v197, a2);
							v199 = add_r(a2, splat(1u32 as u32));
							(v202, v203) = (v190, v199);
							'l34: loop {
								'b39: {
									v204 = any(&v202);
									if v204 {
										v209 = clt_r(v203, v198);
										v210 = and_r(v202, v209);
										v211 = any(&v210);
										if v211 {
											'b44: {
												v214 = i3319296b4fa310eb(cx, fp.wrapping_add(7680), v210, a0, v203);
												v217 = cne_r(and_r(v214, splat(65535u32 as u32)), splat(42u32 as u32));
												v218 = and_r(v210, v217);
												v219 = bic_r(v210, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													'b45: {
														v224 = fla((fp as u64).wrapping_add(3072), 24);
														v225 = fla((fp as u64).wrapping_add(4608), 24);
														v226 = (l64(a0)[first(&v220) & 7] as u64);
														v228 = eq64(a0, splat64(v226 as u64));
														v229 = bic_r(v220, v228);
														v230 = any(&v229);
														if v230 {
															i6a0f297d5a4fac90(cx, fp.wrapping_add(6656), v220, a0, v203);
															v237 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														} else {
															i30717558eb5c9de9(cx, fp.wrapping_add(6656), v220, v226, v203);
															v241 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														}
													}
													v244 = i9cc688e3364181a2(cx, fp.wrapping_add(6656), v220, v224, v225);
													v246 = ceq_r(v244, splat(4294967295u32 as u32));
													v247 = and_r(v220, v246);
													v248 = orr_r(v218, v247);
													v249 = bic_r(v220, v248);
													v250 = bic_r(v249, v189);
													v251 = any(&v250);
													if v251 {
														(v255, v256, v257) = (v250, v199, splat(if false { u32::MAX } else { 0 }));
														'l50: loop {
															'b55: {
																v258 = any(&v255);
																if v258 {
																	v266 = clt_r(v256, v203);
																	v269 = and_r(v266, ceq_r(v257, R([vdupq_n_u32(0); 1])));
																	v270 = and_r(v255, v269);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i3319296b4fa310eb(cx, fp.wrapping_add(7680), v270, a0, v256);
																			v276 = ceq_r(and_r(v274, splat(65535u32 as u32)), splat(42u32 as u32));
																			v277 = v276;
																			v278 = and_r(v270, v277);
																			v279 = any(&v278);
																			if v279 {
																				v282 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6656), v278, a0, v256);
																				v283 = i46e3abf15aaaf2e4(cx, fp.wrapping_add(6656), v278, a0, v203);
																				v285 = bsl_r(v278, eq64(v282, v283), v276);
																				v288 = v285;
																				break 'b60;
																			} else {
																				v288 = v276;
																				break 'b60;
																			}
																		}
																		v289 = bsl_r(v270, v288, v257);
																		v290 = bic_r(v270, v189);
																		v291 = any(&v290);
																		if v291 {
																			v293 = add_r(v256, splat(1u32 as u32));
																			(v255, v256, v257) = (v290, v293, v289);
																			continue 'l50;
																		} else {
																			v260 = v289;
																			break 'b55;
																		}
																	} else {
																		v260 = v257;
																		break 'b55;
																	}
																} else {
																	v260 = v257;
																	break 'b55;
																}
															}
															v262 = ceq_r(v260, R([vdupq_n_u32(0); 1]));
															v263 = and_r(v250, v262);
															v264 = any(&v263);
															if v264 {
																v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																v298 = cat_w(a2, R([vdupq_n_u32(0); 1]));
																v299 = sx64(a3);
																v300 = ((-1i64 as i32) as i64);
																v302 = cat_w(add_r(v63, v244), R([vdupq_n_u32(0); 1]));
																i844e8279e65f8141(cx, fp.wrapping_add(6656), v263, a1, 2u32, v297, v298, v299, splat64(v300 as u64), v302, cat_w(v203, R([vdupq_n_u32(0); 1])));
																break 'b44;
															} else {
																break 'b44;
															}
														}
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											}
											v233 = bic_r(v210, v189);
											v234 = any(&v233);
											if v234 {
												v307 = add_r(v203, splat(1u32 as u32));
												(v202, v203) = (v233, v307);
												continue 'l34;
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
								v206 = bsl_r(v190, splat(4294967295u32 as u32), v188);
								v54 = v206;
								break 'b5;
							}
						} else {
							v54 = v188;
							break 'b5;
						}
					} else {
						v54 = v169;
						break 'b5;
					}
				} else {
					v54 = v133;
					break 'b5;
				}
			} else {
				v54 = splat(v114 as u32);
				break 'b5;
			}
		} else {
			v52 = i4741c3e3ba886597(cx, fp.wrapping_add(0), v2, v30, v34, a2, a3, a4, a5, a6, v39);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae5c08b34ddb4e31(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i79229185064da1e3(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae8517af712be149(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8c1129f8882298b4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaecaca4de7810761(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef1f684fe30d31d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: i64;
	let mut v20: i64;
	let mut v25: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: bool;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v9 = a0.wrapping_add(8u64);
		v10 = (((v9 as u64)) as *const u64).read_unaligned();
		v11 = a0.wrapping_add(40u64);
		v12 = (((v9 as u64)) as *const u64).read_unaligned();
		v13 = if41c23e32619244c(cx, fp.wrapping_add(3072), v1, v10, v11, v12, a1);
		if ((v13 != 4294967295u32)) {
			(v16, v17) = (v13, (0i64 as i64));
			'l3: loop {
				if ((v16 == a2)) {
					v20 = v17;
					break 'b4;
				} else {
					'b9: {
						v25 = ic15dee2c009ab841(cx, fp.wrapping_add(2048), v1, a0, v16);
						if v25 {
							v27 = v17.wrapping_add((1i64 as i64));
							v30 = v27;
							break 'b9;
						} else {
							v30 = v17;
							break 'b9;
						}
					}
					v31 = any(&v1);
					if v31 {
						v33 = i4447fa993137b64f(cx, fp.wrapping_add(2048), v1, a0, a1, v16);
						if v31 {
							if ((v33 != 4294967295u32)) {
								(v16, v17) = (v33, v30);
								continue 'l3;
							} else {
								v20 = v30;
								break 'b4;
							}
						} else {
							v20 = v30;
							break 'b4;
						}
					} else {
						v20 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v20 = (0i64 as i64);
			break 'b4;
		}
	}
	return v20;
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf494650ade30e56(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v883: R<2>;
	let mut v884: u64;
	let mut v885: u64;
	let mut v886: R<2>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v218: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v220: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v178: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v298: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v262: R<2>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v310: bool;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v274: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v689: R<2>;
	let mut v691: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v699: R<2>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v312: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<2>;
	let mut v509: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<1>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v727: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v346: bool;
	let mut v531: bool;
	let mut v510: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v736: bool;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v348: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v738: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v792: R<1>;
	let mut v793: R<2>;
	let mut v795: R<2>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v540: R<2>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v567: R<2>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v750: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v772: R<2>;
	let mut v780: R<2>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v807: bool;
	let mut v380: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v580: R<1>;
	let mut v597: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v785: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v809: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v612: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v810: R<2>;
	let mut v811: R<1>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v484: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v614: R<2>;
	let mut v826: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v642: R<1>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v666: R<2>;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v440: bool;
	let mut v679: R<1>;
	let mut v864: R<1>;
	let mut v868: R<2>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v828: R<1>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v833: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v846: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v880: R<1>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v468: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<1>;
	'b5: {
		v7 = k;
		v883 = fla((fp as u64).wrapping_add(0), 4);
		v884 = (fp as u64).wrapping_add(0);
		v885 = a3.wrapping_sub(v884);
		v886 = add64(v883, splat64(v885 as u64));
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i8887a8f6324a5a68(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v151 = mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92);
								v153 = ge64(v151, add64(v91, splat64(64u64 as u64)));
								v157 = orr_r(v153, ge64(v91, add64(v151, v92)));
								v158 = and_r(v117, v157);
								v159 = bic_r(v117, v158);
								v161 = ge64(v151, v91);
								v162 = bic_r(v159, v161);
								v166 = shlv64(v149, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v151, v91))), R([vdupq_n_u32(0); 1]))), splat(63)));
								v174 = bsl_w(v117, orr_r(v108, bsl_w(v159, bsl_w(v162, shrv64(v149, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v91, v151))), R([vdupq_n_u32(0); 1]))), splat(63))), v166), splat64(0u64 as u64))), v108);
								v175 = bic_r(v117, v79);
								v176 = any(&v175);
								if v176 {
									v178 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v175, v178, v174);
									continue 'l6;
								} else {
									v111 = v174;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v182 = ceq_r(v41, splat(2u32 as u32));
				v183 = and_r(v87, v182);
				v184 = any(&v183);
				if v184 {
					v190 = ceq_r(a4, splat(0u32 as u32));
					v191 = bic_r(v183, v190);
					v192 = bsl_r(v191, v53, v45);
					v194 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v195 = cat_w(v192, R([vdupq_n_u32(0); 1]));
					v197 = lo::<1, 2>(bsl_w(v183, { let w0 = l64(v194); let w1 = l64(v195); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v198 = add64(v194, splat64(63u64 as u64));
					v200 = add64(bsl_w(v183, { let w0 = l64(v198); let w1 = l64(v195); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v203 = lt64(v200, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v204 = bic_r(v183, v203);
					v206 = bsl_r(v204, v57, (lo::<1, 2>(v200)));
					(v215, v216, v217) = (v183, v197, v85);
					'l17: loop {
						'b28: {
							v218 = any(&v215);
							if v218 {
								v226 = clt_r(v216, v206);
								v227 = and_r(v215, v226);
								v228 = any(&v227);
								if v228 {
									'b38: {
										v231 = i5ef1f1adcb5a9a00(cx, fp.wrapping_add(20480), v227, a0, a3, v216);
										v232 = and_r(v227, v190);
										v233 = bic_r(v227, v190);
										v234 = any(&v232);
										if v234 {
											v237 = i8887a8f6324a5a68(cx, fp.wrapping_add(20480), v232, a0, a3, v231);
											v238 = v237;
											v240 = sub64(v238, v61);
											v243 = v240;
											break 'b38;
										} else {
											v243 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v245 = bsl_w(v233, cat_w(v231, R([vdupq_n_u32(0); 1])), v243);
									v247 = mul64(cat_w(v216, R([vdupq_n_u32(0); 1])), v195);
									v249 = ge64(v247, add64(v194, splat64(64u64 as u64)));
									v253 = orr_r(v249, ge64(v194, add64(v247, v195)));
									v254 = and_r(v227, v253);
									v255 = bic_r(v227, v254);
									v257 = ge64(v247, v194);
									v258 = bic_r(v255, v257);
									v262 = shlv64(v245, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v247, v194))), R([vdupq_n_u32(0); 1]))), splat(63)));
									v270 = bsl_w(v227, orr_r(v217, bsl_w(v255, bsl_w(v258, shrv64(v245, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v194, v247))), R([vdupq_n_u32(0); 1]))), splat(63))), v262), splat64(0u64 as u64))), v217);
									v271 = bic_r(v227, v84);
									v272 = any(&v271);
									if v272 {
										v274 = add_r(v216, splat(1u32 as u32));
										(v215, v216, v217) = (v271, v274, v270);
										continue 'l17;
									} else {
										v220 = v270;
										break 'b28;
									}
								} else {
									v220 = v217;
									break 'b28;
								}
							} else {
								v220 = v217;
								break 'b28;
							}
						}
						v221 = bic_r(v183, v84);
						v222 = bsl_w(v221, v220, v86);
						v223 = orr_r(v84, v221);
						(v209, v210, v211) = (v223, v220, v222);
						break 'b18;
					}
				} else {
					(v209, v210, v211) = (v84, v85, v86);
					break 'b18;
				}
			}
			v212 = bic_r(v87, v209);
			v213 = any(&v212);
			if v213 {
				'b37: {
					v278 = ceq_r(v41, splat(4u32 as u32));
					v279 = and_r(v212, v278);
					v280 = any(&v279);
					if v280 {
						'b40: {
							v284 = lda_u64(add64(a0, splat64(248u64 as u64)), v279);
							v286 = ceq_r(a4, splat(0u32 as u32));
							v287 = and_r(v279, v286);
							v288 = any(&v287);
							if v288 {
								v298 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v307, v308, v309) = (v287, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v310 = any(&v307);
										if v310 {
											v316 = cgt_r(sub_r(v308, v309), splat(1u32 as u32));
											v317 = and_r(v307, v316);
											v318 = any(&v317);
											if v318 {
												v322 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v309, v308).0[r], vdupq_n_s32(-1))));
												v324 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v326 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v332 = lda_u64(add64(v284, cat_w(add_r(add_r(v324, mul_r(v322, v326)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v317);
												v334 = ge64(v298, v332);
												v335 = and_r(v317, v334);
												v336 = bic_r(v317, v334);
												v337 = bsl_r(v335, v322, v309);
												v338 = bsl_r(v336, v322, v308);
												v339 = bic_r(v317, v209);
												(v307, v308, v309) = (v339, v338, v337);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v312 = bic_r(v287, v209);
									(v342, v343, v344, v345) = (v312, v309, v24, v210);
									'l59: loop {
										'b76: {
											v346 = any(&v342);
											if v346 {
												v353 = clt_r(v343, v57);
												v354 = and_r(v342, v353);
												v355 = any(&v354);
												if v355 {
													'b96: {
														v359 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
														v361 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
														v363 = add_r(v359, mul_r(v343, v361));
														v367 = lda_u64(add64(v284, cat_w(add_r(v363, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v354);
														v368 = add64(v298, splat64(64u64 as u64));
														v370 = ge64(v367, v368);
														v371 = and_r(v354, v370);
														v372 = orr_r(v344, v371);
														v373 = bic_r(v354, v372);
														v374 = bic_r(v373, v209);
														v375 = any(&v374);
														if v375 {
															v380 = lda_u64(add64(v284, cat_w(v363, R([vdupq_n_u32(0); 1]))), v374);
															v384 = lda_u64(add64(v284, cat_w(add_r(v363, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v374);
															v385 = v384;
															v386 = v380;
															v387 = sub64(v385, v386);
															v388 = { let w0 = l64(v387); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v390 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v388)));
															v391 = mul_r(v343, splat(128u32 as u32));
															v392 = sub_r(v49, v391);
															v394 = clt_r(splat(128u32 as u32), v392);
															v395 = bic_r(v374, v394);
															v396 = bsl_r(v395, v392, splat(128u32 as u32));
															v398 = ceq_r(v390, splat(0u32 as u32));
															v399 = and_r(v374, v398);
															v400 = bic_r(v374, v372);
															v401 = bic_r(v400, v399);
															v402 = bic_r(v401, v209);
															v403 = any(&v402);
															if v403 {
																'b108: {
																	v409 = ge64(v367, v298);
																	v410 = bic_r(v402, v409);
																	v411 = any(&v410);
																	if v411 {
																		v414 = sub64(v298, v367);
																		v415 = cat_w(v390, R([vdupq_n_u32(0); 1]));
																		v418 = bsl_r(v410, (lo::<1, 2>(bsl_w(v410, { let w0 = l64(v414); let w1 = l64(v415); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																		v421 = v418;
																		break 'b108;
																	} else {
																		v421 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v422 = add64(v298, splat64(63u64 as u64));
																v423 = sub64(v422, v367);
																v424 = cat_w(v390, R([vdupq_n_u32(0); 1]));
																v427 = add_r((lo::<1, 2>(bsl_w(v402, { let w0 = l64(v423); let w1 = l64(v424); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v429 = clt_r(v396, v427);
																v430 = bic_r(v402, v429);
																v431 = bsl_r(v430, v427, v396);
																v433 = lt64(v422, v367);
																v434 = and_r(v402, v433);
																v435 = bsl_r(v434, splat(0u32 as u32), v431);
																(v437, v438, v439) = (v402, v421, v345);
																'l114: loop {
																	v440 = any(&v437);
																	if v440 {
																		v443 = clt_r(v438, v435);
																		v444 = and_r(v437, v443);
																		v445 = any(&v444);
																		if v445 {
																			v449 = i8887a8f6324a5a68(cx, fp.wrapping_add(20480), v444, a0, a3, add_r(v391, v438));
																			v451 = sub64(v449, v386);
																			v454 = add64(v367, mul64(cat_w(v438, R([vdupq_n_u32(0); 1])), v424));
																			v455 = ge64(v454, v368);
																			v459 = orr_r(v455, ge64(v298, add64(v454, v424)));
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = ge64(v454, v298);
																			v464 = bic_r(v461, v463);
																			v468 = shlv64(v451, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v454, v298))), R([vdupq_n_u32(0); 1]))), splat(63)));
																			v476 = bsl_w(v444, orr_r(v439, bsl_w(v461, bsl_w(v464, shrv64(v451, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v298, v454))), R([vdupq_n_u32(0); 1]))), splat(63))), v468), splat64(0u64 as u64))), v439);
																			v477 = bic_r(v444, v209);
																			v478 = any(&v477);
																			if v478 {
																				v481 = add_r(v438, splat(1u32 as u32));
																				(v437, v438, v439) = (v477, v481, v476);
																				continue 'l114;
																			} else {
																				v406 = v476;
																				break 'b96;
																			}
																		} else {
																			v406 = v439;
																			break 'b96;
																		}
																	} else {
																		v406 = v439;
																		break 'b96;
																	}
																}
															} else {
																v406 = v345;
																break 'b96;
															}
														} else {
															v406 = v345;
															break 'b96;
														}
													}
													if v375 {
														v484 = add_r(v343, splat(1u32 as u32));
														(v342, v343, v344, v345) = (v374, v484, v372, v406);
														continue 'l59;
													} else {
														v348 = v406;
														break 'b76;
													}
												} else {
													v348 = v345;
													break 'b76;
												}
											} else {
												v348 = v345;
												break 'b76;
											}
										}
										v349 = bsl_w(v312, v348, v211);
										v350 = orr_r(v209, v312);
										(v301, v302, v303) = (v350, v348, v349);
										break 'b40;
									}
								}
							} else {
								(v301, v302, v303) = (v209, v210, v211);
								break 'b40;
							}
						}
						v304 = bic_r(v279, v301);
						v305 = any(&v304);
						if v305 {
							'b61: {
								v488 = cgt_r(v45, splat(0u32 as u32));
								v489 = and_r(v304, v488);
								v490 = any(&v489);
								if v490 {
									v494 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v495 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v497 = lo::<1, 2>(bsl_w(v489, { let w0 = l64(v494); let w1 = l64(v495); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v498 = add64(v494, splat64(63u64 as u64));
									v500 = add64(bsl_w(v489, { let w0 = l64(v498); let w1 = l64(v495); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v503 = lt64(v500, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v504 = bic_r(v489, v503);
									v506 = bsl_r(v504, v57, (lo::<1, 2>(v500)));
									(v528, v529, v530) = (v489, v497, v302);
									'l60: loop {
										v531 = any(&v528);
										if v531 {
											v534 = clt_r(v529, v506);
											v535 = and_r(v528, v534);
											v536 = any(&v535);
											if v536 {
												v540 = mul64(cat_w(v529, R([vdupq_n_u32(0); 1])), v495);
												v542 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v544 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v549 = lda_u64(add64(v284, cat_w(add_r(v542, mul_r(v529, v544)), R([vdupq_n_u32(0); 1]))), v535);
												v550 = v549;
												v552 = sub64(v550, v61);
												v554 = ge64(v540, add64(v494, splat64(64u64 as u64)));
												v558 = orr_r(v554, ge64(v494, add64(v540, v495)));
												v559 = and_r(v535, v558);
												v560 = bic_r(v535, v559);
												v562 = ge64(v540, v494);
												v563 = bic_r(v560, v562);
												v567 = shlv64(v552, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v540, v494))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v575 = bsl_w(v535, orr_r(v530, bsl_w(v560, bsl_w(v563, shrv64(v552, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v494, v540))), R([vdupq_n_u32(0); 1]))), splat(63))), v567), splat64(0u64 as u64))), v530);
												v576 = bic_r(v535, v301);
												v577 = any(&v576);
												if v577 {
													v580 = add_r(v529, splat(1u32 as u32));
													(v528, v529, v530) = (v576, v580, v575);
													continue 'l60;
												} else {
													v509 = v575;
													break 'b61;
												}
											} else {
												v509 = v530;
												break 'b61;
											}
										} else {
											v509 = v530;
											break 'b61;
										}
									}
								} else {
									v509 = v302;
									break 'b61;
								}
							}
							v510 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v516 = mul64(add64(shr64(add64(mul64(v510, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v519 = add64(v518, splat64(64u64 as u64));
							v521 = ge64(v516, v519);
							v522 = and_r(v304, v521);
							v523 = bsl_w(v522, v509, v303);
							v524 = orr_r(v301, v522);
							v525 = bic_r(v304, v524);
							v526 = any(&v525);
							if v526 {
								'b89: {
									v584 = lt64(v516, v518);
									v585 = and_r(v525, v584);
									v586 = bic_r(v525, v584);
									v587 = any(&v585);
									if v587 {
										v590 = sub64(v518, v516);
										v591 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v593 = lo::<1, 2>(bsl_w(v585, { let w0 = l64(v590); let w1 = l64(v591); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v596 = v593;
										break 'b89;
									} else {
										v596 = splat(v28 as u32);
										break 'b89;
									}
								}
								v597 = bsl_r(v586, splat(0u32 as u32), v596);
								v599 = sub64(add64(v518, splat64(63u64 as u64)), v516);
								v600 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v603 = add_r((lo::<1, 2>(bsl_w(v525, { let w0 = l64(v599); let w1 = l64(v600); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v605 = clt_r(v57, v603);
								v606 = bic_r(v525, v605);
								v607 = bsl_r(v606, v603, v57);
								(v609, v610, v611) = (v525, v597, v509);
								'l97: loop {
									'b111: {
										v612 = any(&v609);
										if v612 {
											v619 = clt_r(v610, v607);
											v620 = and_r(v609, v619);
											v621 = any(&v620);
											if v621 {
												v625 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v627 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r))));
												v629 = add_r(v625, mul_r(v610, v627));
												v633 = lda_u64(add64(v284, cat_w(add_r(v629, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v620);
												v634 = v633;
												v637 = lda_u64(add64(v284, cat_w(v629, R([vdupq_n_u32(0); 1]))), v620);
												v639 = sub64(v634, v637);
												v640 = { let w0 = l64(v639); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v642 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v640)));
												v646 = lda_u64(add64(v284, cat_w(add_r(v629, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v620);
												v647 = shl64(v646, (7u64 as u32) % 64);
												v649 = orr_r(v647, cat_w(v642, R([vdupq_n_u32(0); 1])));
												v652 = add64(v516, mul64(cat_w(v610, R([vdupq_n_u32(0); 1])), v600));
												v653 = ge64(v652, v519);
												v657 = orr_r(v653, ge64(v518, add64(v652, v600)));
												v658 = and_r(v620, v657);
												v659 = bic_r(v620, v658);
												v661 = ge64(v652, v518);
												v662 = bic_r(v659, v661);
												v666 = shlv64(v649, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v652, v518))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v674 = bsl_w(v620, orr_r(v611, bsl_w(v659, bsl_w(v662, shrv64(v649, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v518, v652))), R([vdupq_n_u32(0); 1]))), splat(63))), v666), splat64(0u64 as u64))), v611);
												v675 = bic_r(v620, v524);
												v676 = any(&v675);
												if v676 {
													v679 = add_r(v610, splat(1u32 as u32));
													(v609, v610, v611) = (v675, v679, v674);
													continue 'l97;
												} else {
													v614 = v674;
													break 'b111;
												}
											} else {
												v614 = v611;
												break 'b111;
											}
										} else {
											v614 = v611;
											break 'b111;
										}
									}
									v615 = bsl_w(v525, v614, v523);
									v616 = orr_r(v524, v525);
									(v291, v292, v293) = (v616, v614, v615);
									break 'b37;
								}
							} else {
								(v291, v292, v293) = (v524, v509, v523);
								break 'b37;
							}
						} else {
							(v291, v292, v293) = (v301, v302, v303);
							break 'b37;
						}
					} else {
						(v291, v292, v293) = (v209, v210, v211);
						break 'b37;
					}
				}
				v294 = bic_r(v212, v291);
				v295 = any(&v294);
				if v295 {
					'b58: {
						v683 = ceq_r(v41, splat(5u32 as u32));
						v684 = and_r(v294, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = lda_u64(add64(a0, splat64(248u64 as u64)), v684);
								v691 = lda_u32(add64(a0, splat64(304u64 as u64)), v684);
								v693 = add64(v689, cat_w(v691, R([vdupq_n_u32(0); 1])));
								v694 = mul_r(splat(8u32 as u32), a5);
								v696 = lda_u32(add64(a0, splat64(312u64 as u64)), v684);
								v699 = add64(v693, cat_w(mul_r(v694, v696), R([vdupq_n_u32(0); 1])));
								v701 = ceq_r(a4, splat(1u32 as u32));
								v702 = and_r(v684, v701);
								v703 = any(&v702);
								if v703 {
									v712 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v713 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v715 = lo::<1, 2>(bsl_w(v702, { let w0 = l64(v712); let w1 = l64(v713); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v716 = add64(v712, splat64(63u64 as u64));
									v718 = add64(bsl_w(v702, { let w0 = l64(v716); let w1 = l64(v713); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v721 = lt64(v718, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v722 = bic_r(v702, v721);
									v724 = bsl_r(v722, v57, (lo::<1, 2>(v718)));
									(v733, v734, v735) = (v702, v715, v292);
									'l62: loop {
										'b83: {
											v736 = any(&v733);
											if v736 {
												v744 = clt_r(v734, v724);
												v745 = and_r(v733, v744);
												v746 = any(&v745);
												if v746 {
													v750 = mul64(cat_w(v734, R([vdupq_n_u32(0); 1])), v713);
													v754 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v734), R([vdupq_n_u32(0); 1]))), v745);
													v755 = v754;
													v757 = sub64(v755, v61);
													v759 = ge64(v750, add64(v712, splat64(64u64 as u64)));
													v763 = orr_r(v759, ge64(v712, add64(v750, v713)));
													v764 = and_r(v745, v763);
													v765 = bic_r(v745, v764);
													v767 = ge64(v750, v712);
													v768 = bic_r(v765, v767);
													v772 = shlv64(v757, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v750, v712))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v780 = bsl_w(v745, orr_r(v735, bsl_w(v765, bsl_w(v768, shrv64(v757, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v712, v750))), R([vdupq_n_u32(0); 1]))), splat(63))), v772), splat64(0u64 as u64))), v735);
													v781 = bic_r(v745, v291);
													v782 = any(&v781);
													if v782 {
														v785 = add_r(v734, splat(1u32 as u32));
														(v733, v734, v735) = (v781, v785, v780);
														continue 'l62;
													} else {
														v738 = v780;
														break 'b83;
													}
												} else {
													v738 = v735;
													break 'b83;
												}
											} else {
												v738 = v735;
												break 'b83;
											}
										}
										v739 = bic_r(v702, v291);
										v740 = bsl_w(v739, v738, v293);
										v741 = orr_r(v291, v739);
										(v727, v728, v729) = (v741, v738, v740);
										break 'b63;
									}
								} else {
									(v727, v728, v729) = (v291, v292, v293);
									break 'b63;
								}
							}
							v730 = bic_r(v684, v727);
							v731 = any(&v730);
							if v731 {
								v789 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v790 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v792 = lo::<1, 2>(bsl_w(v730, { let w0 = l64(v789); let w1 = l64(v790); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v793 = add64(v789, splat64(63u64 as u64));
								v795 = add64(bsl_w(v730, { let w0 = l64(v793); let w1 = l64(v790); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v798 = lt64(v795, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v799 = bic_r(v730, v798);
								v801 = bsl_r(v799, v49, (lo::<1, 2>(v795)));
								(v804, v805, v806) = (v730, v792, v728);
								'l84: loop {
									'b100: {
										v807 = any(&v804);
										if v807 {
											v814 = clt_r(v805, v801);
											v815 = and_r(v804, v814);
											v816 = any(&v815);
											if v816 {
												v819 = i8887a8f6324a5a68(cx, fp.wrapping_add(20480), v815, a0, a3, v805);
												v820 = v819;
												(v823, v824, v825) = (v815, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v826 = any(&v823);
														if v826 {
															v858 = clt_r(v824, v825);
															v859 = and_r(v823, v858);
															v860 = any(&v859);
															if v860 {
																v864 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v824, v825).0[r], vdupq_n_s32(-1))));
																v868 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v864), R([vdupq_n_u32(0); 1]))), v859);
																v871 = lt64s(v868, v820);
																v872 = and_r(v859, v871);
																v873 = bic_r(v859, v871);
																v875 = bsl_r(v872, add_r(v864, splat(1u32 as u32)), v824);
																v876 = bsl_r(v873, v864, v825);
																v877 = bic_r(v859, v727);
																(v823, v824, v825) = (v877, v875, v876);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v828 = bic_r(v815, v727);
													v830 = mul64(cat_w(v805, R([vdupq_n_u32(0); 1])), v790);
													v831 = cat_w(v824, R([vdupq_n_u32(0); 1]));
													v833 = ge64(v830, add64(v789, splat64(64u64 as u64)));
													v837 = orr_r(v833, ge64(v789, add64(v830, v790)));
													v838 = and_r(v828, v837);
													v839 = bic_r(v828, v838);
													v841 = ge64(v830, v789);
													v842 = bic_r(v839, v841);
													v846 = shlv64(v831, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v830, v789))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v854 = bsl_w(v828, orr_r(v806, bsl_w(v839, bsl_w(v842, shrv64(v831, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v789, v830))), R([vdupq_n_u32(0); 1]))), splat(63))), v846), splat64(0u64 as u64))), v806);
													v855 = any(&v828);
													if v855 {
														v880 = add_r(v805, splat(1u32 as u32));
														(v804, v805, v806) = (v828, v880, v854);
														continue 'l84;
													} else {
														v809 = v854;
														break 'b100;
													}
												}
											} else {
												v809 = v806;
												break 'b100;
											}
										} else {
											v809 = v806;
											break 'b100;
										}
									}
									v810 = bsl_w(v730, v809, v729);
									v811 = orr_r(v727, v730);
									(v706, v707) = (v811, v810);
									break 'b58;
								}
							} else {
								(v706, v707) = (v727, v729);
								break 'b58;
							}
						} else {
							(v706, v707) = (v291, v293);
							break 'b58;
						}
					}
					v708 = bic_r(v294, v706);
					v709 = bsl_w(v708, splat64(0u64 as u64), v707);
					v187 = v709;
					break 'b13;
				} else {
					v187 = v293;
					break 'b13;
				}
			} else {
				v187 = v211;
				break 'b13;
			}
		} else {
			v187 = v86;
			break 'b13;
		}
	}
	return v187;
}

/// `text_ok`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb1773a70799faa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v8 = 0u32;
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(768), 4);
	v12 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v2);
	{ let p = ((fp as u64).wrapping_add(768)) as *mut u32; let v: R<1> = v12; for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v2.0[r], v.0[r], o)); } }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((fp as u64).wrapping_add(1024), 4);
				v25 = ifa46cc46117185a8(cx, fp.wrapping_add(2048), v15, a0, v10, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb8e4570c6f70e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ldg_u32_o(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

