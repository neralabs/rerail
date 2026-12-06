//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
pub(super) unsafe extern "C" fn if6ce3d607b717b1d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v66: bool;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: R<2>;
	let mut v168: u32;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u32;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v326: u64;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v337: bool;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v250: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v264: R<2>;
	let mut v265: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v343: u32;
	let mut v346: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v362: u64;
	let mut v365: R<2>;
	let mut v367: R<4>;
	let mut v368: R<4>;
	let mut v371: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v504: u32;
	let mut v508: R<2>;
	let mut v281: u32;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v291: u32;
	let mut v312: u32;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: bool;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v402: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v416: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v419: u64;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v417: bool;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v483: u64;
	let mut v488: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v501: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: bool;
	let mut v502: R<2>;
	let mut v443: u64;
	let mut v445: u64;
	let mut v447: u64;
	let mut v448: u64;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v457: R<2>;
	let mut v459: R<4>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v66 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(33792), v17[0], v17[1]);
	v79 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i21caf6f2fed31640(cx, fp.wrapping_add(33792), v17[0], v17[1], a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i7ae4700ab417ae6a(cx, fp.wrapping_add(33792), v17[0], v17[1], v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v103 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v17, v123);
			v125 = bic_r(v17, v124);
			v126 = any(&v125);
			if v126 {
				v129 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v129);
				v132 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v132);
				v135 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v136 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v135);
				v138 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v139 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v138);
				v141 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v142 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v141);
				v144 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v145 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v125[0], v125[1], v76, v144);
				v146 = v142.wrapping_add(324u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v147 as u32), v116), splat(3u32 as u32))));
				v154 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v125, v151), 1);
				v157 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v154.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(6u32 as u32));
				v158 = and_r(v125, v157);
				v159 = orr_r(v124, v158);
				v160 = bic_r(v125, v159);
				v161 = any(&v160);
				if v161 {
					'b16: {
						v164 = (((v93 as u64)) as *const u32).read_unaligned();
						v166 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = i366067f2b175f516(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164);
						v168 = (((v146 as u64)) as *const u32).read_unaligned();
						v172 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v168 as u32), v116), splat(0u32 as u32))));
						v175 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v172), 1);
						v176 = ibabb753c96cf243a(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v175[0], v175[1], v164);
						v177 = v145.wrapping_add(320u64);
						v178 = (((v177 as u64)) as *const u32).read_unaligned();
						v179 = v178.wrapping_sub(1u32);
						v180 = (fp as u64).wrapping_add(22784);
						v182 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v183 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v182);
						v185 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v186 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v185);
						v188 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v189 = ie1a04c412fb097b9(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v188);
						v190 = (fp as u64).wrapping_add(24576);
						i18dec6e21a19207b(cx, fp.wrapping_add(33792), v160[0], v160[1], v90, v183, v186, 5u32, v166, 2u32, v189);
						v192 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v192 as u64) as *const u8, (v190 as u64) as *mut u8, 56);
						core::ptr::copy((v190 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						v196 = (((v190.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v197 = (((v146 as u64)) as *const u32).read_unaligned();
						v201 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v197 as u32), v116), splat(2u32 as u32))));
						v204 = ldg_u32_o((0u64.wrapping_add((v142 as u64))) as *const u8, ix_on(v160, v201), 1);
						v205 = v204;
						v206 = icab26b8cceb221d7(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164);
						v207 = cne_r(v206, splat(4294967295u32 as u32));
						v208 = i3d85292e15652154(cx, fp.wrapping_add(33792), v160[0], v160[1], v130, v139, v142, v116[0], v116[1], v164, v166);
						v209 = i8408f5fc18d9c957(cx, fp.wrapping_add(33792), v160[0], v160[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v208[0], v208[1]);
						v210 = and_r(v209, splat(v179 as u32));
						if v161 {
							if ((0u32 <= v179)) {
								(v213, v214, v215, v216, v217) = (v160, v210, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v218 = v145.wrapping_add(384u64);
										v219 = mul_r(splat(16u32 as u32), v214);
										v221 = add64(splat64(v218 as u64), cat_w(v219, R([vdupq_n_u32(0); 2])));
										v222 = { let mut b = bits(&v213); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v224 = ceq_r(v222, splat(0u32 as u32));
										v225 = and_r(v213, v224);
										v226 = any(&v225);
										if v226 {
											v237 = { let mut b = bits(&v225); let mut o = [0; 8]; if b != 0 { let _ix = words2(v219); let _ab: u64 = 0u64.wrapping_add((v218 as u64)); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v116, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
											v238 = bsl_r(v225, v237, v222);
											v241 = v238;
											break 'b24;
										} else {
											v241 = v222;
											break 'b24;
										}
									}
									'b31: {
										v243 = ceq_r(v241, splat(0u32 as u32));
										v244 = and_r(v213, v243);
										v245 = any(&v244);
										if v245 {
											v247 = bsl_r(v244, splat(if true { u32::MAX } else { 0 }), v215);
											v248 = (((v177 as u64)) as *const u32).read_unaligned();
											v250 = 384u32.wrapping_add(16u32.wrapping_mul(v248));
											v252 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v253 = 8u32.wrapping_mul(v252);
											v255 = add_r(splat(v250 as u32), mul_r(splat(v253 as u32), v214));
											(v264, v265) = (v244, 0u32);
											'l30: loop {
												'b44: {
													v266 = any(&v264);
													if v266 {
														v271 = add_r(v176, splat(8u32 as u32));
														v274 = ld_u32((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v264, v271), 1);
														v276 = clt_r(splat(v265 as u32), v274);
														v277 = and_r(v264, v276);
														v278 = any(&v277);
														if v278 {
															v281 = 8u32.wrapping_mul(v265);
															v282 = add_r(v255, splat(v281 as u32));
															v284 = add64(splat64(v145 as u64), cat_w(v282, R([vdupq_n_u32(0); 2])));
															v285 = i65cf193090d6d8d1(cx, fp.wrapping_add(33792), v277[0], v277[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v265);
															{ let i = words2(v282); stj_u64(v277, v285, |j| ((0u64.wrapping_add((v145 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v287 = bic_r(v277, v159);
															v288 = any(&v287);
															if v288 {
																v291 = v265.wrapping_add(1u32);
																(v264, v265) = (v287, v291);
																continue 'l30;
															} else {
																break 'b44;
															}
														} else {
															break 'b44;
														}
													} else {
														break 'b44;
													}
												}
												v268 = bic_r(v244, v159);
												v269 = orr_r(v216, v268);
												(v258, v259) = (v269, v247);
												break 'b31;
											}
										} else {
											(v258, v259) = (v216, v215);
											break 'b31;
										}
									}
									'b45: {
										v260 = bic_r(v213, v258);
										v261 = bic_r(v260, v159);
										v262 = any(&v261);
										if v262 {
											v295 = { let c0: R<2> = sub_r(v241, splat(1u32 as u32)); i2fbe78edf326dfcd(cx, fp.wrapping_add(33792), v261[0], v261[1], v76, v130, v133, v136, v139, v180, v142, v116[0], v116[1], v176[0], v176[1], v208[0], v208[1], c0[0], c0[1], v164, v166) };
											v296 = v295;
											v297 = and_r(v261, v296);
											v298 = orr_r(v258, v297);
											v299 = bic_r(v261, v298);
											v300 = bic_r(v299, v159);
											v303 = bsl_r(v300, and_r(add_r(v214, splat(1u32 as u32)), splat(v179 as u32)), v214);
											(v306, v307) = (v298, v303);
											break 'b45;
										} else {
											(v306, v307) = (v258, v214);
											break 'b45;
										}
									}
									v308 = bic_r(v213, v306);
									v309 = bic_r(v308, v159);
									v310 = any(&v309);
									if v310 {
										v312 = v217.wrapping_add(1u32);
										if v310 {
											if ((v312 <= v179)) {
												(v213, v214, v215, v216, v217) = (v309, v307, v259, v306, v312);
												continue 'l17;
											} else {
												(v228, v229) = (v307, v259);
												break 'b16;
											}
										} else {
											(v228, v229) = (v307, v259);
											break 'b16;
										}
									} else {
										(v228, v229) = (v307, v259);
										break 'b16;
									}
								}
							} else {
								(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v228, v229) = (v210, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v161 {
						'b25: {
							v320 = v207;
							v321 = and_r(v160, v320);
							v322 = bic_r(v160, v320);
							v323 = any(&v321);
							if v323 {
								v326 = v145.wrapping_add(384u64);
								v329 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(1u32 as u32)));
								v331 = add64(splat64(v326 as u64), cat_w(v329, R([vdupq_n_u32(0); 2])));
								{ let mut b = bits(&v321); if b != 0 { let _ix = words2(v329); let _ab: u64 = 0u64.wrapping_add((v326 as u64)); let xs = words2(v205);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
								v336 = v229;
								break 'b25;
							} else {
								v336 = splat(if v66 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b34: {
							v337 = any(&v322);
							if v337 {
								'b39: {
									v339 = and_r(v208, splat(2147483647u32 as u32));
									v341 = add_r(splat(v166.wrapping_mul(8u32) as u32), v339);
									v343 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v346 = add_r(add_r(splat(v343 as u32), mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32));
									v349 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v322, v346), 1);
									v350 = cne_r(v349, splat(0u32 as u32));
									v351 = v350;
									v352 = and_r(v322, v351);
									v353 = any(&v352);
									if v353 {
										v362 = v145.wrapping_add(384u64);
										v365 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v228), splat(2u32 as u32)));
										v367 = add64(splat64(v362 as u64), cat_w(v365, R([vdupq_n_u32(0); 2])));
										v368 = i4acd75b9f231bc30(cx, fp.wrapping_add(33792), v352[0], v352[1], v76, v130, v139, v180, v142, v116[0], v116[1]);
										{ let mut b = bits(&v352); if b != 0 { let _ix = words2(v365); let _ab: u64 = 0u64.wrapping_add((v362 as u64)); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v368))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
										break 'b39;
									} else {
										break 'b39;
									}
								}
								v375 = ceq_r(v229, R([vdupq_n_u32(0); 2]));
								v376 = and_r(v322, v375);
								v377 = bic_r(v322, v375);
								v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
								v379 = any(&v377);
								if v379 {
									'b58: {
										v383 = and_r(v350, splat(if ((v196 != 0u32)) { u32::MAX } else { 0 }));
										v384 = and_r(v377, v383);
										v385 = bic_r(v377, v383);
										v386 = any(&v384);
										if v386 {
											v389 = fla((fp as u64).wrapping_add(28416), 128);
											v390 = { let c0: R<4> = splat64(v76 as u64); let c1: R<4> = splat64(v130 as u64); let c2: R<4> = splat64(v133 as u64); let c3: R<4> = splat64(v136 as u64); let c4: R<4> = splat64(v139 as u64); let c5: R<4> = splat64(v180 as u64); let c6: R<4> = splat64(v142 as u64); icda015d08d409a65(cx, fp.wrapping_add(33792), v384[0], v384[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3], c5[0], c5[1], c5[2], c5[3], c6[0], c6[1], c6[2], c6[3], v116[0], v116[1], v176[0], v176[1], v389[0], v389[1], v389[2], v389[3]) };
											v391 = { let c0: R<4> = splat64(v76 as u64); let c1: R<4> = splat64(v139 as u64); let c2: R<4> = splat64(v180 as u64); i740cc290fe6a416f(cx, fp.wrapping_add(33792), v384[0], v384[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v339[0], v339[1], v389[0], v389[1], v389[2], v389[3], v390[0], v390[1]) };
											v393 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v394 = and_r(v384, v393);
											v395 = bic_r(v384, v393);
											v396 = ceq_r(v391, splat(0u32 as u32));
											v397 = bsl_r(v394, v396, v378);
											v398 = any(&v395);
											if v398 {
												'b67: {
													v404 = v396;
													v405 = and_r(v395, v404);
													v406 = bic_r(v395, v404);
													v407 = any(&v405);
													if v407 {
														'b70: {
															v410 = ceq_r(v167, splat(4294967295u32 as u32));
															v411 = v410;
															v412 = bic_r(v405, v411);
															v413 = any(&v412);
															if v413 {
																v419 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v76 as u64) as *const u8, (v419 as u64) as *mut u8, 176);
																v424 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
																v427 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v412, v424), 1);
																v428 = ide9a49fb1773ecff(cx, fp.wrapping_add(41472), v412[0], v412[1], v419, v145, v228[0], v228[1], v390[0], v390[1], v427[0], v427[1]);
																v430 = bsl_r(v412, ceq_r(v428, splat(4294967295u32 as u32)), v410);
																v433 = v430;
																break 'b70;
															} else {
																v433 = v410;
																break 'b70;
															}
														}
														v434 = bsl_r(v405, v433, v397);
														v416 = v434;
														break 'b67;
													} else {
														v416 = v397;
														break 'b67;
													}
												}
												v417 = any(&v406);
												if v417 {
													'b76: {
														v437 = ceq_r(and_r(v391, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v438 = v437;
														v439 = and_r(v406, v438);
														v440 = any(&v439);
														if v440 {
															v443 = (fp as u64).wrapping_add(33792);
															core::ptr::copy((v76 as u64) as *const u8, (v443 as u64) as *mut u8, 176);
															v445 = (fp as u64).wrapping_add(39424);
															core::ptr::copy((v180 as u64) as *const u8, (v445 as u64) as *mut u8, 56);
															v447 = (((v445 as u64)) as *const u64).read_unaligned();
															v448 = (fp as u64).wrapping_add(39456);
															v449 = (((v448 as u64)) as *const u32).read_unaligned();
															v450 = add_r(splat(v449 as u32), v339);
															v454 = ldg_u32_o((0u64.wrapping_add((v447 as u64))) as *const u8, ix_on(v439, v450), 4);
															v455 = if66296d7d70a763d(cx, fp.wrapping_add(41984), v439[0], v439[1], v443, v454[0], v454[1]);
															v457 = sub_r(and_r(v391, splat(268435455u32 as u32)), splat(1u32 as u32));
															v459 = lda_u64_o(add64(v455, splat64(600u64 as u64)), v439);
															v465 = lda_u32_o(add64(v455, add64(v459, cat_w(mul_r(splat(4u32 as u32), v457), R([vdupq_n_u32(0); 2])))), v439);
															v467 = bsl_r(v439, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v465.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v437);
															v470 = v467;
															break 'b76;
														} else {
															v470 = v437;
															break 'b76;
														}
													}
													v471 = bsl_r(v406, v470, v416);
													v401 = v471;
													break 'b58;
												} else {
													v401 = v416;
													break 'b58;
												}
											} else {
												v401 = v397;
												break 'b58;
											}
										} else {
											v401 = v378;
											break 'b58;
										}
									}
									v402 = any(&v385);
									if v402 {
										'b73: {
											v473 = ceq_r(v167, splat(4294967295u32 as u32));
											v474 = v473;
											v475 = bic_r(v385, v474);
											v476 = any(&v475);
											if v476 {
												v479 = add_r(v176, splat(8u32 as u32));
												v482 = ldg_u32_o((0u64.wrapping_add((v130 as u64))) as *const u8, ix_on(v475, v479), 1);
												v483 = (fp as u64).wrapping_add(33792);
												core::ptr::copy((v76 as u64) as *const u8, (v483 as u64) as *mut u8, 176);
												v488 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v167), splat(2u32 as u32))));
												v491 = ldg_u32_o((0u64.wrapping_add((v139 as u64))) as *const u8, ix_on(v475, v488), 1);
												v492 = ide9a49fb1773ecff(cx, fp.wrapping_add(41472), v475[0], v475[1], v483, v145, v228[0], v228[1], v482[0], v482[1], v491[0], v491[1]);
												v493 = cne_r(v492, splat(4294967295u32 as u32));
												v494 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v205.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
												v495 = and_r(v493, splat(1));
												v498 = bsl_r(v475, ceq_r(v495, and_r(v494, splat(1))), v473);
												v501 = v498;
												break 'b73;
											} else {
												v501 = v473;
												break 'b73;
											}
										}
										v502 = bsl_r(v385, v501, v401);
										v356 = v502;
										break 'b34;
									} else {
										v356 = v401;
										break 'b34;
									}
								} else {
									v356 = v378;
									break 'b34;
								}
							} else {
								v356 = v336;
								break 'b34;
							}
						}
						v358 = ceq_r(v356, R([vdupq_n_u32(0); 2]));
						v359 = and_r(v160, v358);
						v360 = any(&v359);
						if v360 {
							v504 = (((v146 as u64)) as *const u32).read_unaligned();
							v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v504 as u32), v116), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v508, 1, v359, splat(1879048191u32 as u32));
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
}

