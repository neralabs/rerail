//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6886b7578c67375(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v66: bool;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<1>;
	let mut v169: u32;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v197: u32;
	let mut v198: u32;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v336: R<1>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v347: R<2>;
	let mut v352: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v353: bool;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v251: u32;
	let mut v253: u32;
	let mut v254: u32;
	let mut v256: R<1>;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v267: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v367: u64;
	let mut v370: R<1>;
	let mut v372: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v379: bool;
	let mut v540: u32;
	let mut v544: R<1>;
	let mut v287: u32;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v385: u32;
	let mut v388: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v297: u32;
	let mut v318: u32;
	let mut v398: u64;
	let mut v401: R<1>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v438: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v455: u64;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v453: bool;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v519: u64;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v470: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v538: R<1>;
	let mut v479: u64;
	let mut v481: u64;
	let mut v483: u64;
	let mut v484: u64;
	let mut v485: u32;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: R<2>;
	let mut v493: R<1>;
	let mut v495: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v66 = false;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (fp as u64).wrapping_add(7936);
	v78 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(33792), v17);
	v80 = (fp as u64).wrapping_add(50688);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i1589d6829c219f01(cx, fp.wrapping_add(33792), v17, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = i31c96e1c255d59d3(cx, fp.wrapping_add(33792), v17, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v104 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v105 = (v104 != 0u32);
			if v105 {
				v112 = v105;
				break 'b5;
			} else {
				v109 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v110 = (v109 != 0u32);
				v112 = v110;
				break 'b5;
			}
		}
		if v112 {
			return ;
		} else {
			v117 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(8u32) as u32), a28);
			v122 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v17, v124);
			v126 = bic_r(v17, v125);
			v127 = any(&v126);
			if v127 {
				v130 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v130);
				v133 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v133);
				v136 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v136);
				v139 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v140 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v139);
				v142 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v142);
				v145 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v146 = i3da52405010071fc(cx, fp.wrapping_add(33792), v126, v77, v145);
				v147 = v143.wrapping_add(324u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v152 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v148 as u32), v117), splat(3u32 as u32))));
				v155 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v126, v152), 1);
				v158 = cne_r(R([{ let r = 0usize; vshlq_u32(v155.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v159 = and_r(v126, v158);
				v160 = orr_r(v125, v159);
				v161 = bic_r(v126, v160);
				v162 = any(&v161);
				if v162 {
					'b16: {
						v165 = (((v94 as u64)) as *const u32).read_unaligned();
						v167 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = i92cb75a459ad4faa(cx, fp.wrapping_add(33792), v161, v131, v140, v143, v117, v165);
						v169 = (((v147 as u64)) as *const u32).read_unaligned();
						v173 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v169 as u32), v117), splat(0u32 as u32))));
						v176 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v161, v173), 1);
						v177 = i628f59762b6af472(cx, fp.wrapping_add(33792), v161, v131, v176, v165);
						v178 = v146.wrapping_add(320u64);
						v179 = (((v178 as u64)) as *const u32).read_unaligned();
						v180 = v179.wrapping_sub(1u32);
						v181 = (fp as u64).wrapping_add(22784);
						v183 = (((v91.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
						v184 = i3da52405010071fc(cx, fp.wrapping_add(33792), v161, v77, v183);
						v186 = (((v91.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v187 = i3da52405010071fc(cx, fp.wrapping_add(33792), v161, v77, v186);
						v189 = (((v91.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v190 = i3da52405010071fc(cx, fp.wrapping_add(33792), v161, v77, v189);
						v191 = (fp as u64).wrapping_add(24576);
						i6ae44a80434143d0(cx, fp.wrapping_add(33792), v161, v91, v184, v187, 5u32, v167, 2u32, v190);
						v193 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 56);
						core::ptr::copy((v191 as u64) as *const u8, (v181 as u64) as *mut u8, 56);
						v197 = (((v191.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v198 = (((v147 as u64)) as *const u32).read_unaligned();
						v202 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v198 as u32), v117), splat(2u32 as u32))));
						v205 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v161, v202), 1);
						v206 = v205;
						v207 = ie092b24b04dc261c(cx, fp.wrapping_add(33792), v161, splat64(v131 as u64), v140, splat64(v143 as u64), v117, v165);
						v208 = cne_r(v207, splat(4294967295u32 as u32));
						v209 = ia4f8ead1515002e4(cx, fp.wrapping_add(33792), v161, v131, v140, v143, v117, v165, v167);
						v210 = i9f55ced747f5dc02(cx, fp.wrapping_add(33792), v161, v77, v131, v134, v137, v140, v181, v143, v117, v177, v209);
						v211 = and_r(v210, splat(v180 as u32));
						if v162 {
							if ((0u32 <= v180)) {
								(v214, v215, v216, v217, v218) = (v161, v211, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
								'l17: loop {
									'b24: {
										v219 = v146.wrapping_add(384u64);
										v220 = mul_r(splat(16u32 as u32), v215);
										v222 = add64(splat64(v219 as u64), cat_w(v220, R([vdupq_n_u32(0); 1])));
										v223 = { let mut b = bits(&v214); let mut o = [0; 8]; if b != 0 { let _ix = words1(v220); let _ab: u64 = 0u64.wrapping_add((v219 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v225 = ceq_r(v223, splat(0u32 as u32));
										v226 = and_r(v214, v225);
										v227 = any(&v226);
										if v227 {
											v238 = { let mut b = bits(&v226); let mut o = [0; 8]; if b != 0 { let _ix = words1(v220); let _ab: u64 = 0u64.wrapping_add((v219 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v117, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v239 = bsl_r(v226, v238, v223);
											v242 = v239;
											break 'b24;
										} else {
											v242 = v223;
											break 'b24;
										}
									}
									'b31: {
										v244 = ceq_r(v242, splat(0u32 as u32));
										v245 = and_r(v214, v244);
										v246 = any(&v245);
										if v246 {
											v248 = bsl_r(v245, splat(if true { u32::MAX } else { 0 }), v216);
											v249 = (((v178 as u64)) as *const u32).read_unaligned();
											v251 = 384u32.wrapping_add(16u32.wrapping_mul(v249));
											v253 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
											v254 = 8u32.wrapping_mul(v253);
											v256 = add_r(splat(v251 as u32), mul_r(splat(v254 as u32), v215));
											(v265, v266) = (v245, 0u32);
											'l30: loop {
												'b44: {
													v267 = any(&v265);
													if v267 {
														v272 = add_r(v177, splat(8u32 as u32));
														v275 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v265, v272), 1);
														v276 = i73febd2a303ef46e(cx, fp.wrapping_add(34816), v265, v131, v177);
														v277 = v276;
														v278 = bic_r(v265, v277);
														v282 = clt_r(splat(v266 as u32), sub_r(v275, bsl_r(v278, splat(0u32 as u32), splat(1u32 as u32))));
														v283 = and_r(v265, v282);
														v284 = any(&v283);
														if v284 {
															v287 = 8u32.wrapping_mul(v266);
															v288 = add_r(v256, splat(v287 as u32));
															v290 = add64(splat64(v146 as u64), cat_w(v288, R([vdupq_n_u32(0); 1])));
															v291 = i2523a19d0d84501e(cx, fp.wrapping_add(33792), v283, v77, v131, v134, v137, v140, v181, v143, v117, v177, v266);
															{ let i = words1(v288); stj_u64(v283, v291, |j| ((0u64.wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v293 = bic_r(v283, v160);
															v294 = any(&v293);
															if v294 {
																v297 = v266.wrapping_add(1u32);
																(v265, v266) = (v293, v297);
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
												v269 = bic_r(v245, v160);
												v270 = orr_r(v217, v269);
												(v259, v260) = (v270, v248);
												break 'b31;
											}
										} else {
											(v259, v260) = (v217, v216);
											break 'b31;
										}
									}
									'b45: {
										v261 = bic_r(v214, v259);
										v262 = bic_r(v261, v160);
										v263 = any(&v262);
										if v263 {
											v301 = ie89c73b7ddb9b59c(cx, fp.wrapping_add(33792), v262, v77, v131, v134, v137, v140, v181, v143, v117, v177, v209, sub_r(v242, splat(1u32 as u32)), v165, v167);
											v302 = v301;
											v303 = and_r(v262, v302);
											v304 = orr_r(v259, v303);
											v305 = bic_r(v262, v304);
											v306 = bic_r(v305, v160);
											v309 = bsl_r(v306, and_r(add_r(v215, splat(1u32 as u32)), splat(v180 as u32)), v215);
											(v312, v313) = (v304, v309);
											break 'b45;
										} else {
											(v312, v313) = (v259, v215);
											break 'b45;
										}
									}
									v314 = bic_r(v214, v312);
									v315 = bic_r(v314, v160);
									v316 = any(&v315);
									if v316 {
										v318 = v218.wrapping_add(1u32);
										if v316 {
											if ((v318 <= v180)) {
												(v214, v215, v216, v217, v218) = (v315, v313, v260, v312, v318);
												continue 'l17;
											} else {
												(v229, v230) = (v313, v260);
												break 'b16;
											}
										} else {
											(v229, v230) = (v313, v260);
											break 'b16;
										}
									} else {
										(v229, v230) = (v313, v260);
										break 'b16;
									}
								}
							} else {
								(v229, v230) = (v211, splat(if false { u32::MAX } else { 0 }));
								break 'b16;
							}
						} else {
							(v229, v230) = (v211, splat(if false { u32::MAX } else { 0 }));
							break 'b16;
						}
					}
					if v162 {
						'b25: {
							v326 = i73febd2a303ef46e(cx, fp.wrapping_add(33792), v161, v131, v177);
							v327 = v326;
							v328 = and_r(v161, v327);
							v329 = bic_r(v161, v327);
							v330 = any(&v328);
							if v330 {
								v336 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v229), splat(1u32 as u32))));
								v337 = sx64(v206);
								v338 = add_r(v177, splat(8u32 as u32));
								v341 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v328, v338), 1);
								v342 = i73febd2a303ef46e(cx, fp.wrapping_add(34816), v328, v131, v177);
								v343 = v342;
								v344 = bic_r(v328, v343);
								v347 = iaa0c63c7d64ae367(cx, fp.wrapping_add(33792), v328, v77, v131, v134, v137, v140, v181, v143, v117, v177, sub_r(v341, bsl_r(v344, splat(0u32 as u32), splat(1u32 as u32))));
								i530ae54268427d0e(cx, fp.wrapping_add(33792), v328, v146, v336, mul64(v337, v347));
								v352 = v230;
								break 'b25;
							} else {
								v352 = splat(if v66 { u32::MAX } else { 0 });
								break 'b25;
							}
						}
						'b34: {
							v353 = any(&v329);
							if v353 {
								'b39: {
									v355 = v208;
									v356 = and_r(v329, v355);
									v357 = bic_r(v329, v355);
									v358 = any(&v356);
									if v358 {
										v367 = v146.wrapping_add(384u64);
										v370 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v229), splat(1u32 as u32)));
										v372 = add64(splat64(v367 as u64), cat_w(v370, R([vdupq_n_u32(0); 1])));
										{ let mut b = bits(&v356); if b != 0 { let _ix = words1(v370); let _ab: u64 = 0u64.wrapping_add((v367 as u64)); let xs = words1(v206);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										v375 = bsl_r(v356, v230, v352);
										v378 = v375;
										break 'b39;
									} else {
										v378 = v352;
										break 'b39;
									}
								}
								v379 = any(&v357);
								if v379 {
									'b56: {
										v381 = and_r(v209, splat(2147483647u32 as u32));
										v383 = add_r(splat(v167.wrapping_mul(8u32) as u32), v381);
										v385 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v388 = add_r(add_r(splat(v385 as u32), mul_r(splat(128u32 as u32), v383)), splat(8u32 as u32));
										v391 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v357, v388), 1);
										v392 = cne_r(v391, splat(0u32 as u32));
										v393 = v392;
										v394 = and_r(v357, v393);
										v395 = any(&v394);
										if v395 {
											v398 = v146.wrapping_add(384u64);
											v401 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v229), splat(2u32 as u32)));
											v403 = add64(splat64(v398 as u64), cat_w(v401, R([vdupq_n_u32(0); 1])));
											v404 = i8991ce3ddc2df8f9(cx, fp.wrapping_add(33792), v394, v77, v131, v140, v181, v143, v117);
											{ let mut b = bits(&v394); if b != 0 { let _ix = words1(v401); let _ab: u64 = 0u64.wrapping_add((v398 as u64)); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v404))));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_max((xs[j] as u32), Relaxed); } } }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									v411 = ceq_r(v230, R([vdupq_n_u32(0); 1]));
									v412 = and_r(v357, v411);
									v413 = bic_r(v357, v411);
									v414 = bsl_r(v412, splat(if false { u32::MAX } else { 0 }), v378);
									v415 = any(&v413);
									if v415 {
										'b65: {
											v419 = and_r(v392, splat(if ((v197 != 0u32)) { u32::MAX } else { 0 }));
											v420 = and_r(v413, v419);
											v421 = bic_r(v413, v419);
											v422 = any(&v420);
											if v422 {
												v425 = fla((fp as u64).wrapping_add(28416), 128);
												v426 = ia9f30eff93866158(cx, fp.wrapping_add(33792), v420, splat64(v77 as u64), splat64(v131 as u64), splat64(v134 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v181 as u64), splat64(v143 as u64), v117, v177, v425);
												v427 = i5c41308203f832ce(cx, fp.wrapping_add(33792), v420, splat64(v77 as u64), splat64(v140 as u64), splat64(v181 as u64), v381, v425, v426);
												v429 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v430 = and_r(v420, v429);
												v431 = bic_r(v420, v429);
												v432 = ceq_r(v427, splat(0u32 as u32));
												v433 = bsl_r(v430, v432, v414);
												v434 = any(&v431);
												if v434 {
													'b72: {
														v440 = v432;
														v441 = and_r(v431, v440);
														v442 = bic_r(v431, v440);
														v443 = any(&v441);
														if v443 {
															'b75: {
																v446 = ceq_r(v168, splat(4294967295u32 as u32));
																v447 = v446;
																v448 = bic_r(v441, v447);
																v449 = any(&v448);
																if v449 {
																	v455 = (fp as u64).wrapping_add(33792);
																	core::ptr::copy((v77 as u64) as *const u8, (v455 as u64) as *mut u8, 176);
																	v460 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(2u32 as u32))));
																	v463 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v448, v460), 1);
																	v464 = i7215bd733863bf60(cx, fp.wrapping_add(41472), v448, v455, v146, v229, v426, v463);
																	v466 = bsl_r(v448, ceq_r(v464, splat(4294967295u32 as u32)), v446);
																	v469 = v466;
																	break 'b75;
																} else {
																	v469 = v446;
																	break 'b75;
																}
															}
															v470 = bsl_r(v441, v469, v433);
															v452 = v470;
															break 'b72;
														} else {
															v452 = v433;
															break 'b72;
														}
													}
													v453 = any(&v442);
													if v453 {
														'b81: {
															v473 = ceq_r(and_r(v427, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v474 = v473;
															v475 = and_r(v442, v474);
															v476 = any(&v475);
															if v476 {
																v479 = (fp as u64).wrapping_add(33792);
																core::ptr::copy((v77 as u64) as *const u8, (v479 as u64) as *mut u8, 176);
																v481 = (fp as u64).wrapping_add(39424);
																core::ptr::copy((v181 as u64) as *const u8, (v481 as u64) as *mut u8, 56);
																v483 = (((v481 as u64)) as *const u64).read_unaligned();
																v484 = (fp as u64).wrapping_add(39456);
																v485 = (((v484 as u64)) as *const u32).read_unaligned();
																v486 = add_r(splat(v485 as u32), v381);
																v490 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v483 as u64))) as *const u32, v486.0[r], v475.0[r]) }]);
																v491 = i6c2029adf23c09f0(cx, fp.wrapping_add(41984), v475, v479, v490);
																v493 = sub_r(and_r(v427, splat(268435455u32 as u32)), splat(1u32 as u32));
																v495 = lda_u64_o(add64(v491, splat64(600u64 as u64)), v475);
																v501 = lda_u32_o(add64(v491, add64(v495, mul64(splat64(4u64 as u64), cat_w(v493, R([vdupq_n_u32(0); 1]))))), v475);
																v503 = bsl_r(v475, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v501.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v473);
																v506 = v503;
																break 'b81;
															} else {
																v506 = v473;
																break 'b81;
															}
														}
														v507 = bsl_r(v442, v506, v452);
														v437 = v507;
														break 'b65;
													} else {
														v437 = v452;
														break 'b65;
													}
												} else {
													v437 = v433;
													break 'b65;
												}
											} else {
												v437 = v414;
												break 'b65;
											}
										}
										v438 = any(&v421);
										if v438 {
											'b78: {
												v509 = ceq_r(v168, splat(4294967295u32 as u32));
												v510 = v509;
												v511 = bic_r(v421, v510);
												v512 = any(&v511);
												if v512 {
													v515 = add_r(v177, splat(8u32 as u32));
													v518 = ldg_u32_o((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v511, v515), 1);
													v519 = (fp as u64).wrapping_add(33792);
													core::ptr::copy((v77 as u64) as *const u8, (v519 as u64) as *mut u8, 176);
													v524 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v168), splat(2u32 as u32))));
													v527 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v511, v524), 1);
													v528 = i7215bd733863bf60(cx, fp.wrapping_add(41472), v511, v519, v146, v229, v518, v527);
													v529 = cne_r(v528, splat(4294967295u32 as u32));
													v530 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v206.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
													v531 = and_r(v529, splat(1));
													v534 = bsl_r(v511, ceq_r(v531, and_r(v530, splat(1))), v509);
													v537 = v534;
													break 'b78;
												} else {
													v537 = v509;
													break 'b78;
												}
											}
											v538 = bsl_r(v421, v537, v437);
											v361 = v538;
											break 'b34;
										} else {
											v361 = v437;
											break 'b34;
										}
									} else {
										v361 = v414;
										break 'b34;
									}
								} else {
									v361 = v378;
									break 'b34;
								}
							} else {
								v361 = v352;
								break 'b34;
							}
						}
						v363 = ceq_r(v361, R([vdupq_n_u32(0); 1]));
						v364 = and_r(v161, v363);
						v365 = any(&v364);
						if v365 {
							v540 = (((v147 as u64)) as *const u32).read_unaligned();
							v544 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v540 as u32), v117), splat(3u32 as u32))));
							stg_u32_o((0u64.wrapping_add((v143 as u64))) as *mut u8, v544, 1, v364, splat(1879048191u32 as u32));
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

