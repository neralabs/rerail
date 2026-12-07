//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4519526b76831ea(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v70: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v157: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v194: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v208: u32;
	let mut v211: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v231: u32;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v241: u32;
	let mut v243: u32;
	let mut v245: u32;
	let mut v248: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: R<1>;
	let mut v268: u32;
	let mut v274: u32;
	let mut v275: u64;
	let mut v277: u32;
	let mut v278: u32;
	let mut v280: u32;
	let mut v282: u32;
	let mut v285: u32;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: u64;
	let mut v292: u32;
	let mut v293: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u32;
	let mut v299: R<1>;
	let mut v305: u32;
	let mut v311: u32;
	let mut v312: u64;
	let mut v314: u32;
	let mut v315: u32;
	let mut v317: u32;
	let mut v319: u32;
	let mut v322: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v332: u64;
	let mut v334: u32;
	let mut v336: R<1>;
	let mut v342: u32;
	let mut v348: u32;
	let mut v349: u64;
	let mut v351: u32;
	let mut v352: u32;
	let mut v354: u32;
	let mut v356: u32;
	let mut v359: u32;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v365: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v369: u64;
	let mut v371: u32;
	let mut v373: R<1>;
	let mut v379: u32;
	let mut v385: u32;
	let mut v386: u64;
	let mut v388: u32;
	let mut v389: u32;
	let mut v391: u32;
	let mut v393: u32;
	let mut v396: u32;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v408: u32;
	let mut v410: R<1>;
	let mut v416: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v425: u32;
	let mut v426: u32;
	let mut v428: u32;
	let mut v430: u32;
	let mut v433: u32;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v442: u32;
	let mut v443: u64;
	let mut v445: u32;
	let mut v447: R<1>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v14, v65.wrapping_sub(v66));
	v69 = fla((fp as u64).wrapping_add(7936), 176);
	v70 = (l64(v69)[first(&v14) & 15] as u64);
	core::ptr::copy((v70 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(20480), v14, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v63) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = v83.wrapping_add(20u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v126 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v126);
						v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v130 = 320u32.wrapping_add(v129);
						v132 = (((v127.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v134 = v130.wrapping_sub(v132).checked_div(4u32).unwrap_or(0);
						v137 = v134;
						break 'b12;
					} else {
						v137 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v139 = clt_r(v106, splat(v137 as u32));
					v140 = and_r(v115, v139);
					v141 = any(&v140);
					if v141 {
						v143 = v80.wrapping_add(16u64);
						v144 = (((v143 as u64)) as *const u32).read_unaligned();
						v145 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v140, v65, v144);
						v146 = (((v143 as u64)) as *const u32).read_unaligned();
						v147 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v140, v65, v146);
						v149 = (((v147.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v151 = add_r(splat(v149 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v145 as u64))) as *mut u8, v151, 1, v140, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v157 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v157.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v163 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v164 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v163);
						v166 = (((v164.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v167 = 320u32.wrapping_add(v166);
						v169 = (((v164.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v171 = v167.wrapping_sub(v169).checked_div(4u32).unwrap_or(0);
						v174 = v171;
						break 'b18;
					} else {
						v174 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v176 = clt_r(v106, splat(v174 as u32));
					v177 = and_r(v115, v176);
					v178 = any(&v177);
					if v178 {
						v180 = v80.wrapping_add(20u64);
						v181 = (((v180 as u64)) as *const u32).read_unaligned();
						v182 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v177, v65, v181);
						v183 = (((v180 as u64)) as *const u32).read_unaligned();
						v184 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v177, v65, v183);
						v186 = (((v184.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v188 = add_r(splat(v186 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v182 as u64))) as *mut u8, v188, 1, v177, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v194 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v194.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v200 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v201 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = 320u32.wrapping_add(v203);
						v206 = (((v201.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v208 = v204.wrapping_sub(v206).checked_div(4u32).unwrap_or(0);
						v211 = v208;
						break 'b24;
					} else {
						v211 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v213 = clt_r(v106, splat(v211 as u32));
					v214 = and_r(v115, v213);
					v215 = any(&v214);
					if v215 {
						v217 = v80.wrapping_add(24u64);
						v218 = (((v217 as u64)) as *const u32).read_unaligned();
						v219 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v214, v65, v218);
						v220 = (((v217 as u64)) as *const u32).read_unaligned();
						v221 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v214, v65, v220);
						v223 = (((v221.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v225 = add_r(splat(v223 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v219 as u64))) as *mut u8, v225, 1, v214, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v231 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v231.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v237 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v238 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v237);
						v240 = (((v238.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v241 = 320u32.wrapping_add(v240);
						v243 = (((v238.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v245 = v241.wrapping_sub(v243).checked_div(4u32).unwrap_or(0);
						v248 = v245;
						break 'b30;
					} else {
						v248 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v250 = clt_r(v106, splat(v248 as u32));
					v251 = and_r(v115, v250);
					v252 = any(&v251);
					if v252 {
						v254 = v80.wrapping_add(28u64);
						v255 = (((v254 as u64)) as *const u32).read_unaligned();
						v256 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v251, v65, v255);
						v257 = (((v254 as u64)) as *const u32).read_unaligned();
						v258 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v251, v65, v257);
						v260 = (((v258.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v262 = add_r(splat(v260 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v256 as u64))) as *mut u8, v262, 1, v251, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v268 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v268.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v274 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v275 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v274);
						v277 = (((v275.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v278 = 320u32.wrapping_add(v277);
						v280 = (((v275.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v282 = v278.wrapping_sub(v280).checked_div(4u32).unwrap_or(0);
						v285 = v282;
						break 'b36;
					} else {
						v285 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v287 = clt_r(v106, splat(v285 as u32));
					v288 = and_r(v115, v287);
					v289 = any(&v288);
					if v289 {
						v291 = v80.wrapping_add(32u64);
						v292 = (((v291 as u64)) as *const u32).read_unaligned();
						v293 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v288, v65, v292);
						v294 = (((v291 as u64)) as *const u32).read_unaligned();
						v295 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v288, v65, v294);
						v297 = (((v295.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v299 = add_r(splat(v297 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v293 as u64))) as *mut u8, v299, 1, v288, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v305 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v305.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v311 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v312 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v311);
						v314 = (((v312.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v315 = 320u32.wrapping_add(v314);
						v317 = (((v312.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v319 = v315.wrapping_sub(v317).checked_div(4u32).unwrap_or(0);
						v322 = v319;
						break 'b42;
					} else {
						v322 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v324 = clt_r(v106, splat(v322 as u32));
					v325 = and_r(v115, v324);
					v326 = any(&v325);
					if v326 {
						v328 = v80.wrapping_add(36u64);
						v329 = (((v328 as u64)) as *const u32).read_unaligned();
						v330 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v325, v65, v329);
						v331 = (((v328 as u64)) as *const u32).read_unaligned();
						v332 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v325, v65, v331);
						v334 = (((v332.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v336 = add_r(splat(v334 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v330 as u64))) as *mut u8, v336, 1, v325, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v342 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v342.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v348 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v349 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v348);
						v351 = (((v349.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v352 = 320u32.wrapping_add(v351);
						v354 = (((v349.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v356 = v352.wrapping_sub(v354).checked_div(4u32).unwrap_or(0);
						v359 = v356;
						break 'b48;
					} else {
						v359 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v361 = clt_r(v106, splat(v359 as u32));
					v362 = and_r(v115, v361);
					v363 = any(&v362);
					if v363 {
						v365 = v80.wrapping_add(40u64);
						v366 = (((v365 as u64)) as *const u32).read_unaligned();
						v367 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v362, v65, v366);
						v368 = (((v365 as u64)) as *const u32).read_unaligned();
						v369 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v362, v65, v368);
						v371 = (((v369.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v373 = add_r(splat(v371 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v367 as u64))) as *mut u8, v373, 1, v362, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v379 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v379.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v385 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v386 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v385);
						v388 = (((v386.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v389 = 320u32.wrapping_add(v388);
						v391 = (((v386.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v393 = v389.wrapping_sub(v391).checked_div(4u32).unwrap_or(0);
						v396 = v393;
						break 'b54;
					} else {
						v396 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v398 = clt_r(v106, splat(v396 as u32));
					v399 = and_r(v115, v398);
					v400 = any(&v399);
					if v400 {
						v402 = v80.wrapping_add(44u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v399, v65, v403);
						v405 = (((v402 as u64)) as *const u32).read_unaligned();
						v406 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v399, v65, v405);
						v408 = (((v406.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v410 = add_r(splat(v408 as u32), mul_r(splat(4u32 as u32), v106));
						stg_u32_o((0u64.wrapping_add((v404 as u64))) as *mut u8, v410, 1, v399, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v416 = (((v118 as u64)) as *const u32).read_unaligned();
					if ((((v416.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v422 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v423 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v115, v65, v422);
						v425 = (((v423.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v426 = 320u32.wrapping_add(v425);
						v428 = (((v423.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v430 = v426.wrapping_sub(v428).checked_div(4u32).unwrap_or(0);
						v433 = v430;
						break 'b60;
					} else {
						v433 = 0u32;
						break 'b60;
					}
				}
				v435 = clt_r(v106, splat(v433 as u32));
				v436 = and_r(v115, v435);
				v437 = any(&v436);
				if v437 {
					v439 = v80.wrapping_add(48u64);
					v440 = (((v439 as u64)) as *const u32).read_unaligned();
					v441 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v436, v65, v440);
					v442 = (((v439 as u64)) as *const u32).read_unaligned();
					v443 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v436, v65, v442);
					v445 = (((v443.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v447 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), v106));
					stg_u32_o((0u64.wrapping_add((v441 as u64))) as *mut u8, v447, 1, v436, splat(0u32 as u32));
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

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic465bd1c2746c5c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v63: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v54: u32;
	let mut v55: u32;
	let mut v57: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v72: u32;
	let mut v75: u32;
	let mut v78: u32;
	let mut v82: u32;
	let mut v79: u32;
	let mut v80: bool;
	let mut v83: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(59904);
		i4d5034dab9246b1a(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false, v16.wrapping_sub(v17));
		v21 = (((v16.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v23 = (((v16.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = a1.wrapping_add(4u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(21248);
		v28 = (fp as u64).wrapping_add(43008);
		i46e847efe76c9464(cx, fp.wrapping_add(39936), v2, v26, v23, v27.wrapping_sub(v28));
		v31 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(39936), v2, a0, v31);
		v33 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v63 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v42 = (((v33 as u64)) as *const u64).read_unaligned();
				v44 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v45 = (fp as u64).wrapping_add(25600);
				v46 = (fp as u64).wrapping_add(55808);
				iac4580dff611cf57(cx, fp.wrapping_add(39936), v2, v16, v45.wrapping_sub(v46));
				v49 = (((v45 as u64)) as *const u32).read_unaligned();
				v50 = (fp as u64).wrapping_add(32512);
				iac4580dff611cf57(cx, fp.wrapping_add(39936), v2, v16, v50.wrapping_sub(v46));
				v54 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v55 = v49.wrapping_add(v54);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v57 = (((v33 as u64)) as *const u64).read_unaligned();
				v59 = (((v57.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v60 = v55.wrapping_mul(v59);
				if ((v44 > v60)) {
					v67 = v44;
					break 'b6;
				} else {
					v67 = v60;
					break 'b6;
				}
			}
			'b10: {
				v68 = i224c20f21a38bc26(cx, fp.wrapping_add(39936), v2, v21);
				core::ptr::copy((v27 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
				v70 = (((v33 as u64)) as *const u64).read_unaligned();
				v72 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v75 = v72.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v75)) {
					v78 = 1u32;
					'l9: loop {
						v79 = v78.wrapping_mul(2u32);
						v80 = any(&v2);
						if v80 {
							if ((v79 < v75)) {
								v78 = v79;
								continue 'l9;
							} else {
								v82 = v79;
								break 'b10;
							}
						} else {
							v82 = v79;
							break 'b10;
						}
					}
				} else {
					v82 = 1u32;
					break 'b10;
				}
			}
			v83 = v68.wrapping_mul(v82);
			if ((v67 > v83)) {
				v63 = v67;
				break 'b3;
			} else {
				v63 = v83;
				break 'b3;
			}
		}
	}
	return v63;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic46da951f017f104(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v49 = fla((fp as u64).wrapping_add(0), 4);
	v50 = (fp as u64).wrapping_add(0);
	v52 = add64(v49, splat64(a0.wrapping_sub(v50) as u64));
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
							v35 = i7f071a5d40d46f31(cx, fp.wrapping_add(2560), v31, a0, v17, a2);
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

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4733ff854177296(cx: Cx) {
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
	i78953ef7e5246da7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a9727eac390cb5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v25: R<1>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v89: u64;
	let mut v67: R<2>;
	let mut v90: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0u64;
	v13 = 0u32;
	v14 = false;
	(v16, v17, v18, v19, v20, v21, v22) = (v1, a1, splat64(v12 as u64), splat(v13 as u32), splat(if v14 { u32::MAX } else { 0 }), splat(if v14 { u32::MAX } else { 0 }), v7);
	'l1: loop {
		'b6: {
			v23 = any(&v16);
			if v23 {
				v29 = cne_r(v17, splat(4294967295u32 as u32));
				v30 = and_r(v16, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v34 = fla((fp as u64).wrapping_add(6912), 80);
						v35 = (l64(a0)[first(&v30) & 15] as u64);
						v37 = eq64(a0, splat64(v35 as u64));
						v38 = bic_r(v30, v37);
						v39 = any(&v38);
						if v39 {
							v42 = (fp as u64).wrapping_add(6912);
							v43 = (fp as u64).wrapping_add(22016);
							i83ee3fcd87a51726(cx, fp.wrapping_add(13312), v30, a0, v17, v42.wrapping_sub(v43));
							break 'b9;
						} else {
							v47 = (fp as u64).wrapping_add(6912);
							v48 = (fp as u64).wrapping_add(22016);
							ife9c4f19459aa930(cx, fp.wrapping_add(13312), v30, v35, v17, v47.wrapping_sub(v48));
							break 'b9;
						}
					}
					'b14: {
						v53 = ld_u64(((fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v55 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v57 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v58 = bsl_w(v30, v53, v18);
						v59 = bsl_r(v30, v55, v19);
						v60 = bsl_r(v30, v57, v20);
						v62 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
						v63 = and_r(v30, v62);
						v64 = any(&v63);
						if v64 {
							'b15: {
								v66 = fla((fp as u64).wrapping_add(12032), 4);
								v89 = (fp as u64).wrapping_add(12032);
								v67 = fla((fp as u64).wrapping_add(12288), 4);
								v90 = (fp as u64).wrapping_add(12288);
								v68 = i2ce919404dc9322c(cx, fp.wrapping_add(13312), v63, v34, a2, v89, v90);
								v69 = v68;
								v70 = and_r(v63, v69);
								v71 = any(&v70);
								if v71 {
									v79 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v80 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v81 = ic4aadf95a0eb0c66(cx, fp.wrapping_add(13312), v70, v58, v79, v80, a3, a4);
									v82 = bsl_r(v70, v81, v68);
									v85 = v82;
									break 'b15;
								} else {
									v85 = v68;
									break 'b15;
								}
							}
							v86 = bsl_r(v63, v85, v21);
							v87 = orr_r(v22, v63);
							(v74, v75) = (v87, v86);
							break 'b14;
						} else {
							(v74, v75) = (v22, v21);
							break 'b14;
						}
					}
					v76 = bic_r(v30, v74);
					v77 = bsl_r(v76, v59, v17);
					(v16, v17, v18, v19, v20, v21, v22) = (v76, v77, v58, v59, v60, v75, v74);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v25 = bic_r(v1, v22);
		return bsl_r(v25, splat(if false { u32::MAX } else { 0 }), v21);
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4aadf95a0eb0c66(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: u64;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v142: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v117: u64;
	let mut v149: bool;
	let mut v143: bool;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v236: R<1>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v192: R<2>;
	let mut v180: u64;
	let mut v198: bool;
	let mut v193: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	'b5: {
		v4 = k;
		v15 = fla((fp as u64).wrapping_add(1280), 24);
		stj_u64(v4, a0, |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v17 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v4, a1, |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v19 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v4, a2, |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v21 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v23 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v28, v15);
				v32 = v31;
				v33 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v28, v15);
			v56 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, 0u64, splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(splat64(v87 as u64), v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v117 = v87.wrapping_add(1u64);
										(v86, v87, v88) = (v113, v117, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v121 = ceq_r(v32, splat(1u32 as u32));
							v122 = and_r(v77, v121);
							v123 = bic_r(v77, v121);
							v124 = any(&v122);
							if v124 {
								v132 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v122, v15);
								v134 = shr64(v132, (1u64 as u32) % 64);
								v139 = eor_r(v134, sub64(R([vdupq_n_u32(0); 2]), and_r(v132, splat64(1u64 as u64))));
								(v145, v146, v147, v148) = (v122, 0u64, splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v149 = any(&v145);
									if v149 {
										v151 = lt64(splat64(v146 as u64), v55);
										v152 = v151;
										v153 = and_r(v145, v152);
										v154 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v156 = and_r(v151, v154);
										v157 = and_r(v145, v156);
										v158 = any(&v157);
										if v158 {
											v161 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v157, v15);
											v165 = bsl_w(v157, add64(v147, v161), v147);
											v166 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v157, v15);
											v168 = v139;
											v173 = eq64(add64(v168, v165), a3);
											v174 = and_r(v157, v173);
											v175 = bsl_w(v174, v166, v148);
											v176 = bic_r(v157, v60);
											v177 = any(&v176);
											if v177 {
												v180 = v146.wrapping_add(1u64);
												(v145, v146, v147, v148) = (v176, v180, v165, v175);
												continue 'l41;
											} else {
												v142 = v175;
												break 'b42;
											}
										} else {
											v142 = v148;
											break 'b42;
										}
									} else {
										v142 = v148;
										break 'b42;
									}
								}
							} else {
								v142 = v83;
								break 'b42;
							}
						}
						v143 = any(&v123);
						if v143 {
							'b58: {
								v184 = ceq_r(v32, splat(2u32 as u32));
								v185 = and_r(v123, v184);
								v186 = bic_r(v123, v184);
								v187 = any(&v185);
								if v187 {
									(v195, v196, v197) = (v185, 0u64, v142);
									'l57: loop {
										v198 = any(&v195);
										if v198 {
											v200 = lt64(splat64(v196 as u64), v55);
											v201 = v200;
											v202 = and_r(v195, v201);
											v203 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v205 = and_r(v200, v203);
											v206 = and_r(v195, v205);
											v207 = any(&v206);
											if v207 {
												v210 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v206, v15);
												v211 = v210;
												v212 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v206, v15);
												v216 = eq64(v211, a3);
												v217 = and_r(v206, v216);
												v218 = bsl_w(v217, v212, v197);
												v219 = bic_r(v206, v60);
												v220 = any(&v219);
												if v220 {
													v223 = v196.wrapping_add(1u64);
													(v195, v196, v197) = (v219, v223, v218);
													continue 'l57;
												} else {
													v192 = v218;
													break 'b58;
												}
											} else {
												v192 = v197;
												break 'b58;
											}
										} else {
											v192 = v197;
											break 'b58;
										}
									}
								} else {
									v192 = v142;
									break 'b58;
								}
							}
							v193 = orr_r(v60, v186);
							(v127, v128) = (v193, v192);
							break 'b38;
						} else {
							(v127, v128) = (v60, v142);
							break 'b38;
						}
					} else {
						(v127, v128) = (v60, v83);
						break 'b38;
					}
				}
				v129 = bic_r(v61, v127);
				v130 = any(&v129);
				if v130 {
					v226 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v228 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
					v229 = and_r(v129, v228);
					v230 = orr_r(v127, v229);
					v231 = bic_r(v129, v230);
					v232 = any(&v231);
					if v232 {
						sta_u64_o(a4, v231, v128);
						v236 = bsl_r(v231, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v236;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `wave_filter_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4c8cd5bfc26f93b(cx: Cx) {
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
	i216df70316c17acd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e6febfd0512839(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4f3c2be2243b9ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0) & 15] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64_o(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32_o(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i8dbfb2cdd40cd667(cx, fp.wrapping_add(0), v0, v10, a1, a2, a3);
		return ;
	}
}

/// `wave_head_claim_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53298cb1efd8208(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53b1cd7bb29a8fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = add_r(splat(v23 as u32), mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 15] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(v25)[first(&v36) & 15] as u32);
			v38 = (words1(a2)[first(&v36) & 15] as u32);
			v39 = i0e10faa50cfc05b2(cx, fp.wrapping_add(3072), v36, a0, v37, v13, v38);
			v40 = bsl_w(v36, splat64(v39 as u64), v29);
			v41 = bic_r(v27, v36);
			(v27, v28, v29) = (v41, v36, v40);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic560956a2abc0d7f(cx: Cx) {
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
	i1f347503ace57f9f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic58f454d6a8d28fb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v24 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3))) as u32));
				v26 = lda_u64(add64(a0, splat64(176u64 as u64)), v0);
				v29 = lda_u32_o(add64(v26, cat_w(v24, R([vdupq_n_u32(0); 1]))), v0);
				v31 = ceq_r(v29, splat(1u32 as u32));
				v32 = and_r(v0, v31);
				v33 = any(&v32);
				if v33 {
					v40 = lda_u64(add64(a0, splat64(184u64 as u64)), v32);
					v42 = lda_u32(add64(a0, splat64(264u64 as u64)), v32);
					v44 = lda_u32(add64(a0, splat64(268u64 as u64)), v32);
					v46 = lda_u32(add64(a0, splat64(272u64 as u64)), v32);
					v47 = i09e83a57a2629891(cx, fp.wrapping_add(10752), v32, a0, a1, a3);
					v48 = i4b7655c71f2e7304(cx, fp.wrapping_add(10752), v32, a0, v40, v42, v44, v46, v47);
					(v51, v52) = (v32, v48);
					break 'b6;
				} else {
					(v51, v52) = (v5, splat64(v14 as u64));
					break 'b6;
				}
			}
			v53 = bic_r(v0, v51);
			v54 = any(&v53);
			if v54 {
				v56 = i1248f387af40e92f(cx, fp.wrapping_add(10752), v53, a0, a1, v24);
				v57 = bsl_w(v53, v56, v52);
				v37 = v57;
				break 'b5;
			} else {
				v37 = v52;
				break 'b5;
			}
		} else {
			v35 = ide445a41e6d04a16(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59fe74c0f8e0566(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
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
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 15] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 15] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 15] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 15] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 15] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i315b0e7f3c779852(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = i2ead8ee6ec90cba6(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v83 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, 0u32, v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
					v99 = and_r(clt_r(splat(v89 as u32), v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = ib5e5fbb8b76bfb2c(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
						v105 = ib5e5fbb8b76bfb2c(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v89);
						v107 = bsl_r(v100, eq64(v104, v105), v90);
						if v101 {
							v110 = v89.wrapping_add(1u32);
							(v88, v89, v90) = (v100, v110, v107);
							continue 'l6;
						} else {
							v74 = v107;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = i093add83cddae7ae(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic643fc7e183afb08(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	'b5: {
		v1 = k;
		v8 = (fp as u64).wrapping_add(3072);
		v9 = (fp as u64).wrapping_add(40960);
		i1dba9e702cca2dad(cx, fp.wrapping_add(25600), v1, a0, 32u32, v8.wrapping_sub(v9));
		v12 = if2c45e437a6411d7(cx, fp.wrapping_add(25600), v1, v8);
		if ((v12 >= 2u64)) {
			if ((((a1 as u64)) <= v12)) {
				v19 = (fp as u64).wrapping_add(19200);
				v20 = (fp as u64).wrapping_add(38912);
				i706bd244971c1808(cx, fp.wrapping_add(25600), v1, v8, a1, v19.wrapping_sub(v20));
				v24 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v24 == 5u32)) {
					v36 = (fp as u64).wrapping_add(23552);
					v37 = a2.wrapping_add(v36);
					core::ptr::copy((v19 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v28 = (fp as u64).wrapping_add(19200);
	v29 = (fp as u64).wrapping_add(38400);
	ie3360da72d2632be(cx, fp.wrapping_add(25600), v1, v8, v28.wrapping_sub(v29));
	v32 = (fp as u64).wrapping_add(23552);
	v33 = a2.wrapping_add(v32);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
	return ;
}

/// `wv_scans`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic66ed36de626efc6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v59: R<1>;
	let mut v65: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v98: u32;
	'b3: {
		v2 = k;
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, a1), 1);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add_r(a1, splat(12u32 as u32));
			v26 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v23), 1);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a1, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v44 = bsl_r(v34, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(a1, splat(8u32 as u32));
			v56 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			(v61, v62, v63, v64) = (v50, 0u32, splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(splat(v62 as u32), v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v80 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62)));
							v81 = add_r(a1, splat(v80 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v81), 1);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63, v64) = (v94, v98, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a86e891c6bf50c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v237: u64;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v176: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v179: u32;
	let mut v180: u64;
	let mut v193: u32;
	let mut v196: u32;
	let mut v201: u32;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v208: R<2>;
	let mut v210: u64;
	let mut v239: u64;
	let mut v212: R<1>;
	let mut v214: u32;
	let mut v221: u32;
	let mut v229: u32;
	v7 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(40448);
	ic086693179f2f1dc(cx, fp.wrapping_add(23552), v7, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v7) & 15] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v74 = if762121b01fc084b(cx, fp.wrapping_add(23552), v7, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v78 = id2ad57e00e046617(cx, fp.wrapping_add(23552), v7, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v65) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v95 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v96 = (v95 != 0u32);
			if v96 {
				v103 = v96;
				break 'b5;
			} else {
				v100 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v101 = (v100 != 0u32);
				v103 = v101;
				break 'b5;
			}
		}
		if v103 {
			return ;
		} else {
			v108 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v113 = (((v92.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v115 = cge_r(v108, splat(v113 as u32));
			v116 = and_r(v7, v115);
			v117 = bic_r(v7, v116);
			v118 = any(&v117);
			if v118 {
				'b12: {
					v120 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v67 as u64) as *const u8, (v120 as u64) as *mut u8, 176);
					v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(30208), v117, v120, v123);
					v125 = (((v85 as u64)) as *const u64).read_unaligned();
					v127 = v124.wrapping_add(((v125 as u64)));
					v129 = (((v127.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v127.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v129 < v131)) {
						v137 = v129;
						break 'b12;
					} else {
						v137 = v131;
						break 'b12;
					}
				}
				v139 = cge_r(v108, splat(v137 as u32));
				v140 = and_r(v117, v139);
				v141 = orr_r(v116, v140);
				v142 = bic_r(v117, v141);
				v143 = any(&v142);
				if v143 {
					v145 = ifd25853bdc49a619(cx, fp.wrapping_add(23552), v142, v127, v108, 0u32);
					v147 = i67af165203c5a94a(cx, fp.wrapping_add(23552), v142, v67, (lo::<1, 2>(v145)));
					v148 = ifd25853bdc49a619(cx, fp.wrapping_add(23552), v142, v127, v108, 1u32);
					v149 = lo::<1, 2>(v148);
					v150 = ifd25853bdc49a619(cx, fp.wrapping_add(23552), v142, v127, v108, 2u32);
					v151 = lo::<1, 2>(v150);
					v152 = fla((fp as u64).wrapping_add(20992), 4);
					v237 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v142, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v155 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v159 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v161 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v163 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v165 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v167 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v142, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v171 = R([{ let r = 0usize; vshlq_u32(add_r(add_r(v151, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
					(v174, v175) = (v142, 0u32);
					'l15: loop {
						'b20: {
							v176 = any(&v174);
							if v176 {
								v183 = clt_r(splat(v175 as u32), v171);
								v184 = and_r(v174, v183);
								v185 = any(&v184);
								if v185 {
									ib2d29a1066217f3c(cx, fp.wrapping_add(23552), v184, v237, v147, v149, v151, v175);
									v189 = bic_r(v184, v141);
									v190 = any(&v189);
									if v190 {
										v193 = v175.wrapping_add(1u32);
										(v174, v175) = (v189, v193);
										continue 'l15;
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
						v179 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v180 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v142, v67, v179);
						if v143 {
							v196 = 0u32;
							'l25: loop {
								'b29: {
									if v143 {
										v201 = 0u32;
										'l28: loop {
											v203 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v108));
											v204 = 4u32.wrapping_mul(v196);
											v206 = add_r(add_r(v203, splat(v204 as u32)), splat(v201 as u32));
											v208 = add64(splat64(v180 as u64), cat_w(v206, R([vdupq_n_u32(0); 1])));
											v210 = ((v196 as u64)).wrapping_mul(4u64);
											v239 = v210.wrapping_shl(5u64 as u32);
											v212 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v239 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v214 = 24u32.wrapping_sub(8u32.wrapping_mul(v201));
											{ let i = words1(v206); stj_u8(v142, and_r(R([{ let r = 0usize; vshlq_u32(v212.0[r], vdupq_n_s32(-(((v214 as u32) % 32) as i32))) }]), splat(0xff)), |j| ((0u64.wrapping_add((v180 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v143 {
												v221 = v201.wrapping_add(1u32);
												if v143 {
													if ((v221 < 4u32)) {
														v201 = v221;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v143 {
									v229 = v196.wrapping_add(1u32);
									if v143 {
										if ((v229 < 8u32)) {
											v196 = v229;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic70138e3f4e4fe40(cx: Cx) {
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
	i4a090cd922766322(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic70b1b4a449196df(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	ibdc158275ba46463(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `phase_freeze`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic70b29a5d254d337(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v33: u32;
	let mut v36: u64;
	let mut v40: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = (fp as u64).wrapping_add(7168);
	v19 = (fp as u64).wrapping_add(38400);
	iac4580dff611cf57(cx, fp.wrapping_add(22528), v4, a0, v18.wrapping_sub(v19));
	v22 = (((v18 as u64)) as *const u32).read_unaligned();
	id230a94e716e8ff9(cx, fp.wrapping_add(22528), v4, a1, v14, v17, v22);
	v24 = (((v12 as u64)) as *const u64).read_unaligned();
	v28 = a1.wrapping_add((((((v24 as u32)).wrapping_add(12u32)) as u64)));
	v29 = (fp as u64).wrapping_add(14080);
	v30 = (fp as u64).wrapping_add(39936);
	i94fe8d8cb79d5499(cx, fp.wrapping_add(22528), v4, a0, a1, v29.wrapping_sub(v30));
	v33 = i5f97b0cd2e68171c(cx, fp.wrapping_add(22528), v4, v29);
	(((v28 as u64)) as *mut u32).write_unaligned(v33);
	v36 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	id230a94e716e8ff9(cx, fp.wrapping_add(22528), v4, a1, ((v36 as u32)), 0u32, 0u32);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	id230a94e716e8ff9(cx, fp.wrapping_add(22528), v4, a1, ((v40 as u32)), 0u32, 0u32);
	return ;
}

/// `k0_regex`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic72cd0bdc9bdcf42(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v68: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: i64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: i64;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v87: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: u64;
	let mut v122: i64;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: i64;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: i64;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: i64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v188: R<1>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v209: u64;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v230: bool;
	let mut v279: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v232: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v269: i64;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: i64;
	let mut v274: R<2>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v265: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v30 = ica1bb004fdcd887d(cx, fp.wrapping_add(6656), v2, a0, a4, 30u32);
		v32 = cne_r(v30, splat(4294967295u32 as u32));
		v33 = and_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v36 = a0.wrapping_add(8u64);
			v37 = (((v36 as u64)) as *const u64).read_unaligned();
			v38 = a0.wrapping_add(40u64);
			v39 = (((v36 as u64)) as *const u64).read_unaligned();
			v40 = if58729d1bbe42ed3(cx, fp.wrapping_add(7680), v33, v37, v38, v39, v30);
			(v64, v65, v66, v67) = (v33, v40, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v68 = any(&v64);
				if v68 {
					v71 = cne_r(v65, splat(4294967295u32 as u32));
					v72 = and_r(v64, v71);
					v73 = any(&v72);
					if v73 {
						v76 = i58a14eaa9b7a59e0(cx, fp.wrapping_add(6656), v72, a0, v65);
						v77 = v76;
						v78 = and_r(v72, v77);
						v80 = ceq_r(v66, splat(0u32 as u32));
						v81 = and_r(v78, v80);
						v82 = bsl_r(v81, v65, v67);
						v84 = bsl_r(v78, add_r(v66, splat(1u32 as u32)), v66);
						if v73 {
							v87 = i6203f065e4d87954(cx, fp.wrapping_add(6656), v72, a0, v30, v65);
							(v64, v65, v66, v67) = (v72, v87, v84, v82);
							continue 'l3;
						} else {
							(v43, v44) = (v84, v82);
							break 'b4;
						}
					} else {
						(v43, v44) = (v66, v67);
						break 'b4;
					}
				} else {
					(v43, v44) = (v66, v67);
					break 'b4;
				}
			}
		} else {
			(v43, v44) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v45 = ne64(a5, splat64((0i64 as i64) as u64));
		v46 = v45;
		v47 = and_r(v2, v46);
		v49 = (((base_on(&v47, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v50 = eq64(a5, splat64(v49 as u64));
		v51 = v50;
		v52 = bic_r(v47, v51);
		v53 = a0.wrapping_add(256u64);
		v54 = (((base_on(&v52, (v53 as u64)) as u64)) as *const i64).read_unaligned();
		v55 = eq64(a5, splat64(v54 as u64));
		v60 = and_r(v45, orr_r(v50, and_r(v55, ceq_r(v43, splat(3u32 as u32)))));
		v61 = and_r(v2, v60);
		v62 = any(&v61);
		if v62 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v61)] as u32));
			(v93, v94) = (v61, 19u32);
			break 'b11;
		} else {
			(v93, v94) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v95 = bic_r(v2, v93);
		v96 = any(&v95);
		if v96 {
			'b19: {
				v98 = ceq_r(v44, splat(4294967295u32 as u32));
				v99 = v98;
				v100 = bic_r(v95, v99);
				v101 = any(&v100);
				if v101 {
					v106 = fla((fp as u64).wrapping_add(3072), 24);
					v107 = i6413437236fae5d0(cx, fp.wrapping_add(6656), v100, splat64(a0 as u64), v44, v106);
					v109 = bsl_r(v100, ceq_r(v107, R([vdupq_n_u32(0); 1])), v98);
					v112 = v109;
					break 'b19;
				} else {
					v112 = v98;
					break 'b19;
				}
			}
			v113 = v112;
			v114 = and_r(v95, v113);
			v115 = bsl_r(v114, splat(4294967295u32 as u32), splat(v94 as u32));
			v116 = orr_r(v93, v114);
			v117 = bic_r(v95, v116);
			v118 = any(&v117);
			if v118 {
				'b24: {
					v120 = and_r(v117, v46);
					v121 = a0.wrapping_add(248u64);
					v122 = (((base_on(&v120, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v123 = eq64(a5, splat64(v122 as u64));
					v124 = v123;
					v125 = bic_r(v120, v124);
					v126 = (((base_on(&v125, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v129 = and_r(v45, orr_r(v123, eq64(a5, splat64(v126 as u64))));
					v130 = v129;
					v131 = and_r(v117, v130);
					v132 = any(&v131);
					if v132 {
						v135 = fla((fp as u64).wrapping_add(3072), 24);
						v136 = i879233ad1c54bdce(cx, fp.wrapping_add(6656), v131, v135);
						v137 = bsl_r(v131, v136, v129);
						v140 = v137;
						break 'b24;
					} else {
						v140 = v129;
						break 'b24;
					}
				}
				'b27: {
					v141 = v140;
					v142 = and_r(v117, v141);
					v143 = any(&v142);
					if v143 {
						(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v142)] as u32));
						v146 = bsl_r(v142, splat(20u32 as u32), v115);
						v147 = orr_r(v116, v142);
						(v150, v151) = (v147, v146);
						break 'b27;
					} else {
						(v150, v151) = (v116, v115);
						break 'b27;
					}
				}
				v152 = bic_r(v117, v150);
				v153 = any(&v152);
				if v153 {
					v155 = ceq_r(a6, R([vdupq_n_u32(0); 1]));
					v157 = orr_r(v155, eq64(a5, splat64((0i64 as i64) as u64)));
					v158 = v157;
					v159 = bic_r(v152, v158);
					v160 = (((base_on(&v159, (v121 as u64)) as u64)) as *const i64).read_unaligned();
					v161 = ne64(a5, splat64(v160 as u64));
					v162 = v161;
					v163 = and_r(v159, v162);
					v164 = (((base_on(&v163, (v53 as u64)) as u64)) as *const i64).read_unaligned();
					v168 = orr_r(v157, and_r(v161, ne64(a5, splat64(v164 as u64))));
					v169 = and_r(v152, v168);
					v170 = bsl_r(v169, splat(4294967295u32 as u32), v151);
					v171 = orr_r(v150, v169);
					v172 = bic_r(v152, v171);
					v173 = any(&v172);
					if v173 {
						v176 = a0.wrapping_add(8u64);
						v177 = (((v176 as u64)) as *const u64).read_unaligned();
						v178 = a0.wrapping_add(40u64);
						v179 = (((v176 as u64)) as *const u64).read_unaligned();
						v180 = i1422990566ab0133(cx, fp.wrapping_add(6656), v172, v177, v178, v179, a2);
						v181 = add_r(a2, splat(1u32 as u32));
						(v184, v185) = (v172, v181);
						'l32: loop {
							'b37: {
								v186 = any(&v184);
								if v186 {
									v191 = clt_r(v185, v180);
									v192 = and_r(v184, v191);
									v193 = any(&v192);
									if v193 {
										'b42: {
											v196 = i584c08ec20ee5874(cx, fp.wrapping_add(7680), v192, a0, v185);
											v199 = cne_r(and_r(v196, splat(65535u32 as u32)), splat(42u32 as u32));
											v200 = and_r(v192, v199);
											v201 = bic_r(v192, v200);
											v202 = bic_r(v201, v171);
											v203 = any(&v202);
											if v203 {
												v206 = fla((fp as u64).wrapping_add(3072), 24);
												v207 = fla((fp as u64).wrapping_add(4608), 24);
												v208 = (fp as u64).wrapping_add(4608);
												v209 = (fp as u64).wrapping_add(8192);
												i4c09e15fa52821b8(cx, fp.wrapping_add(6656), v202, a0, v185, v208.wrapping_sub(v209));
												v212 = id7e52325ff8eac19(cx, fp.wrapping_add(6656), v202, v206, v207);
												v214 = ceq_r(v212, splat(4294967295u32 as u32));
												v215 = and_r(v202, v214);
												v216 = orr_r(v200, v215);
												v217 = bic_r(v202, v216);
												v218 = bic_r(v217, v171);
												v219 = any(&v218);
												if v219 {
													(v227, v228, v229) = (v218, v181, splat(if false { u32::MAX } else { 0 }));
													'l43: loop {
														'b50: {
															v230 = any(&v227);
															if v230 {
																v238 = clt_r(v228, v185);
																v241 = and_r(v238, ceq_r(v229, R([vdupq_n_u32(0); 1])));
																v242 = and_r(v227, v241);
																v243 = any(&v242);
																if v243 {
																	'b55: {
																		v246 = i584c08ec20ee5874(cx, fp.wrapping_add(7680), v242, a0, v228);
																		v248 = ceq_r(and_r(v246, splat(65535u32 as u32)), splat(42u32 as u32));
																		v249 = v248;
																		v250 = and_r(v242, v249);
																		v251 = any(&v250);
																		if v251 {
																			v254 = ice61153c146f1bc8(cx, fp.wrapping_add(6656), v250, a0, v228);
																			v255 = ice61153c146f1bc8(cx, fp.wrapping_add(6656), v250, a0, v185);
																			v257 = bsl_r(v250, eq64(v254, v255), v248);
																			v260 = v257;
																			break 'b55;
																		} else {
																			v260 = v248;
																			break 'b55;
																		}
																	}
																	v261 = bsl_r(v242, v260, v229);
																	v262 = bic_r(v242, v171);
																	v263 = any(&v262);
																	if v263 {
																		v265 = add_r(v228, splat(1u32 as u32));
																		(v227, v228, v229) = (v262, v265, v261);
																		continue 'l43;
																	} else {
																		v232 = v261;
																		break 'b50;
																	}
																} else {
																	v232 = v229;
																	break 'b50;
																}
															} else {
																v232 = v229;
																break 'b50;
															}
														}
														v234 = ceq_r(v232, R([vdupq_n_u32(0); 1]));
														v235 = and_r(v218, v234);
														v236 = any(&v235);
														if v236 {
															v269 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
															v270 = cat_w(a2, R([vdupq_n_u32(0); 1]));
															v271 = sx64(a3);
															v272 = ((-1i64 as i32) as i64);
															v274 = cat_w(add_r(v43, v212), R([vdupq_n_u32(0); 1]));
															i207b958cb5676a88(cx, fp.wrapping_add(6656), v235, a1, 2u32, splat64(v269 as u64), v270, v271, splat64(v272 as u64), v274, cat_w(v185, R([vdupq_n_u32(0); 1])));
															break 'b42;
														} else {
															break 'b42;
														}
													}
												} else {
													break 'b42;
												}
											} else {
												break 'b42;
											}
										}
										v222 = bic_r(v192, v171);
										v223 = any(&v222);
										if v223 {
											v279 = add_r(v185, splat(1u32 as u32));
											(v184, v185) = (v222, v279);
											continue 'l32;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
							v188 = bsl_r(v172, splat(4294967295u32 as u32), v170);
							v104 = v188;
							break 'b18;
						}
					} else {
						v104 = v170;
						break 'b18;
					}
				} else {
					v104 = v151;
					break 'b18;
				}
			} else {
				v104 = v115;
				break 'b18;
			}
		} else {
			v104 = splat(v94 as u32);
			break 'b18;
		}
	}
	return v104;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7553ff0424f9058(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v41: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	'b4: {
		v1 = k;
		v10 = 0u32;
		v17 = lda_u32(add64(a1, splat64((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v18 = iff8aaf5e1644254b(cx, fp.wrapping_add(2048), v1, a0, v17, a3, 1u32);
		v19 = lo::<1, 2>(v18);
		v24 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v1);
		v26 = clt_r(v19, v24);
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, v24);
			v36 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v28);
			v38 = add_r(v24, mul_r(v31, v36));
			(v43, v44, v45) = (v28, v28, splat(v10 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words1(v48)[first(&v43) & 15] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (l64(a0)[first(&v52) & 15] as u64);
					v54 = (l64(a1)[first(&v52) & 15] as u64);
					v55 = (l64(a2)[first(&v52) & 15] as u64);
					v56 = (words1(a3)[first(&v52) & 15] as u32);
					v57 = ie6eebd05aa8ca113(cx, fp.wrapping_add(2048), v52, v53, v54, v55, 0u32, v56);
					v58 = bsl_r(v52, splat(v57 as u32), v45);
					v59 = bic_r(v43, v52);
					(v43, v44, v45) = (v59, v52, v58);
					continue 'l3;
				} else {
					v62 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v62;
					break 'b4;
				}
			}
		} else {
			v41 = v19;
			break 'b4;
		}
	}
	return v41;
}