/// `wv_xown`, called.
pub(super) unsafe extern "C" fn if6d74c7bae676e6e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v12 = add64(a0, splat64(184u64 as u64));
		v13 = lda_u64(v12, v0);
		v14 = add64(a0, splat64(176u64 as u64));
		v15 = lda_u64(v14, v0);
		v19 = lda_u32_o(add64(v15, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v20 = id283bf94ed8b0df3(cx, fp.wrapping_add(10240), v0[0], v0[1], v13[0], v13[1], v13[2], v13[3], v19[0], v19[1]);
		v21 = ceq_r(v20, splat(4294967295u32 as u32));
		v22 = v21;
		v23 = bic_r(v0, v22);
		v24 = any(&v23);
		if v24 {
			v26 = lda_u64(v14, v23);
			v30 = lda_u32_o(add64(v26, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v23);
			v34 = bsl_r(v23, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v30.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v21);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v21;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v0, v38);
		v40 = any(&v39);
		if v40 {
			v42 = lda_u64(v12, v39);
			v44 = { let c0: R<4> = add64(a0, splat64(208u64 as u64)); iffb9066a4485eb9e(cx, fp.wrapping_add(10240), v39[0], v39[1], v42[0], v42[1], v42[2], v42[3], c0[0], c0[1], c0[2], c0[3], v20[0], v20[1]) };
			v46 = bsl_r(v39, cne_r(v44, splat(4294967295u32 as u32)), v37);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v37;
			break 'b6;
		}
	}
	return v49;
}

/// `sk_rank_put`, called.
pub(super) unsafe extern "C" fn if6de7a2e82308373(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v32: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: u32;
	let mut v47: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u32;
	'b4: {
		v6 = k;
		v17 = if8af43e2f46016c2(cx, fp.wrapping_add(2560), v6[0], v6[1], 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (v17.wrapping_shr(56u64 as u32) as u32);
		v22 = (v17.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v22 & 9223372036854775808u64)) == 0u64)) {
			(v26, v27) = (v22, 0u32);
			'l3: loop {
				v28 = v26.wrapping_shl(1u64 as u32);
				v29 = v27.wrapping_add(1u32);
				v30 = any(&v6);
				if v30 {
					if ((((v28 & 9223372036854775808u64)) == 0u64)) {
						(v26, v27) = (v28, v29);
						continue 'l3;
					} else {
						v32 = v29;
						break 'b4;
					}
				} else {
					v32 = v29;
					break 'b4;
				}
			}
		} else {
			v32 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v33 = v32.wrapping_add(1u32);
		v34 = v20.wrapping_mul(32u32);
		if ((v33 < 32u32)) {
			v47 = v33;
			break 'b11;
		} else {
			v47 = 32u32;
			break 'b11;
		}
	}
	v52 = v18.wrapping_add((((v34.wrapping_add(v47).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v53 = (a2 as u32);
	v54 = (((v52 as u64)) as *const u32).read_unaligned();
	(((v52 as u64)) as *mut u32).write_unaligned(v54.wrapping_add(v53));
	return ;
}

/// `packed_get`, called.
pub(super) unsafe extern "C" fn if7114dfebf6dc61c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v25: R<4>;
	let mut v17: u64;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: u32;
	let mut v27: R<4>;
	let mut v30: R<4>;
	let mut v31: i64;
	let mut v35: R<4>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v43: R<4>;
	'b3: {
		v5 = k;
		v10 = i905d42d9261e2d9f(cx, fp.wrapping_add(2560), v5[0], v5[1], a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = i8271b9a2a754403f(cx, fp.wrapping_add(2560), v5[0], v5[1], v10, a1[0], a1[1]);
			v25 = v15;
			break 'b3;
		} else {
			v17 = i905d42d9261e2d9f(cx, fp.wrapping_add(2560), v5[0], v5[1], a0, 0u32);
			v18 = i8271b9a2a754403f(cx, fp.wrapping_add(2560), v5[0], v5[1], v17, a1[0], a1[1]);
			v20 = i7780d2e64be53af2(cx, fp.wrapping_add(2560), v5[0], v5[1], v10.wrapping_add(8u64), a1[0], a1[1]);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i7780d2e64be53af2(cx, fp.wrapping_add(2560), v5[0], v5[1], v10.wrapping_add(72u64), a1[0], a1[1]);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `same_cols`, called.
pub(super) unsafe extern "C" fn if712e8b788d600e7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: i64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v41: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i412bd789014d4bdb(cx, fp.wrapping_add(17408), v15[0], v15[1], a0, a1, a2[0], a2[1]);
				v20 = fla((fp as u64).wrapping_add(14080), 80);
				i071bde0aa29679b7(cx, fp.wrapping_add(17408), v15[0], v15[1], a0, v19[0], v19[1]);
				v22 = fla((fp as u64).wrapping_add(26112), 80);
				cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v15, 80);
				v24 = { let c0: R<2> = splat(v16 as u32); if127705edc45d57b(cx, fp.wrapping_add(17408), v15[0], v15[1], v20[0], v20[1], v20[2], v20[3], a2[0], a2[1], c0[0], c0[1]) };
				v25 = i02046eb0ff24ad87(cx, fp.wrapping_add(7680), v15[0], v15[1], a3, a4, v16);
				v27 = ne64(v24, splat64(v25 as u64));
				v28 = and_r(v15, v27);
				v29 = bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v17);
				v30 = orr_r(v18, v28);
				v31 = bic_r(v15, v30);
				v32 = any(&v31);
				if v32 {
					v41 = v16.wrapping_add(1u32);
					if v32 {
						if ((v41 < a5)) {
							(v15, v16, v17, v18) = (v31, v41, v29, v30);
							continue 'l3;
						} else {
							(v34, v35) = (v30, v29);
							break 'b4;
						}
					} else {
						(v34, v35) = (v30, v29);
						break 'b4;
					}
				} else {
					(v34, v35) = (v30, v29);
					break 'b4;
				}
			}
		} else {
			(v34, v35) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v36 = bic_r(v2, v34);
	return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
}