/// `rr_view`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib69fef84ef757afb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v25: R<1>;
	let mut v52: u32;
	let mut v57: bool;
	let mut v62: u32;
	let mut v59: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v88: u32;
	let mut v90: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: bool;
	let mut v126: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v147: u64;
	let mut v100: u8;
	let mut v101: u32;
	let mut v103: u8;
	let mut v104: u32;
	let mut v106: u8;
	let mut v107: u32;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u8;
	let mut v116: u32;
	let mut v193: u32;
	let mut v194: u32;
	let mut v156: u32;
	let mut v198: u8;
	let mut v199: u32;
	let mut v203: u32;
	let mut v158: u64;
	let mut v229: u32;
	let mut v162: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v221: u64;
	let mut v224: u64;
	let mut v226: u32;
	let mut v237: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v241: u64;
	let mut v246: u32;
	let mut v176: u32;
	let mut v256: u32;
	let mut v180: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v254: u32;
	let mut v150: u32;
	let mut v184: u32;
	let mut v151: u64;
	let mut v188: u32;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: bool;
	let mut v272: bool;
	let mut v275: bool;
	let mut v277: u32;
	let mut v280: u32;
	v25 = k;
	v52 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v52 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v57 = any(&v25);
			if v57 {
				v62 = v52.wrapping_add(1u32);
				if v57 {
					if ((v62 < 35u32)) {
						v52 = v62;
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
			v59 = a2.wrapping_add(136u64);
			if ((a1 > 4294967295u64)) {
				v72 = 4294967295u64;
				break 'b11;
			} else {
				v72 = a1;
				break 'b11;
			}
		}
		(((v59 as u64)) as *mut u32).write_unaligned(((v72 as u32)));
		if ((a1 < 128u64)) {
			return ;
		} else {
			'b48: {
				'b18: {
					v78 = a2.wrapping_add(4u64);
					v80 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					(((v78 as u64)) as *mut u32).write_unaligned(v80);
					(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
					(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
					v86 = a2.wrapping_add(92u64);
					v88 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(v88);
					v90 = a2.wrapping_add(100u64);
					v92 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					(((v90 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(1u32));
					v96 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v96 == 1414548820u32)) {
						v119 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v119 == 927092801u32)) {
							'b22: {
								v124 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
								v125 = (v124 == 1u32);
								v126 = (v125 as u32);
								(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
								v129 = a2.wrapping_add(20u64);
								v131 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								(((v129 as u64)) as *mut u32).write_unaligned(v131);
								v133 = a2.wrapping_add(24u64);
								v135 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v135);
								v137 = a2.wrapping_add(28u64);
								v139 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
								(((v137 as u64)) as *mut u32).write_unaligned(v139);
								(((a2.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v126);
								v143 = a2.wrapping_add(36u64);
								v145 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
								(((v143 as u64)) as *mut u32).write_unaligned(v145);
								v147 = a2.wrapping_add(40u64);
								if v125 {
									v156 = 12u32;
									break 'b22;
								} else {
									v156 = 15u32;
									break 'b22;
								}
							}
							'b30: {
								(((v147 as u64)) as *mut u32).write_unaligned(v156);
								v158 = a2.wrapping_add(44u64);
								if v125 {
									v162 = 2863311531u32;
									break 'b30;
								} else {
									v162 = 2290649225u32;
									break 'b30;
								}
							}
							'b38: {
								(((v158 as u64)) as *mut u32).write_unaligned(v162);
								v164 = a2.wrapping_add(96u64);
								v166 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								(((v164 as u64)) as *mut u32).write_unaligned(v166);
								v169 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v170 = (((v129 as u64)) as *const u32).read_unaligned();
								if ((v170 > v169)) {
									break 'b38;
								} else {
									v176 = (((v133 as u64)) as *const u32).read_unaligned();
									if ((v176 > v169)) {
										break 'b38;
									} else {
										v180 = (((v137 as u64)) as *const u32).read_unaligned();
										if ((v180 > v169)) {
											break 'b38;
										} else {
											v184 = (((v143 as u64)) as *const u32).read_unaligned();
											if ((v184 > v169)) {
												break 'b38;
											} else {
												v188 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v188 > v169)) {
													break 'b38;
												} else {
													v150 = v169;
													break 'b48;
												}
											}
										}
									}
								}
							}
							(((v78 as u64)) as *mut u32).write_unaligned(0u32);
							return ;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v100 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
				v101 = (v100 as u32);
				v103 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
				v104 = (v103 as u32);
				v106 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
				v107 = (v106 as u32);
				v109 = (v101 | v104.wrapping_shl(4u32 as u32));
				v111 = (v109 | v107.wrapping_shl(8u32 as u32));
				v113 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
				v116 = (v111 | (((v113 as u32)).wrapping_shl(12u32 as u32)));
				(v193, v194) = (0u32, v116);
				'l21: loop {
					'b29: {
						v198 = (((a0.wrapping_add(((32u32.wrapping_add(v193) as u64))) as u64)) as *const u8).read_unaligned();
						v199 = (v198 as u32);
						v203 = (v194 | v199.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v193)) as u32));
						if v57 {
							v229 = v193.wrapping_add(1u32);
							if v57 {
								if ((v229 < 4u32)) {
									(v193, v194) = (v229, v203);
									continue 'l21;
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
					(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
					(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v203);
					v209 = a2.wrapping_add(20u64);
					v211 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					(((v209 as u64)) as *mut u32).write_unaligned(v211);
					(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
					v215 = a2.wrapping_add(28u64);
					v216 = 1u32.wrapping_add(v101);
					(((v215 as u64)) as *mut u32).write_unaligned(v216);
					v218 = a2.wrapping_add(32u64);
					v219 = v216.wrapping_add(v104);
					(((v218 as u64)) as *mut u32).write_unaligned(v219);
					v221 = a2.wrapping_add(36u64);
					(((v221 as u64)) as *mut u32).write_unaligned(v219.wrapping_add(v107));
					v224 = a2.wrapping_add(40u64);
					v226 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v224 as u64)) as *mut u32).write_unaligned(v226);
					v237 = 0u32;
					'l33: loop {
						'b43: {
							v241 = a2.wrapping_add((((11u32.wrapping_add(v237) as u64)).wrapping_mul(4u64)));
							v246 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v237)) as u64))) as u64)) as *const u32).read_unaligned();
							(((v241 as u64)) as *mut u32).write_unaligned(v246);
							if v57 {
								v256 = v237.wrapping_add(1u32);
								if v57 {
									if ((v256 < 8u32)) {
										v237 = v256;
										continue 'l33;
									} else {
										break 'b43;
									}
								} else {
									break 'b43;
								}
							} else {
								break 'b43;
							}
						}
						v249 = a2.wrapping_add(96u64);
						v251 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
						(((v249 as u64)) as *mut u32).write_unaligned(v251);
						v254 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
						v150 = v254;
						break 'b48;
					}
				}
			}
			v151 = (v150 as u64);
			if ((v151 > a1)) {
				(((v78 as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				'b57: {
					v266 = v151.wrapping_add(7u64);
					v268 = (v266 & ((!7u64)));
					v269 = a2.wrapping_add(120u64);
					v270 = (a1 > v151);
					if v270 {
						v272 = (v268 <= 4294967295u64);
						v275 = v272;
						break 'b57;
					} else {
						v275 = v270;
						break 'b57;
					}
				}
				'b60: {
					if v275 {
						v277 = (v268 as u32);
						v280 = v277;
						break 'b60;
					} else {
						v280 = 0u32;
						break 'b60;
					}
				}
				(((v269 as u64)) as *mut u32).write_unaligned(v280);
				return ;
			}
		}
	}
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib6d9fb77d8289c42(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 384);
			v19 = (fp as u64).wrapping_add(40704);
			v20 = (fp as u64).wrapping_add(52992);
			id0afc91fcb6081b4(cx, fp.wrapping_add(77824), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(96256);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 384);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 384);
			v25 = (fp as u64).wrapping_add(41008);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(40984);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(40968);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(40976);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 384);
			v35 = (fp as u64).wrapping_add(20480);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 384), [(v35 as u64); 8], &v1, 384);
			v38 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(33792), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v49, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v54 = eq64(v53, splat64(a3 as u64));
							v55 = v54;
							v56 = and_r(v49, v55);
							v57 = any(&v56);
							if v57 {
								v60 = i961ab401b74f7098(cx, fp.wrapping_add(33792), v56, a0, splat(v14 as u32), v43, splat(3u32 as u32));
								v62 = bsl_r(v56, eq64(v60, splat64(a4 as u64)), v54);
								v65 = v62;
								break 'b11;
							} else {
								v65 = v54;
								break 'b11;
							}
						}
						v66 = v65;
						v67 = and_r(v49, v66);
						v69 = bsl_r(v67, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v71 = i0b1bc66fcea5ab1c(cx, fp.wrapping_add(33792), v49, v18);
							(v42, v43, v44) = (v49, v71, v69);
							continue 'l4;
						} else {
							v40 = v69;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib72369798963d5cb(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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

/// `rel_create`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib727f439b5ad32fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: R<2>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v38: R<1>;
	let mut v71: u32;
	let mut v61: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v93: R<1>;
	'b5: {
		v2 = k;
		v95 = fla((fp as u64).wrapping_add(0), 4);
		v96 = (fp as u64).wrapping_add(0);
		v98 = add64(v95, splat64(a3.wrapping_sub(v96) as u64));
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i9454ca8058c30ca2(cx, fp.wrapping_add(3584), v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				if v31 {
					if ((0u32 < v25)) {
						v37 = 0u32;
						'l9: loop {
							v38 = add_r(v26, splat(v37 as u32));
							{ let i = words1(v38); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v61 = v37.wrapping_add(8u32);
								if v31 {
									if ((v61 < v25)) {
										v37 = v61;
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
				v43 = add_r(v26, splat(0u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v30, splat(a4 as u32));
				v47 = add_r(v26, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v47, 1, v30, splat(4294967295u32 as u32));
				v53 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v54 = (a5 == 4294967295u32);
				if v54 {
					v71 = 0u32;
					break 'b14;
				} else {
					v71 = a5;
					break 'b14;
				}
			}
			'b21: {
				stg_u16_o((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)) as *mut u8, v26, 1, v30, splat(((v71 as u16)) as u32));
				v74 = add_r(v26, splat(32u32 as u32));
				v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
				if v54 {
					v80 = 0u32;
					break 'b21;
				} else {
					v80 = 1u32;
					break 'b21;
				}
			}
			stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v74, 1, v30, splat(v80 as u32));
			v82 = add_r(v26, splat(40u32 as u32));
			v83 = add_r(v26, splat(256u32 as u32));
			v84 = i14d65dbcb1d62759(cx, fp.wrapping_add(3584), v30, a6);
			i5a61633b28f796b3(cx, fp.wrapping_add(3584), v30, a0, v82, v83, a3, a4, v84);
			v86 = (fp as u64).wrapping_add(2560);
			core::ptr::write_bytes((v86 as u64) as *mut u8, 0, 4);
			(((v86 as u64)) as *mut u32).write_unaligned(4u32);
			v89 = add_r(v26, splat(72u32 as u32));
			i460f3afd682a129f(cx, fp.wrapping_add(3584), v30, a0, v89, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v86, 1u32, 6u32);
			v93 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v35 = v93;
			break 'b5;
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `enc_for_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib736d01b88de2652(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	'b5: {
		v1 = k;
		v7 = (fp as u64).wrapping_add(3072);
		v8 = (fp as u64).wrapping_add(11008);
		i85df6a295651c561(cx, fp.wrapping_add(25600), v1, a0, 32u32);
		v10 = (fp as u64).wrapping_add(40960);
		core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 248);
		core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 248);
		v13 = ie779435d4b3fa457(cx, fp.wrapping_add(25600), v1, v7);
		if ((v13 >= 2u64)) {
			if ((((a1 as u64)) <= v13)) {
				v20 = (fp as u64).wrapping_add(19200);
				v21 = (fp as u64).wrapping_add(21248);
				id8a733624165537e(cx, fp.wrapping_add(25600), v1, v7, a1);
				v23 = (fp as u64).wrapping_add(38912);
				core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
				core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
				v27 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v27 == 5u32)) {
					v38 = (fp as u64).wrapping_add(23552);
					core::ptr::copy((v20 as u64) as *const u8, (v38 as u64) as *mut u8, 64);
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
	v31 = (fp as u64).wrapping_add(19200);
	id586348c5f4f7791(cx, fp.wrapping_add(25600), v1, v7);
	v33 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
	v35 = (fp as u64).wrapping_add(23552);
	core::ptr::copy((v31 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
	return ;
}

/// `clif_f16_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib747859f5e1df745(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i42db366b79d51b14(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = id3d0d5482e6bbcc4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74a4f64dae5d014(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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

/// `wv_px_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib74c06506007cd98(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(552u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(556u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(564u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib758c083f136cce5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(520u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(39680), 288);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							id8154d3f9160046a(cx, fp.wrapping_add(58368), v82, a0, a1, a4, a6, a7, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v123 = fla((fp as u64).wrapping_add(77824), 288);
							cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(77824), &v82, 288);
							break 'b9;
						} else {
							i852177f66d222ca2(cx, fp.wrapping_add(58368), v82, v90, v94, v99, v104, a7, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
							v127 = fla((fp as u64).wrapping_add(77824), 288);
							cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(77824), &v82, 288);
							break 'b9;
						}
					}
					v130 = fla((fp as u64).wrapping_add(49152), 288);
					cpyb((fp as u64).wrapping_add(49152), (fp as u64).wrapping_add(39680), &v82, 288);
					v132 = fla((fp as u64).wrapping_add(9472), 288);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(49152), &v82, 288);
					v138 = i71ea807490fb4d31(cx, fp.wrapping_add(31232), v82, v132, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
					(v117, v118) = (v82, v138);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v140 = lda_u32(v60, v119);
					v147 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v140, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
					v148 = fla((fp as u64).wrapping_add(18944), 184);
					v150 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v151 = fla((fp as u64).wrapping_add(24832), 184);
					v152 = (l64(a0)[first(&v119) & 7] as u64);
					v154 = eq64(a0, splat64(v152 as u64));
					v155 = bic_r(v119, v154);
					v156 = (l64(a2)[first(&v119) & 7] as u64);
					v158 = eq64(a2, splat64(v156 as u64));
					v159 = bic_r(v119, v158);
					v160 = orr_r(v155, v159);
					v161 = (l64(a3)[first(&v119) & 7] as u64);
					v163 = eq64(a3, splat64(v161 as u64));
					v164 = bic_r(v119, v163);
					v165 = orr_r(v160, v164);
					v166 = (l64(v150)[first(&v119) & 7] as u64);
					v168 = eq64(v150, splat64(v166 as u64));
					v169 = bic_r(v119, v168);
					v170 = orr_r(v165, v169);
					v171 = any(&v170);
					if v171 {
						i6b22a516bf9b7e45(cx, fp.wrapping_add(31232), v119, a0, a2, v147, a3, v150);
						v175 = fla((fp as u64).wrapping_add(49664), 184);
						cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(49664), &v119, 184);
						break 'b14;
					} else {
						i9c11aabc50359357(cx, fp.wrapping_add(31232), v119, v152, v156, v147, v161, v166);
						v179 = fla((fp as u64).wrapping_add(49664), 184);
						cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(49664), &v119, 184);
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24832), &v119, 184);
				v189 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v147), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
				v190 = v189;
				v195 = i1d6951db0ef138df(cx, fp.wrapping_add(31232), v119, a1, v148, v190, a6, a7, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
				v196 = bsl_w(v119, v195, v118);
				v87 = v196;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = iaa0c63c7d64ae367(cx, fp.wrapping_add(0), v2, v24, v28, v33, v38, v43, v48, v53, a7, a8, a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib78a2bd22e0711f6(cx: Cx) {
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
	id850330526ad376a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_head_agg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib798bd5e5b5af700(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v11 = lda_u32(add64(a1, splat64(28u64 as u64)), v0);
		v13 = ceq_r(v11, splat(2u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
			v23 = lda_u32_o(add64(a0, cat_w(add_r(v19, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			v24 = R([{ let r = 0usize; vshlq_u32(v23.0[r], vdupq_n_s32((((25u32 as u32) % 32) as i32))) }]);
			v27 = v24;
			break 'b3;
		} else {
			v27 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v15, splat(0u32 as u32), v27);
}

/// `uglycl_op`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib7be6f6affccec88(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `po_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib809b778c2ef8b3e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: i64;
	let mut v25: i64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: i64;
	let mut v32: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v38: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v90: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v48: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v96: u64;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v85: u32;
	let mut v116: R<1>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v128: bool;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v157: u32;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v21 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v25 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v27 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		if ((v21 != 0u32)) {
			v31 = ((-1i64 as i32) as i64);
			v32 = ib6d9fb77d8289c42(cx, fp.wrapping_add(13312), v4, a0, v23, v25, v31, v31);
			(v40, v41, v42, v43) = (v4, 0u32, splat(if v17 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v44 = any(&v40);
					if v44 {
						v51 = clt_r(splat(v41 as u32), v32);
						v52 = and_r(v40, v51);
						v53 = any(&v52);
						if v53 {
							'b20: {
								v57 = i438419026920066c(cx, fp.wrapping_add(13312), v52, a0, v23, v25, v31, v31, ((v41 as i64)));
								v58 = cne_r(v57, splat(4294967295u32 as u32));
								v59 = v58;
								v60 = and_r(v52, v59);
								v61 = any(&v60);
								if v61 {
									v64 = cat_w(v57, R([vdupq_n_u32(0); 1]));
									v65 = fla((fp as u64).wrapping_add(12288), 8);
									v66 = i22bbcab8845abb8b(cx, fp.wrapping_add(13312), v60, splat64(a0 as u64), splat64(v23 as u64), v64, v65);
									v68 = bsl_r(v60, ceq_r(v66, splat(1u32 as u32)), v58);
									v71 = v68;
									break 'b20;
								} else {
									v71 = v58;
									break 'b20;
								}
							}
							v72 = v71;
							v73 = and_r(v52, v72);
							v74 = fla((fp as u64).wrapping_add(12288), 8);
							v75 = ld64n((fp as u64).wrapping_add(12288) as u64);
							v78 = and_r(v71, eq64(v75, a2));
							v79 = and_r(v52, v78);
							v80 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), v42);
							v81 = orr_r(v43, v79);
							v82 = bic_r(v52, v81);
							v83 = any(&v82);
							if v83 {
								v85 = v41.wrapping_add(1u32);
								(v40, v41, v42, v43) = (v82, v85, v80, v81);
								continue 'l3;
							} else {
								(v46, v47) = (v81, v80);
								break 'b11;
							}
						} else {
							(v46, v47) = (v43, v42);
							break 'b11;
						}
					} else {
						(v46, v47) = (v43, v42);
						break 'b11;
					}
				}
				v48 = bic_r(v4, v46);
				(v35, v36, v37) = (v48, v46, v47);
				break 'b4;
			}
		} else {
			(v35, v36, v37) = (v4, v14, splat(if v17 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b14: {
		v38 = any(&v35);
		if v38 {
			'b19: {
				if v38 {
					if ((0u32 < v27)) {
						(v92, v93, v94, v95) = (v35, 0u32, v36, v37);
						'l21: loop {
							'b27: {
								v96 = (v93 as u64);
								v100 = eq64(and_r(shr64(a3, (v96 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
								v101 = and_r(v92, v100);
								v102 = bic_r(v92, v101);
								v103 = bic_r(v102, v94);
								v104 = any(&v103);
								if v104 {
									v116 = i5f7d302ab302023b(cx, fp.wrapping_add(13312), v103, a0, a1, v93);
									(v124, v125, v126, v127) = (v103, 0u32, v95, v94);
									'l26: loop {
										v128 = any(&v124);
										if v128 {
											v131 = clt_r(splat(v125 as u32), v116);
											v132 = and_r(v124, v131);
											v133 = any(&v132);
											if v133 {
												v136 = fla((fp as u64).wrapping_add(12288), 8);
												v137 = a1.wrapping_add(72u64);
												v138 = i81dfbfaba41ecd97(cx, fp.wrapping_add(25600), v132, a0, v28, v137, v93);
												v139 = i1bbab52e60e51dd6(cx, fp.wrapping_add(25600), v132, splat64(a0 as u64), splat64(v28 as u64), splat64(v137 as u64), v138, splat(v125 as u32), v136);
												v140 = ceq_r(v139, splat(1u32 as u32));
												v141 = v140;
												v142 = and_r(v132, v141);
												v143 = ld64n((fp as u64).wrapping_add(12288) as u64);
												v146 = and_r(v140, eq64(v143, a2));
												v147 = and_r(v132, v146);
												v148 = bsl_r(v147, splat(if true { u32::MAX } else { 0 }), v126);
												v149 = orr_r(v127, v147);
												v150 = bic_r(v132, v149);
												v151 = any(&v150);
												if v151 {
													v154 = v125.wrapping_add(1u32);
													(v124, v125, v126, v127) = (v150, v154, v148, v149);
													continue 'l26;
												} else {
													(v119, v120) = (v149, v148);
													break 'b27;
												}
											} else {
												(v119, v120) = (v127, v126);
												break 'b27;
											}
										} else {
											(v119, v120) = (v127, v126);
											break 'b27;
										}
									}
								} else {
									(v119, v120) = (v94, v95);
									break 'b27;
								}
							}
							v121 = bic_r(v92, v119);
							v122 = any(&v121);
							if v122 {
								v157 = v93.wrapping_add(1u32);
								if v122 {
									if ((v157 < v27)) {
										(v92, v93, v94, v95) = (v121, v157, v119, v120);
										continue 'l21;
									} else {
										(v106, v107) = (v119, v120);
										break 'b19;
									}
								} else {
									(v106, v107) = (v119, v120);
									break 'b19;
								}
							} else {
								(v106, v107) = (v119, v120);
								break 'b19;
							}
						}
					} else {
						(v106, v107) = (v36, v37);
						break 'b19;
					}
				} else {
					(v106, v107) = (v36, v37);
					break 'b19;
				}
			}
			v108 = bic_r(v35, v106);
			v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v107);
			v90 = v109;
			break 'b14;
		} else {
			v90 = v37;
			break 'b14;
		}
	}
	return v90;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib813dce59240eaa8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(38912), v5);
	v54 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v5, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v5, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = fla((fp as u64).wrapping_add(26880), 216);
				id2a2c330a1b58875(cx, fp.wrapping_add(38912), v100, v51, v65, v68, true);
				v106 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v100, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v100, 216);
				v110 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v65.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				id73a473afb4cb312(cx, fp.wrapping_add(38912), v100, v113, v110);
				v116 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v100, 64);
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v123 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v124 = (((v111 as u64)) as *const u32).read_unaligned();
				v125 = i3da52405010071fc(cx, fp.wrapping_add(38912), v100, v51, v124);
				v126 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v100) as u64 * 64)) as *const u32).read_unaligned();
				i17f343b4ca169609(cx, fp.wrapping_add(38912), v100, v103, v119, 12u32, v119, v126, v123, v110, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib82b604b4e70d649(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v247: u64;
	let mut v249: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v253: R<1>;
	let mut v254: u64;
	let mut v255: bool;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v256: u64;
	let mut v257: i64;
	let mut v258: u64;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v330: u32;
	let mut v190: u64;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v331: u64;
	let mut v297: bool;
	let mut v337: u32;
	let mut v345: u64;
	let mut v346: u64;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v349: u64;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v200: R<1>;
	let mut v227: R<1>;
	let mut v228: u64;
	let mut v229: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u64;
	let mut v216: u64;
	let mut v219: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v283: u64;
	let mut v233: u64;
	let mut v305: u64;
	let mut v359: R<1>;
	let mut v379: R<1>;
	let mut v380: u64;
	let mut v381: bool;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = false;
		v39 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
			v54 = (v53 as u32);
			icea522d4621e4407(cx, fp.wrapping_add(4608), v11, a0);
			v56 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = ifd717be49adcad80(cx, fp.wrapping_add(4608), v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v92 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
															if ((v186 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v190 >= 4096u64.wrapping_sub(v187))) {
															break 'b93;
														} else {
															v211 = v187.wrapping_add(v190);
															v212 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
															v213 = a0.wrapping_add(2384u64);
															v216 = v213.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
															(((v216 as u64)) as *mut u32).write_unaligned(((v212 as u32)));
															v219 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v219.wrapping_add(1u64));
															v222 = v212.wrapping_mul(v212);
															v223 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v223.wrapping_add(v222));
															(v227, v228, v229) = (v188, v211, v189);
															break 'b105;
														}
													}
													v200 = orr_r(v188, v11);
													(v227, v228, v229) = (v200, v187, false);
													break 'b105;
												}
												v230 = bic_r(v11, v227);
												v231 = any(&v230);
												if v231 {
													v233 = v186.wrapping_add(1u64);
													if v231 {
														if ((v233 < v92)) {
															(v186, v187, v188, v189) = (v233, v228, v227, v229);
															continue 'l58;
														} else {
															(v193, v194) = (v227, v229);
															break 'b59;
														}
													} else {
														(v193, v194) = (v227, v229);
														break 'b59;
													}
												} else {
													(v193, v194) = (v227, v229);
													break 'b59;
												}
											}
										} else {
											(v193, v194) = (v18, v36);
											break 'b59;
										}
									}
									v195 = bic_r(v11, v193);
									v196 = any(&v195);
									if v196 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v195, v194);
										break 'b27;
									} else {
										(v111, v112) = (v195, v194);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v247 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v247 as u64) as *mut u8, 24);
											v249 = (0u64 < v92);
											if v249 {
												(v253, v254, v255) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v256 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
														v257 = (v256 as i64);
														v258 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
														v259 = (v257 >= (0i64 as i64));
														if v259 {
															v269 = (((v257 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v253, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v253, v255);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v254.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v253, v254, v255) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															i04c34db089ef8fd6(cx, fp.wrapping_add(4608), v263, a0);
															if v264 {
																if v249 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v263, v247);
																		v307 = (v306 as i64);
																		v308 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v263, v247);
																		i40a2cc387650efb4(cx, fp.wrapping_add(4608), v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v330 = 0u32;
													'l64: loop {
														v331 = a0.wrapping_add(51536u64);
														(((v331.wrapping_add((((v330 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v337 = v330.wrapping_add(1u32);
															if v67 {
																if ((v337 < 8192u32)) {
																	v330 = v337;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v345, v346, v347, v348) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v349 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
																	if ((v345 > 0u64)) {
																		if ((v349 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v349 >= 8192u64.wrapping_sub(v346))) {
																	break 'b119;
																} else {
																	v370 = v346.wrapping_add(v349);
																	v371 = a0.wrapping_add(51536u64);
																	v374 = v371.wrapping_add((((v370 as u64)).wrapping_mul(4u64)));
																	v375 = ib553a954b8d9f8c5(cx, fp.wrapping_add(4608), v11, v39);
																	(((v374 as u64)) as *mut u32).write_unaligned(((v375 as u32)));
																	(v379, v380, v381) = (v347, v370, v348);
																	break 'b127;
																}
															}
															v359 = orr_r(v347, v11);
															(v379, v380, v381) = (v359, v346, false);
															break 'b127;
														}
														v382 = bic_r(v11, v379);
														v383 = any(&v382);
														if v383 {
															v385 = v345.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v345, v346, v347, v348) = (v385, v380, v379, v381);
																	continue 'l91;
																} else {
																	(v352, v353) = (v379, v381);
																	break 'b92;
																}
															} else {
																(v352, v353) = (v379, v381);
																break 'b92;
															}
														} else {
															(v352, v353) = (v379, v381);
															break 'b92;
														}
													}
												} else {
													(v352, v353) = (v18, v36);
													break 'b92;
												}
											}
											v354 = bic_r(v11, v352);
											v355 = any(&v354);
											if v355 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v354, v353);
												break 'b27;
											} else {
												(v111, v112) = (v354, v353);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `ch_list_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib831c29f126a112d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v41: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 == 0u32)) {
			v23 = 0u32;
			break 'b3;
		} else {
			if ((v17 == 2u32)) {
				v23 = 3u32;
				break 'b3;
			} else {
				if ((v17 == 3u32)) {
					v23 = 4u32;
					break 'b3;
				} else {
					if ((v17 == 4u32)) {
						v23 = 5u32;
						break 'b3;
					} else {
						if ((v17 == 5u32)) {
							v23 = 6u32;
							break 'b3;
						} else {
							if ((v17 == 6u32)) {
								v23 = 7u32;
								break 'b3;
							} else {
								v41 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 == 4294967295u32)) {
									v23 = 1u32;
									break 'b3;
								} else {
									v23 = 2u32;
									break 'b3;
								}
							}
						}
					}
				}
			}
		}
	}
	return v23;
}