/// `consolidate_sort_items`'s chunk of every lane.
pub(super) unsafe fn if715a91589b5806c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4348eb377fdb313b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_stats_inner`, called.
pub(super) unsafe extern "C" fn if77b2a54c493b549(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v7: R<2>;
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
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(55808), v7[0], v7[1]);
	v56 = (fp as u64).wrapping_add(72704);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v7[0], v7[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v7[0], v7[1], v59);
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
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			id7704c0d3c522aa5(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(75776), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(75776), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ie1a04c412fb097b9(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i680594ae854a1e67(cx, fp.wrapping_add(55808), v7[0], v7[1], v133, v129[0], v129[1]);
			v136 = fla((fp as u64).wrapping_add(58880), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(58880), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ie1a04c412fb097b9(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ie1a04c412fb097b9(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v143);
			v145 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			{ let c0: R<4> = splat64(v144 as u64); i0bbe45c827781826(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v122[0], v122[1], v122[2], v122[3], v149[0], v149[1]) };
			v152 = fla((fp as u64).wrapping_add(81920), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(81920), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			v155 = fla((fp as u64).wrapping_add(45824), 288);
			{ let c0: R<4> = splat64(v140 as u64); i0ab5fc010e07eaec(cx, fp.wrapping_add(55808), v7[0], v7[1], v122[0], v122[1], v122[2], v122[3], c0[0], c0[1], c0[2], c0[3]) };
			v157 = fla((fp as u64).wrapping_add(80896), 288);
			cpyb((fp as u64).wrapping_add(45824), (fp as u64).wrapping_add(80896), &v7, 288);
			{ let c0: R<4> = splat64(v140 as u64); i6223c0e13786d73d(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v141[0], v141[1], v141[2], v141[3], v155[0], v155[1], v155[2], v155[3], v79, a30[0], a30[1], a31, a28) };
			return ;
		}
	}
}

/// `anti_rows_clear`'s chunk of every lane.
pub(super) unsafe fn if810db6f33eb4c73(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ia5f63e28cf3ab787(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `enc_pick`, called.
pub(super) unsafe extern "C" fn if814e95385c55f29(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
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
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (fp as u64).wrapping_add(7936);
			v19 = (fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (fp as u64).wrapping_add(9984);
			ieceaa7421b606322(cx, fp.wrapping_add(14848), v1[0], v1[1], v20, v21);
			v24 = (fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (fp as u64).wrapping_add(7940);
			v90 = (fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (fp as u64).wrapping_add(7944);
			v94 = (fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (fp as u64).wrapping_add(7948);
			v98 = (fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (fp as u64).wrapping_add(7940);
						v121 = (fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (fp as u64).wrapping_add(7960);
						v125 = (fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (fp as u64).wrapping_add(7968);
						v129 = (fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (fp as u64).wrapping_add(7976);
						v133 = (fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (fp as u64).wrapping_add(7940);
			v145 = (fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `merge_encplan_items`'s chunk of every lane.
pub(super) unsafe fn if886e202f074b793(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i2838b7a82d9eeafd(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_bloom_hash`, called.
pub(super) unsafe extern "C" fn if8af43e2f46016c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u64 {
	let k = R([k_0, k_1]);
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

/// `k0_pass_clear_items_inner`, called.
pub(super) unsafe extern "C" fn if8c6938b38aee1c9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i2367824062f7d628(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `part_at`, called.
pub(super) unsafe extern "C" fn if8d1f9fb1aa878a4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	v0 = k;
	v13 = lda_u64(a0, v0);
	v14 = add64(a0, splat64(56u64 as u64));
	v15 = lda_u32(v14, v0);
	v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	v21 = lda_u64(a0, v0);
	v22 = lda_u32(v14, v0);
	v28 = lda_u32_o(add64(v21, cat_w(add_r(v22, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
	v29 = lda_u64(a0, v0);
	v30 = add64(a0, splat64(48u64 as u64));
	v31 = lda_u32(v30, v0);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
	v37 = lda_u64(a0, v0);
	v38 = lda_u32(v30, v0);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v38, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 2]))), v0);
	v44 = sub_r(v43, v36);
	v46 = sub_r(sub_r(v28, v20), v44);
	v47 = sub_r(v20, v36);
	v48 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v20; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v36; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v44; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v46; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v47; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `house_header_items_inner`, called.
pub(super) unsafe extern "C" fn if8e6dac9481b35f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v60 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_put`, called.
pub(super) unsafe extern "C" fn if8f66ef7334bead1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			idc9c8c7917124dfa(cx, fp.wrapping_add(1536), v2[0], v2[1], a0);
			v17 = i981e926d5dbd5f7d(cx, fp.wrapping_add(1536), v2[0], v2[1], a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `wv_group_work`, called.
pub(super) unsafe extern "C" fn if8fd6c4a8c402c34(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			v54 = fla((fp as u64).wrapping_add(8704), 4);
			{ let p = ((fp as u64).wrapping_add(8704)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v56 = fla((fp as u64).wrapping_add(8960), 4);
			{ let p = ((fp as u64).wrapping_add(8960)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v58 = fla((fp as u64).wrapping_add(27904), 288);
			i5f1712bafbdaa39b(cx, fp.wrapping_add(46592), v51[0], v51[1], a0, a1, a2, a4, a5[0], a5[1], a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v60 = fla((fp as u64).wrapping_add(66048), 288);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66048), &v51, 288);
			v62 = fla((fp as u64).wrapping_add(37376), 288);
			cpyb((fp as u64).wrapping_add(37376), (fp as u64).wrapping_add(27904), &v51, 288);
			v64 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(37376), &v51, 288);
			v66 = iacf3db55d35b523e(cx, fp.wrapping_add(19456), v51[0], v51[1], v64[0], v64[1], v64[2], v64[3], a6[0], a6[1], v54[0], v54[1], v54[2], v54[3], v56[0], v56[1], v56[2], v56[3]);
			v67 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v69 = cne_r(v66, splat(4294967295u32 as u32));
			v70 = and_r(v51, v69);
			v71 = bic_r(v51, v69);
			v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8704)) as *const u32).add(4 * r)); r += 1; } R(_o) };
			v75 = bsl_r(v51, add_r(v67, bsl_r(v71, splat(0u32 as u32), v72)), splat(0u32 as u32));
			v78 = v75;
			break 'b6;
		} else {
			v78 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v78;
}

/// `merge_count`'s chunk of every lane.
pub(super) unsafe fn if91acfe9d414dea2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie1d577702e953958(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `wave_seed_seed`'s chunk of every lane.
pub(super) unsafe fn if9277ae8e16ee99d(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i89ef0ba54036fc0f(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ord_of`, called.
pub(super) unsafe extern "C" fn if9328b5a15be183c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v104: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v114: bool;
	let mut v116: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v66: u64;
	let mut v67: u32;
	let mut v72: u64;
	let mut v74: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v93: u32;
	let mut v97: u64;
	let mut v98: u32;
	let mut v101: u64;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ie1a04c412fb097b9(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v22);
	v24 = (fp as u64).wrapping_add(6912);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	idc4517e04793b4dc(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	core::ptr::copy((v27 as u64) as *const u8, (v24 as u64) as *mut u8, 80);
	v32 = (fp as u64).wrapping_add(7008);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	(((v32 as u64)) as *mut u32).write_unaligned(v34);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = v24.wrapping_add(80u64);
			v41 = v38.wrapping_add((((v37 as u64)).wrapping_mul(4u64)));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v104 = (((v19 as u64)) as *const u64).read_unaligned();
				v109 = (((v104.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v112 = v109;
				break 'b4;
			} else {
				v112 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v41 as u64)) as *mut u32).write_unaligned(v112);
			v114 = any(&v2);
			if v114 {
				v116 = v37.wrapping_add(1u32);
				if v114 {
					if ((v116 < 4u32)) {
						v37 = v116;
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
		v45 = (fp as u64).wrapping_add(7016);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(v47);
		v49 = (fp as u64).wrapping_add(7048);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v24 as u64) as *const u8, (v51 as u64) as *mut u8, 104);
		v53 = (fp as u64).wrapping_add(19552);
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = i185331572a537aab(cx, fp.wrapping_add(23552), v2[0], v2[1], v23, v50, v54, v51.wrapping_add(80u64));
		(((v49 as u64)) as *mut u8).write_unaligned((((v56 != 4294967295u32)) as u8));
		v59 = (fp as u64).wrapping_add(7020);
		v60 = (fp as u64).wrapping_add(6960);
		v61 = (((v60 as u64)) as *const u32).read_unaligned();
		v62 = (fp as u64).wrapping_add(6956);
		v63 = (((v62 as u64)) as *const u32).read_unaligned();
		(((v59 as u64)) as *mut u32).write_unaligned(v61.wrapping_sub(v63));
		v66 = (fp as u64).wrapping_add(7024);
		v67 = (((v59 as u64)) as *const u32).read_unaligned();
		(((v66 as u64)) as *mut u32).write_unaligned(v67.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v72 = (fp as u64).wrapping_add(7028);
		v74 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v72 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v74 as u32))));
		v78 = (fp as u64).wrapping_add(7032);
		v79 = (((v72 as u64)) as *const u32).read_unaligned();
		(((v78 as u64)) as *mut u32).write_unaligned(v79.wrapping_add(32u32));
		v82 = (fp as u64).wrapping_add(7036);
		v83 = (((v78 as u64)) as *const u32).read_unaligned();
		v84 = (((v59 as u64)) as *const u32).read_unaligned();
		v86 = 4u32.wrapping_mul(v84).wrapping_add(7u32);
		(((v82 as u64)) as *mut u32).write_unaligned(v83.wrapping_add(((v86 & ((!7u32))))));
		v91 = (fp as u64).wrapping_add(7040);
		v92 = (((v82 as u64)) as *const u32).read_unaligned();
		v93 = (((v66 as u64)) as *const u32).read_unaligned();
		(((v91 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(8u32.wrapping_mul(v93)));
		v97 = (fp as u64).wrapping_add(7044);
		v98 = (((v91 as u64)) as *const u32).read_unaligned();
		(((v97 as u64)) as *mut u32).write_unaligned(v98.wrapping_add(16u32));
		v101 = (fp as u64).wrapping_add(14336);
		core::ptr::copy((v24 as u64) as *const u8, (v101 as u64) as *mut u8, 144);
		return ;
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn if98ea4d7127efea6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(488u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = { let c0: R<2> = splat(a4 as u32); ia34608639fe1a06c(cx, fp.wrapping_add(2048), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1], c0[0], c0[1]) };
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v63 = id283bf94ed8b0df3(cx, fp.wrapping_add(2048), v51[0], v51[1], a1[0], a1[1], a1[2], a1[3], v62[0], v62[1]);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = i366067f2b175f516(cx, fp.wrapping_add(0), v2[0], v2[1], v13, v17, v22, a3[0], a3[1], a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `merge_enc`'s chunk of every lane.
pub(super) unsafe fn if99899a787120d31(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	icd1158df5e5aad07(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn if9c3ef7a0ceaa994(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v74: R<2>;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v103: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 368);
			v22 = fla((fp as u64).wrapping_add(39680), 368);
			v23 = (fp as u64).wrapping_add(51456);
			i297acb71bf87cbcb(cx, fp.wrapping_add(75264), v1[0], v1[1], a0, v17);
			v25 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v23 as u64); 8], &v1, 368);
			v28 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(63488), 368);
			cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((fp as u64).wrapping_add(19968), 368);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v1, 368);
			v41 = i2df3af30b6086034(cx, fp.wrapping_add(32768), v1[0], v1[1], v21[0], v21[1], v21[2], v21[3]);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = { let c0: R<2> = splat(v17 as u32); i3208a6120f978add(cx, fp.wrapping_add(42496), v58[0], v58[1], a0, c0[0], c0[1], v46[0], v46[1]) };
								v63 = fla((fp as u64).wrapping_add(39168), 80);
								i071bde0aa29679b7(cx, fp.wrapping_add(42496), v58[0], v58[1], a0, v62[0], v62[1]);
								v65 = fla((fp as u64).wrapping_add(51200), 80);
								cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v58, 80);
								v67 = { let c0: R<2> = splat(2u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(42496), v58[0], v58[1], v63[0], v63[1], v63[2], v63[3], v46[0], v46[1], c0[0], c0[1]) };
								v68 = eq64(v67, a3);
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = { let c0: R<2> = splat(v17 as u32); i3208a6120f978add(cx, fp.wrapping_add(42496), v70[0], v70[1], a0, c0[0], c0[1], v46[0], v46[1]) };
									i071bde0aa29679b7(cx, fp.wrapping_add(42496), v70[0], v70[1], a0, v74[0], v74[1]);
									cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v70, 80);
									v77 = { let c0: R<2> = splat(3u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(42496), v70[0], v70[1], v63[0], v63[1], v63[2], v63[3], v46[0], v46[1], c0[0], c0[1]) };
									v79 = bsl_r(v70, eq64(v77, a4), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = { let c0: R<2> = splat(v17 as u32); i3208a6120f978add(cx, fp.wrapping_add(42496), v84[0], v84[1], a0, c0[0], c0[1], v46[0], v46[1]) };
									i071bde0aa29679b7(cx, fp.wrapping_add(42496), v84[0], v84[1], a0, v87[0], v87[1]);
									cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v84, 80);
									v90 = { let c0: R<2> = splat(4u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(42496), v84[0], v84[1], v63[0], v63[1], v63[2], v63[3], v46[0], v46[1], c0[0], c0[1]) };
									v92 = bsl_r(v84, eq64(v90, a5), v82);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v82;
									break 'b15;
								}
							}
							'b18: {
								v96 = v95;
								v97 = and_r(v58, v96);
								v98 = any(&v97);
								if v98 {
									v100 = { let c0: R<2> = splat(v17 as u32); i3208a6120f978add(cx, fp.wrapping_add(42496), v97[0], v97[1], a0, c0[0], c0[1], v46[0], v46[1]) };
									i071bde0aa29679b7(cx, fp.wrapping_add(42496), v97[0], v97[1], a0, v100[0], v100[1]);
									cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v97, 80);
									v103 = { let c0: R<2> = splat(5u32 as u32); if127705edc45d57b(cx, fp.wrapping_add(42496), v97[0], v97[1], v63[0], v63[1], v63[2], v63[3], v46[0], v46[1], c0[0], c0[1]) };
									v105 = bsl_r(v97, (lo::<2, 4>(v103)), v47);
									v106 = orr_r(v48, v97);
									(v109, v110) = (v106, v105);
									break 'b18;
								} else {
									(v109, v110) = (v48, v47);
									break 'b18;
								}
							}
							v111 = bic_r(v58, v109);
							v112 = any(&v111);
							if v112 {
								v114 = i2df3af30b6086034(cx, fp.wrapping_add(32768), v111[0], v111[1], v21[0], v21[1], v21[2], v21[3]);
								(v45, v46, v47, v48) = (v111, v114, v110, v109);
								continue 'l4;
							} else {
								(v51, v52) = (v109, v110);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `atoms_end`, called.
pub(super) unsafe extern "C" fn ifa102fd7f35f61da(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v2);
			v16 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v17 = add_r(v16, splat(64u32 as u32));
			v20 = and_r(v17, splat(((!7u32)) as u32));
			v21 = lda_u64(a0, v2);
			v24 = lda_u32_o(add64(v21, cat_w(v17, R([vdupq_n_u32(0); 2]))), v2);
			v27 = add_r(v20, mul_r(v24, splat((8i64 as i32) as u32)));
			v32 = lda_u32_o(add64(v14, cat_w(add_r(v27, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v2);
			v36 = v32;
			break 'b3;
		} else {
			v34 = i633c54e387ed9dde(cx, fp.wrapping_add(0), v2[0], v2[1], v8, a1[0], a1[1]);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `delta_instance`, called.
pub(super) unsafe extern "C" fn ifa213b77fa090d6c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

