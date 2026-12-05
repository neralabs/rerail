//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc12c112ec3cb35f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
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
	let mut v105: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v133: R<1>;
	let mut v129: u32;
	let mut v131: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v155: u32;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: u32;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v215: u64;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v299: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v446: u32;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: u64;
	let mut v459: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v312: u32;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v358: R<1>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v366: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v477: u32;
	let mut v478: u64;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v489: R<1>;
	let mut v495: R<1>;
	let mut v501: R<1>;
	let mut v507: R<1>;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: bool;
	let mut v515: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v338: R<2>;
	let mut v339: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v519: R<1>;
	let mut v522: R<1>;
	let mut v525: R<1>;
	let mut v528: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<1>;
	let mut v544: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v390: u32;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v372: R<2>;
	let mut v377: R<2>;
	let mut v378: i32;
	let mut v382: R<1>;
	let mut v407: bool;
	let mut v403: R<1>;
	let mut v549: R<1>;
	let mut v551: R<2>;
	let mut v556: R<1>;
	let mut v562: R<1>;
	let mut v579: R<1>;
	let mut v583: R<1>;
	let mut v584: R<2>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v398: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v567: u32;
	let mut v568: u64;
	let mut v569: R<2>;
	let mut v571: R<1>;
	let mut v589: bool;
	let mut v427: u32;
	let mut v428: R<2>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v409: R<1>;
	let mut v412: R<2>;
	let mut v577: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v435: R<1>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v609: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v631: R<1>;
	let mut v633: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v646: u64;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v660: bool;
	let mut v662: u32;
	let mut v663: u64;
	let mut v664: u32;
	let mut v665: u64;
	let mut v667: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v87 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v73) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v75) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v105 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v110 = (((v101.wrapping_add((((0u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v105, splat(v110 as u32));
			v112 = v111;
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				'b8: {
					v117 = (((v102.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v118 = (v117 != 0u32);
					if v118 {
						v133 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v129 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v131 = bsl_r(v113, splat(if ((v129 != 0u32)) { u32::MAX } else { 0 }), splat(if v118 { u32::MAX } else { 0 }));
						v133 = v131;
						break 'b8;
					}
				}
				v134 = bsl_r(v113, v133, v111);
				v121 = v134;
				break 'b7;
			} else {
				v121 = v111;
				break 'b7;
			}
		}
		v122 = v121;
		v123 = and_r(v13, v122);
		v124 = bic_r(v13, v123);
		v125 = any(&v124);
		if v125 {
			v137 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v137);
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v140);
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v143);
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v146);
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v149);
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, v152);
			v154 = v150.wrapping_add(324u64);
			v155 = (((v154 as u64)) as *const u32).read_unaligned();
			v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v155 as u32), v105), splat(3u32 as u32))));
			v162 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v124, v159), 1);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = ideb6db68989383e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = if833a8fff13ccf5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b19: {
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v199, v172);
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = (cx.fp as u64).wrapping_add(23552);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = (cx.fp as u64).wrapping_add(25088);
						i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
						v215 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v215 as u64) as *const u8, (v213 as u64) as *mut u8, 48);
						core::ptr::copy((v213 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
						v219 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v221 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(add_r(splat(v221 as u32), mul_r(splat(128u32 as u32), v219)), splat(8u32 as u32));
						v227 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v224), 1);
						v228 = cne_r(v227, splat(0u32 as u32));
						v229 = ia2a3600b5cd87b57(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v147, v150, v105, v172);
						v231 = cne_r(v229, splat(4294967295u32 as u32));
						v232 = and_r(v188, v231);
						v233 = any(&v232);
						if v233 {
							v236 = i52eaa53d15885c79(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v232, v77, v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v238 = ceq_r(v236, splat(4294967295u32 as u32));
							v239 = and_r(v232, v238);
							v240 = orr_r(v187, v239);
							v241 = bic_r(v232, v240);
							v242 = any(&v241);
							if v242 {
								'b25: {
									v249 = mul_r(splat(4u32 as u32), v236);
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
									v255 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v252), 1);
									v256 = cat_w(v255, R([vdupq_n_u32(0); 1]));
									v259 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(1u32 as u32))));
									v262 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v259), 1);
									v265 = add64(v256, sx64(v262));
									v266 = cne_r(v201, splat(268435455u32 as u32));
									v269 = and_r(v266, cne_r(v201, splat(268435454u32 as u32)));
									v270 = and_r(v241, v269);
									v271 = any(&v270);
									if v271 {
										v274 = add_r(splat(5u32 as u32), v176);
										v278 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v270, v274), 4);
										v279 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v270, v77, v278);
										(v297, v298) = (v270, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v299 = any(&v297);
												if v299 {
													v307 = clt_r(v298, v205);
													v308 = and_r(v297, v307);
													v309 = any(&v308);
													if v309 {
														v312 = (words1(v298)[first(&v308) & 15] as u32);
														v313 = i9e6c140a34c2e682(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v77, v138, v141, v144, v147, v206, v150, v105, v200, v312);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v279, v201, v298, v313);
														v315 = bic_r(v308, v240);
														v316 = any(&v315);
														if v316 {
															v320 = bsl_r(v315, add_r(v298, splat(1u32 as u32)), v298);
															(v297, v298) = (v315, v320);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v301 = bic_r(v270, v240);
												v302 = v228;
												v303 = and_r(v301, v302);
												v304 = any(&v303);
												if v304 {
													v323 = idf34e414477e8ce4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v77, v138, v147, v206, v150, v105);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v279, v201, v205, v323);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v328 = eq64(v256, splat64((0i64 as i64) as u64));
											v329 = bic_r(v301, v328);
											v331 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v333 = lda_u64(add64(v279, splat64(600u64 as u64)), v301);
											v338 = add64(v279, add64(v333, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v339 = v331;
											sta_u32(v338, v301, v339);
											ib4779822e3cac62d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v301, v279, v201, v339);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v284 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
								v287 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v241, v284), 1);
								v288 = eq64(v256, v265);
								v291 = orr_r(v288, ceq_r(v287, splat(268435455u32 as u32)));
								v292 = and_r(v241, v291);
								v293 = orr_r(v240, v292);
								v294 = bic_r(v241, v293);
								v295 = any(&v294);
								if v295 {
									'b45: {
										v343 = i9ee9949d1c85ce47(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, v138, v147, v150, v105, v172);
										v344 = add_r(splat(5u32 as u32), v343);
										v348 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v294, v344), 4);
										v349 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v294, v77, v348);
										v351 = lt64s(splat64((0i64 as i64) as u64), v256);
										v352 = and_r(v294, v351);
										v353 = any(&v352);
										if v353 {
											(v364, v365) = (v352, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v366 = any(&v364);
													if v366 {
														v385 = clt_r(v365, v205);
														v386 = and_r(v364, v385);
														v387 = any(&v386);
														if v387 {
															v390 = (words1(v365)[first(&v386) & 15] as u32);
															v391 = i9e6c140a34c2e682(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v77, v138, v141, v144, v147, v206, v150, v105, v200, v390);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v386, v349, v287, v365, v391);
															v393 = bic_r(v386, v293);
															v394 = any(&v393);
															if v394 {
																v398 = bsl_r(v393, add_r(v365, splat(1u32 as u32)), v365);
																(v364, v365) = (v393, v398);
																continue 'l44;
															} else {
																break 'b58;
															}
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												}
												v368 = bic_r(v352, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v368, v349, v287, v205, v256);
												v370 = ((-1i64 as i32) as u32);
												v372 = lda_u64(add64(v349, splat64(600u64 as u64)), v368);
												v377 = add64(v349, add64(v372, cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))));
												v378 = (v370 as i32);
												sta_u32(v377, v368, splat(v378 as u32));
												ib4779822e3cac62d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v368, v349, v287, splat(v378 as u32));
												v382 = bsl_r(v368, add_r(v287, splat(1u32 as u32)), v287);
												v358 = v382;
												break 'b45;
											}
										} else {
											v358 = v287;
											break 'b45;
										}
									}
									'b60: {
										v360 = lt64s(splat64((0i64 as i64) as u64), v265);
										v361 = and_r(v294, v360);
										v362 = any(&v361);
										if v362 {
											(v405, v406) = (v361, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v407 = any(&v405);
													if v407 {
														v422 = clt_r(v406, v205);
														v423 = and_r(v405, v422);
														v424 = any(&v423);
														if v424 {
															v427 = (words1(v406)[first(&v423) & 15] as u32);
															v428 = i9e6c140a34c2e682(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v77, v138, v141, v144, v147, v206, v150, v105, v200, v427);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v349, v358, v406, v428);
															v430 = bic_r(v423, v293);
															v431 = any(&v430);
															if v431 {
																v435 = bsl_r(v430, add_r(v406, splat(1u32 as u32)), v406);
																(v405, v406) = (v430, v435);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v409 = bic_r(v361, v293);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v409, v349, v358, v205, v265);
												v412 = lda_u64(add64(v349, splat64(600u64 as u64)), v409);
												sta_u32(add64(v349, add64(v412, cat_w(mul_r(splat(4u32 as u32), v358), R([vdupq_n_u32(0); 1])))), v409, splat((1i64 as i32) as u32));
												ib4779822e3cac62d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v409, v349, v358, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v403 = orr_r(v293, v294);
									v245 = v403;
									break 'b19;
								} else {
									v245 = v293;
									break 'b19;
								}
							} else {
								v245 = v240;
								break 'b19;
							}
						} else {
							v245 = v187;
							break 'b19;
						}
					}
					v246 = bic_r(v188, v245);
					v247 = any(&v246);
					if v247 {
						v439 = ceq_r(v201, splat(268435455u32 as u32));
						v440 = and_r(v246, v439);
						v441 = orr_r(v245, v440);
						v442 = bic_r(v246, v441);
						v443 = any(&v442);
						if v443 {
							'b39: {
								v446 = (((v154 as u64)) as *const u32).read_unaligned();
								v450 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v446 as u32), v105), splat(2u32 as u32))));
								v453 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v442, v450), 1);
								v455 = v453;
								v456 = v228;
								v457 = and_r(v442, v456);
								v458 = (cx.fp as u64).wrapping_add(23584);
								v459 = (((base_on(&v457, (v458 as u64)) as u64)) as *const u32).read_unaligned();
								v461 = and_r(v228, splat(if ((v459 != 0u32)) { u32::MAX } else { 0 }));
								v462 = v461;
								v463 = and_r(v442, v462);
								v464 = any(&v463);
								if v464 {
									v467 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v468 = i3952f206b9260d96(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v463, v77, v138, v141, v144, v147, v206, v150, v105, v200, v467);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v471 = v455;
								v473 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v474 = and_r(v442, v473);
								v475 = any(&v474);
								if v475 {
									'b61: {
										v477 = (((v207 as u64)) as *const u32).read_unaligned();
										v478 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, v77, v477);
										v479 = i67a1a9d963005359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v474, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
										v480 = mul_r(splat(8u32 as u32), v201);
										v483 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(0u32 as u32))));
										{ let i = words1(v483); stj_u32(v474, v175, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v489 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(1u32 as u32))));
										{ let i = words1(v489); stj_u32(v474, v479, |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v495 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(2u32 as u32))));
										{ let i = words1(v495); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v501 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(3u32 as u32))));
										{ let i = words1(v501); stj_u32(v474, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v507 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(4u32 as u32))));
										v509 = add64(splat64(v478 as u64), cat_w(v507, R([vdupq_n_u32(0); 1])));
										v510 = and_r(v474, v462);
										v511 = bic_r(v474, v462);
										v512 = any(&v510);
										if v512 {
											v519 = mul_r(splat(8u32 as u32), v175);
											v522 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(2u32 as u32))));
											v525 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v522), 1);
											v528 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v519, splat(1u32 as u32))));
											v531 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v510, v528), 1);
											v532 = sub_r(v531, splat(1u32 as u32));
											v533 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v77 as u64); 16], &v510, 176);
											v535 = i8de67cf9aa335c00(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v525, v479);
											v536 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i31a1352caa5d387b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v533, v535);
											v538 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v510, 80);
											v540 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v510, v536, v479, v532);
											v541 = lo::<1, 2>(v540);
											v544 = v541;
											break 'b61;
										} else {
											v544 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v507); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), v544), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(5u32 as u32))));
										v551 = add64(splat64(v478 as u64), cat_w(v549, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v549); stj_u32(v474, bsl_r(v511, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v556 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(6u32 as u32))));
										{ let i = words1(v556); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v562 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v480, splat(7u32 as u32))));
										{ let i = words1(v562); stj_u32(v474, splat(0u32 as u32), |j| ((0u64.wrapping_add((v478 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v512 {
											v567 = (((v210 as u64)) as *const u32).read_unaligned();
											v568 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, v77, v567);
											v569 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v571 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i24135d7e8c654749(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v510, v77, v147, v206, v568, v176, v569, v205, false, orr_r(v571, add_r(v201, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v577 = orr_r(v441, v474);
									v515 = v577;
									break 'b55;
								} else {
									v515 = v441;
									break 'b55;
								}
							}
							v516 = bic_r(v442, v515);
							v517 = any(&v516);
							if v517 {
								v579 = add_r(splat(5u32 as u32), v176);
								v583 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v516, v579), 4);
								v584 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v77, v583);
								(v587, v588) = (v516, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v589 = any(&v587);
										if v589 {
											v596 = clt_r(v588, v205);
											v597 = and_r(v587, v596);
											v598 = any(&v597);
											if v598 {
												v601 = (words1(v588)[first(&v597) & 15] as u32);
												v602 = i9e6c140a34c2e682(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v77, v138, v141, v144, v147, v206, v150, v105, v200, v601);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v597, v584, v201, v588, v602);
												v604 = bic_r(v597, v515);
												v605 = any(&v604);
												if v605 {
													v609 = bsl_r(v604, add_r(v588, splat(1u32 as u32)), v588);
													(v587, v588) = (v604, v609);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v591 = and_r(v516, v456);
										v592 = bic_r(v516, v456);
										v593 = any(&v591);
										if v593 {
											v612 = ibe14e65ffb0b2d41(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v138, v147, v150, v105, v172, v174);
											v613 = i866f6638d77e5ea4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v77, v138, v141, v144, v147, v206, v150, v153, v105, v200, v612, v172, v174);
											v616 = v613;
											break 'b86;
										} else {
											v616 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v617 = bsl_r(v592, splat(4294967295u32 as u32), v616);
										if v593 {
											v622 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v617), splat(2u32 as u32))));
											v625 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v591, v622), 1);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v591, v584, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v625), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v631 = v471;
										v633 = lda_u64(add64(v584, splat64(600u64 as u64)), v516);
										v638 = add64(v584, add64(v633, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v639 = v631;
										sta_u32(v638, v516, v639);
										ib4779822e3cac62d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v516, v584, v201, v639);
										v642 = and_r(v516, v462);
										v643 = any(&v642);
										if v643 {
											v645 = (((v210 as u64)) as *const u32).read_unaligned();
											v646 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v645);
											v647 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v648 = i67a1a9d963005359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v138, v141, v144, v147, v206, v150, v105, v200, v175);
											v649 = cne_r(v648, splat(4294967295u32 as u32));
											v650 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											ia8d3923320c10495(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v642, v77, v147, v206, v646, v176, v647, v205, v649, orr_r(v650, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v658 = and_r(v461, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v471.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v659 = and_r(v516, v658);
									v660 = any(&v659);
									if v660 {
										v662 = (((v210 as u64)) as *const u32).read_unaligned();
										v663 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v662);
										v664 = (((v207 as u64)) as *const u32).read_unaligned();
										v665 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, v77, v664);
										v667 = (((v665.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i1457720f656eee2c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v659, splat64(v663 as u64), splat(v667 as u32), v176, v584, v201);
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

/// `own_alive`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5c03f7b07d49f5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i2dae0f83930f73ce(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = i3029e9864bc4a1b8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `replace_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc5f02838d5d7ae2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic3ad4cab15aa2f66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc89bd78394ca579(cx: Cx) {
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
	i26f48738456adcd9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc8e5411aaed48be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcfb484027744979(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v189: R<1>;
	let mut v194: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v198: u32;
	let mut v199: u32;
	let mut v200: u32;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v211: u64;
	let mut v212: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v296: bool;
	let mut v259: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v323: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v273: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v332: R<1>;
	let mut v287: R<1>;
	let mut v291: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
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
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i73ca0a171a65f9be(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = clt_r(v137, splat(v133 as u32));
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								v156 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v137));
								v157 = add_r(v156, splat(4u32 as u32));
								v160 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v157), 1);
								v161 = add_r(v156, splat(8u32 as u32));
								v164 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v161), 1);
								v166 = bsl_r(v151, add_r(v138, v160), v138);
								v169 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v151, v156), 1);
								v172 = bsl_r(v151, add_r(v139, mul_r(v160, v169)), v139);
								v173 = cgt_r(v160, splat(0u32 as u32));
								v174 = and_r(v164, splat(65535u32 as u32));
								v177 = and_r(v173, cgt_r(v174, v140));
								v178 = and_r(v151, v177);
								v179 = bsl_r(v178, v174, v140);
								v183 = bsl_r(v151, add_r(v141, mul_r(v160, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))), v141);
								v184 = bic_r(v151, v125);
								v185 = any(&v184);
								if v185 {
									v189 = bsl_r(v184, add_r(v137, splat(1u32 as u32)), v137);
									(v136, v137, v138, v139, v140, v141) = (v184, v189, v166, v172, v179, v183);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v183, v166, v172, v179);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v192, v193) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v194 = any(&v192);
							if v194 {
								v217 = clt_r(v193, mul_r(splat(2u32 as u32), v144));
								v218 = and_r(v192, v217);
								v219 = any(&v218);
								if v219 {
									v223 = bsl_r(v218, mul_r(v193, splat(2u32 as u32)), v193);
									v224 = bic_r(v218, v125);
									(v192, v193) = (v224, v223);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v198 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v199 = (!7u32);
						v200 = (v198 & v199);
						v202 = add_r(splat(v200 as u32), mul_r(splat(8u32 as u32), v193));
						v203 = mul_r(splat(4u32 as u32), v145);
						v204 = add_r(v202, v203);
						v207 = and_r(add_r(add_r(v204, v203), splat(7u32 as u32)), splat(v199 as u32));
						v209 = add_r(v207, mul_r(splat(4u32 as u32), v146));
						v211 = (l64(cat_w(v209, R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v212 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v211);
						if ((!v212)) {
							return ;
						} else {
							if v127 {
								(v231, v232, v233, v234) = (v126, splat(0u32 as u32), splat(0u32 as u32), v207);
								'l31: loop {
									'b36: {
										v235 = any(&v231);
										if v235 {
											v238 = clt_r(v232, splat(v133 as u32));
											v239 = and_r(v231, v238);
											v240 = any(&v239);
											if v240 {
												v244 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v232));
												v246 = add64(splat64(v132 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
												v247 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v244), 1);
												v248 = add_r(v244, splat(4u32 as u32));
												v251 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v239, v248), 1);
												{ let i = words1(v244); stj_u32(v239, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												(v255, v256, v257, v258) = (v239, splat(0u32 as u32), v233, v234);
												'l37: loop {
													'b47: {
														v259 = any(&v255);
														if v259 {
															v267 = clt_r(v256, v251);
															v268 = and_r(v255, v267);
															v269 = any(&v268);
															if v269 {
																v273 = add_r(v202, mul_r(splat(4u32 as u32), v257));
																{ let i = words1(v273); stj_u32(v268, v258, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v278 = bsl_r(v268, add_r(v257, splat(1u32 as u32)), v257);
																v281 = bsl_r(v268, add_r(v258, mul_r(splat(4u32 as u32), v247)), v258);
																v282 = bic_r(v268, v125);
																v283 = any(&v282);
																if v283 {
																	v287 = bsl_r(v282, add_r(v256, splat(1u32 as u32)), v256);
																	(v255, v256, v257, v258) = (v282, v287, v278, v281);
																	continue 'l37;
																} else {
																	(v261, v262) = (v278, v281);
																	break 'b47;
																}
															} else {
																(v261, v262) = (v257, v258);
																break 'b47;
															}
														} else {
															(v261, v262) = (v257, v258);
															break 'b47;
														}
													}
													v263 = bic_r(v239, v125);
													v264 = any(&v263);
													if v264 {
														v291 = bsl_r(v263, add_r(v232, splat(1u32 as u32)), v232);
														(v231, v232, v233, v234) = (v263, v291, v261, v262);
														continue 'l31;
													} else {
														(v294, v295) = (v126, splat(0u32 as u32));
														break 'b36;
													}
												}
											} else {
												(v294, v295) = (v126, splat(0u32 as u32));
												break 'b36;
											}
										} else {
											(v294, v295) = (v126, splat(0u32 as u32));
											break 'b36;
										}
									}
									'l36: loop {
										'b44: {
											v296 = any(&v294);
											if v296 {
												v317 = clt_r(v295, mul_r(splat(2u32 as u32), v193));
												v318 = and_r(v294, v317);
												v319 = any(&v318);
												if v319 {
													v323 = add_r(splat(v200 as u32), mul_r(splat(4u32 as u32), v295));
													{ let i = words1(v323); stj_u32(v318, splat(0u32 as u32), |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v327 = bic_r(v318, v125);
													v328 = any(&v327);
													if v328 {
														v332 = bsl_r(v327, add_r(v295, splat(1u32 as u32)), v295);
														(v294, v295) = (v327, v332);
														continue 'l36;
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
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v200);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v202)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v204)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
							}
						}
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

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd3e8c2a9215eed4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5628d23628d97d(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v66: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v77: i64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: u64;
	let mut v95: i64;
	let mut v96: R<2>;
	let mut v97: i64;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v92: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v117: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v144: bool;
	let mut v151: R<2>;
	let mut v154: u32;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: u32;
	let mut v213: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: u64;
	let mut v192: u64;
	let mut v218: R<1>;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v7, splat(0u32 as u32), splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
	'l1: loop {
		v38 = any(&v27);
		if v38 {
			v41 = clt_r(v28, v25);
			v42 = and_r(v27, v41);
			v43 = any(&v42);
			if v43 {
				'b8: {
					v46 = add_r(v28, a3);
					v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v49 = (v48 as u32);
					v51 = clt_r(v46, v25);
					v52 = and_r(v42, v51);
					v53 = bic_r(v42, v51);
					v54 = any(&v52);
					if v54 {
						v57 = i4a1103df75a70469(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v52, a1, v46, a2);
						v58 = bsl_w(v52, v57, v29);
						v61 = v58;
						break 'b8;
					} else {
						v61 = v29;
						break 'b8;
					}
				}
				'b11: {
					v62 = bsl_w(v53, splat64((0i64 as i64) as u64), v61);
					v63 = (v49 == 3u32);
					if v63 {
						(v68, v69, v70) = (splat(if v63 { u32::MAX } else { 0 }), v30, v31);
						break 'b11;
					} else {
						'b18: {
							v66 = (v49 == 1u32);
							if v66 {
								'b20: {
									v83 = cge_r(v46, v25);
									v84 = v83;
									v85 = bic_r(v42, v84);
									v86 = any(&v85);
									if v86 {
										v94 = a0.wrapping_add(24u64);
										v95 = (((v94 as u64)) as *const i64).read_unaligned();
										v96 = sub64(v62, splat64(v95 as u64));
										v97 = (((v94 as u64)) as *const i64).read_unaligned();
										v98 = ge64s(v62, splat64(v97 as u64));
										v100 = and_r(v98, ge64s(v96, splat64((0i64 as i64) as u64)));
										v103 = and_r(v100, lt64s(v96, splat64((4096i64 as i64) as u64)));
										v104 = and_r(v85, v103);
										v105 = bic_r(v85, v103);
										v108 = bsl_r(v105, splat(4294967295u32 as u32), bsl_r(v104, (lo::<1, 2>(v96)), v30));
										v109 = bsl_r(v85, v108, v31);
										v111 = bsl_r(v85, cne_r(v109, splat(4294967295u32 as u32)), v83);
										(v114, v115, v116) = (v111, v108, v109);
										break 'b20;
									} else {
										(v114, v115, v116) = (v83, v30, v31);
										break 'b20;
									}
								}
								v117 = bsl_r(v42, v114, splat(if v66 { u32::MAX } else { 0 }));
								(v89, v90, v91) = (v117, v115, v116);
								break 'b18;
							} else {
								(v89, v90, v91) = (splat(if v66 { u32::MAX } else { 0 }), v30, v31);
								break 'b18;
							}
						}
						v92 = bsl_r(v42, v89, splat(if v63 { u32::MAX } else { 0 }));
						(v68, v69, v70) = (v92, v90, v91);
						break 'b11;
					}
				}
				'b19: {
					v71 = v68;
					v72 = and_r(v42, v71);
					v73 = bic_r(v42, v71);
					v75 = bsl_r(v73, splat(0u32 as u32), bsl_r(v72, splat(1u32 as u32), v32));
					v76 = i62caff7bb7d0bb39(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v42, v75, a3, a4, a5);
					v77 = (a5 as i64);
					v79 = ceq_r(a3, splat(0u32 as u32));
					v80 = and_r(v42, v79);
					v81 = any(&v80);
					if v81 {
						((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v76);
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b25: {
					v127 = ((((((v77 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
					v129 = bsl_r(v42, splat(v127 as u32), v33);
					v131 = cne_r(v129, splat(0u32 as u32));
					v132 = and_r(v42, v131);
					v133 = bic_r(v42, v131);
					v134 = any(&v132);
					if v134 {
						'b26: {
							v136 = and_r(v132, v51);
							v137 = bic_r(v132, v51);
							v138 = any(&v136);
							if v138 {
								v146 = i01bf8c6ceb0bec90(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v136, a0, v62);
								v147 = bsl_w(v136, v146, v34);
								v150 = v147;
								break 'b26;
							} else {
								v150 = v34;
								break 'b26;
							}
						}
						v151 = bsl_w(v137, splat64(0u64 as u64), v150);
						v154 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(and_r(v151, splat64(65535u64 as u64)))), a3, a4, a5);
						v157 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, (lo::<1, 2>(shr64(v151, (16u64 as u32) % 64))), a3, a4, a5);
						v159 = eq64(v151, splat64(1u64 as u64));
						v160 = and_r(v132, v159);
						v161 = bic_r(v132, v159);
						v163 = bsl_r(v161, splat(0u32 as u32), bsl_r(v160, splat(1u32 as u32), v35));
						v164 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v132, v163, a3, a4, a5);
						v165 = and_r(v132, v79);
						v166 = any(&v165);
						if v166 {
							v168 = sub_r(v25, v28);
							v170 = clt_r(v168, splat(a4 as u32));
							v171 = and_r(v165, v170);
							v172 = bic_r(v165, v170);
							v174 = bsl_r(v172, splat(a4 as u32), bsl_r(v171, v168, v36));
							v175 = cat_w(v174, R([vdupq_n_u32(0); 1]));
							v176 = (((a0 as u64)) as *const u64).read_unaligned();
							(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v176 as u64), v175))[last(&v165)] as u64));
							if ((v49 == 1u32)) {
								v182 = a0.wrapping_add(40u64);
								v183 = (v154 as u64);
								v186 = v183.wrapping_add((((v157 as u64)).wrapping_shl(16u64 as u32)));
								v187 = (((v182 as u64)) as *const u64).read_unaligned();
								(((v182 as u64)) as *mut u64).write_unaligned(v187.wrapping_add(v186));
								v190 = a0.wrapping_add(32u64);
								v191 = (v164 as u64);
								v192 = (((v190 as u64)) as *const u64).read_unaligned();
								(((v190 as u64)) as *mut u64).write_unaligned(v192.wrapping_add(v191));
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							} else {
								(v141, v142, v143) = (v151, v163, v174);
								break 'b25;
							}
						} else {
							(v141, v142, v143) = (v151, v163, v36);
							break 'b25;
						}
					} else {
						(v141, v142, v143) = (v34, v35, v36);
						break 'b25;
					}
				}
				'b33: {
					v144 = any(&v133);
					if v144 {
						v197 = and_r(v133, v79);
						v198 = any(&v197);
						if v198 {
							v206 = clt_r(sub_r(v25, v28), splat(a4 as u32));
							v207 = and_r(v197, v206);
							v208 = bic_r(v197, v206);
							v209 = bsl_r(v207, v25, v37);
							v211 = bsl_r(v208, add_r(v28, splat(a4 as u32)), v209);
							v212 = (words1(v28)[first(&v197) & 15] as u32);
							v213 = (words1(v211)[first(&v197) & 15] as u32);
							i892000436a51197f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v197, a0, a1, a2, v212, v213);
							v201 = v211;
							break 'b33;
						} else {
							v201 = v37;
							break 'b33;
						}
					} else {
						v201 = v37;
						break 'b33;
					}
				}
				if v43 {
					v218 = bsl_r(v42, add_r(v28, splat(a4 as u32)), v28);
					(v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37) = (v42, v218, v62, v69, v70, v75, v129, v141, v142, v143, v201);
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

/// `clif_f17_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdca3be6c4edccc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v24: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v36: u32;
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
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = i596d05c6f503d8cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v17, a3, 1u32);
		v19 = lo::<1, 2>(v18);
		v24 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v26 = clt_r(v19, splat(v24 as u32));
		v27 = and_r(v1, v26);
		v28 = bic_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = sub_r(v19, splat(v24 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v38 = add_r(splat(v24 as u32), mul_r(v31, splat(v36 as u32)));
			(v43, v44, v45) = (v28, v28, splat(v9 as u32));
			'l3: loop {
				v46 = any(&v43);
				if v46 {
					v48 = iota(cx.lid0 % 32);
					v49 = (words1(v48)[first(&v43) & 15] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words1(a3)[first(&v52) & 15] as u32);
					v54 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v52, a0, a1, a2, 0u32, v53);
					v55 = bsl_r(v52, splat(v54 as u32), v45);
					v56 = bic_r(v43, v52);
					(v43, v44, v45) = (v56, v52, v55);
					continue 'l3;
				} else {
					v59 = bsl_r(v28, add_r(v38, v45), v19);
					v41 = v59;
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

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdf6135a50b09b59(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v28: u64;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v55: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: bool;
	let mut v146: bool;
	let mut v149: R<1>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v140: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v162: u64;
	let mut v163: R<1>;
	let mut v157: R<1>;
	let mut v169: u32;
	let mut v173: R<1>;
	let mut v175: u32;
	let mut v178: i64;
	let mut v181: i32;
	let mut v185: u32;
	'b5: {
		v6 = k;
		v28 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v31 = v28.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		v32 = add64(a0, splat64(200u64 as u64));
		v33 = lda_u32(v32, v6);
		v35 = cne_r(v33, splat(4294967295u32 as u32));
		v36 = and_r(v6, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = lda_u32(v32, v36);
				v40 = ic59ec7a5fd4ec438(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v39);
				v41 = bsl_w(v36, v40, splat64(0u64 as u64));
				v43 = lda_u64(add64(v41, splat64(336u64 as u64)), v36);
				v45 = add_r((lo::<1, 2>(v43)), splat(216u32 as u32));
				v46 = (!0u32);
				v48 = cat_w(and_r(v45, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v51 = lda_u32(add64(v41, cat_w(v45, R([vdupq_n_u32(0); 1]))), v36);
				v55 = lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((1i64 as i64) as u64))));
				v59 = lda_u32(add64(v41, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
				v60 = 8u32.wrapping_mul(a3);
				v61 = cgt_r(v59, splat(v60 as u32));
				v62 = v61;
				v63 = and_r(v36, v62);
				v64 = any(&v63);
				if v64 {
					v79 = lda_u32(add64(v41, cat_w(add_r(add_r(v55, splat(v60 as u32)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v63);
					v81 = bsl_r(v63, cgt_r(v79, splat(0u32 as u32)), v61);
					v84 = v81;
					break 'b6;
				} else {
					v84 = v61;
					break 'b6;
				}
			}
			v85 = v84;
			v86 = and_r(v36, v85);
			v87 = any(&v86);
			if v87 {
				v89 = add_r(v55, splat(v60 as u32));
				v91 = cat_w(and_r(v89, splat(v46 as u32)), R([vdupq_n_u32(0); 1]));
				v94 = lda_u32(add64(v41, cat_w(v89, R([vdupq_n_u32(0); 1]))), v86);
				v99 = bsl_r(v86, (lo::<1, 2>(add64(v91, mul64(sx64(v94), splat64((1i64 as i64) as u64))))), splat(4294967295u32 as u32));
				v103 = lda_u32(add64(v41, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v86);
				v105 = bsl_r(v86, add_r(v99, v103), splat(0u32 as u32));
				(v67, v68, v69) = (v99, v41, v105);
				break 'b5;
			} else {
				(v67, v68, v69) = (splat(4294967295u32 as u32), v41, splat(0u32 as u32));
				break 'b5;
			}
		} else {
			(v67, v68, v69) = (splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = cne_r(v67, splat(4294967295u32 as u32));
		v71 = v70;
		v72 = and_r(v6, v71);
		v73 = any(&v72);
		if v73 {
			v108 = (l64(v68)[first(&v72) & 15] as u64);
			v109 = (words1(v67)[first(&v72) & 15] as u32);
			v110 = (words1(v69)[first(&v72) & 15] as u32);
			i25a376f8ef026fe4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v72, v31, v108, v109, v110, a4, a5);
			break 'b11;
		} else {
			break 'b11;
		}
	}
	'b16: {
		v116 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v117 = (v116 as u32);
		v119 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v120 = (v119 as u32);
		v122 = ceq_r(a4, splat(0u32 as u32));
		v123 = and_r(v6, v122);
		v124 = any(&v123);
		if v124 {
			'b19: {
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, v31);
				v127 = and_r(v123, v71);
				v128 = any(&v127);
				if v128 {
					'b22: {
						v142 = (l64(v68)[first(&v127) & 15] as u64);
						v143 = (words1(v67)[first(&v127) & 15] as u32);
						v144 = (words1(v69)[first(&v127) & 15] as u32);
						v145 = i289db60646a21186(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31, v142, v143, v144, true);
						v146 = (!v145);
						if v146 {
							ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v127, v31);
							break 'b22;
						} else {
							break 'b22;
						}
					}
					v157 = bsl_r(v127, splat(if v146 { u32::MAX } else { 0 }), v70);
					v149 = v157;
					break 'b19;
				} else {
					v149 = v70;
					break 'b19;
				}
			}
			v150 = v149;
			v151 = and_r(v123, v150);
			v152 = any(&v151);
			if v152 {
				ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v151, v31);
				break 'b16;
			} else {
				break 'b16;
			}
		} else {
			break 'b16;
		}
	}
	'b25: {
		v132 = fla((cx.fp as u64).wrapping_add(10240), 240);
		ife9f21135fae198f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, a1);
		v134 = fla((cx.fp as u64).wrapping_add(35840), 240);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(35840), &v6, 240);
		ifd5628d23628d97d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, v132, a3, a4, a5, a6);
		v137 = lda_u32(v32, v6);
		v138 = (words1(v137)[first(&v6) & 15] as u32);
		i1a9e09ad63372998(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a0, v138, a1, v120, a3, a4, a5, a6);
		v140 = ice478a19ef00e06a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, 0u64, 0u32, a4, a5, a6);
		if v124 {
			v162 = a7.wrapping_add(0u64);
			v163 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a8, 1u32, v140, 8u32);
			(((v162 as u64)) as *mut u32).write_unaligned((words1(v163)[last(&v123)] as u32));
			break 'b25;
		} else {
			break 'b25;
		}
	}
	v169 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v169 == 4294967295u32)) {
		return ;
	} else {
		v173 = ice478a19ef00e06a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v31, a1, v169, a4, a5, a6);
		if v124 {
			v175 = v117.wrapping_add(216u32);
			v178 = (((v175 & ((!0u32)))) as i64);
			v181 = (((a1.wrapping_add(((v175 as u64))) as u64)) as *const i32).read_unaligned();
			v185 = (v178.wrapping_add((((v181 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			ifb0a6959cda1b3bd(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v123, a1, v185.wrapping_add(8u32.wrapping_mul(a3)), splat(v169 as u32), v140, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `consolidate_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife0e2a9c94fe7e8f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v38: u32;
	let mut v35: u64;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		i422977d21a9dceb0(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v11 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v38 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(20748);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `consolidate_ranges_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife4ae9dd29c9300a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i176e42c032758b80(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife79387ed113f9a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `own_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife9f21135fae198f(cx: Cx, k: R<1>, a0: R<2>, a1: u64) {
	let mut v3: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v20: R<2>;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v44: R<2>;
	v3 = k;
	v12 = fla((cx.fp as u64).wrapping_add(6912), 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(6920), 240);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(a1.wrapping_add(((((623u32 & ((!63u32)))) as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v20 = fla((cx.fp as u64).wrapping_add(6928), 240);
	v22 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v3, splat(((v22 as u32)) as u32), |j| (((cx.fp as u64).wrapping_add(6928)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6932), 240);
	v27 = lda_u32(add64(a0, splat64(204u64 as u64)), v3);
	v28 = fla((cx.fp as u64).wrapping_add(14592), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v3, a1, v27);
	v30 = fla((cx.fp as u64).wrapping_add(27648), 64);
	cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(27648), &v3, 64);
	v33 = ld_u32(((cx.fp as u64).wrapping_add(14592).wrapping_add(60u64)) as *const u8, iota(0), 64);
	{ let i = words1(iota(0)); stj_u32(v3, v33, |j| (((cx.fp as u64).wrapping_add(6932)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6936), 240);
	v37 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
	v39 = lda_u32(add64(v37, splat64(12u64 as u64)), v3);
	{ let i = words1(iota(0)); stj_u8(v3, and_r(cne_r(v39, splat(0u32 as u32)), splat(1)), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 240)) as *mut u8); }
	cpy(at((cx.fp as u64).wrapping_add(6912).wrapping_add(32u64), iota(0), 240), l64(a0), &v3, 208);
	v44 = fla((cx.fp as u64).wrapping_add(16896), 240);
	cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(6912), &v3, 240);
	return ;
}

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1344f2f83a34aa(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v54: R<1>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = (((a1 as u64)) as *const u32).read_unaligned();
	v9 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v10 = fla((cx.fp as u64).wrapping_add(5888), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v7 as u32), |j| (((cx.fp as u64).wrapping_add(5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v12 = fla((cx.fp as u64).wrapping_add(5892), 24);
	{ let i = words1(iota(0)); stj_u32(v0, splat(v9 as u32), |j| (((cx.fp as u64).wrapping_add(5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla((cx.fp as u64).wrapping_add(5896), 24);
	v15 = i97aeaddc116d122b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v7);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(5900), 24);
	v18 = i97aeaddc116d122b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v9);
	{ let i = words1(iota(0)); stj_u32(v0, v18, |j| (((cx.fp as u64).wrapping_add(5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	(v21, v22, v23) = (v0, splat(v9 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v29 = cne_r(v22, splat(4294967295u32 as u32));
				v32 = and_r(v29, cne_r(v22, splat(v7 as u32)));
				v33 = and_r(v21, v32);
				v34 = any(&v33);
				if v34 {
					v37 = fla((cx.fp as u64).wrapping_add(7168), 80);
					v38 = fla((cx.fp as u64).wrapping_add(9728), 80);
					idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
					v40 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(22016), &v33, 80);
					cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v33, 80);
					v43 = i59e1472cc10d892e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v37);
					v45 = bsl_r(v33, add_r(v23, v43), v23);
					v46 = fla((cx.fp as u64).wrapping_add(7220), 80);
					v47 = ld_u32(((cx.fp as u64).wrapping_add(7220)) as *const u8, iota(0), 80);
					v48 = bsl_r(v33, v47, v22);
					(v21, v22, v23) = (v33, v48, v45);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v26 = fla((cx.fp as u64).wrapping_add(5908), 24);
			v27 = (v7 == 4294967295u32);
			if v27 {
				v54 = splat(if v27 { u32::MAX } else { 0 });
				break 'b9;
			} else {
				v52 = cne_r(v22, splat(v7 as u32));
				v54 = v52;
				break 'b9;
			}
		}
		'b12: {
			{ let i = words1(iota(0)); stj_u8(v0, and_r(v54, splat(1)), |j| (((cx.fp as u64).wrapping_add(5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(5904), 24);
			v57 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = v57;
			v59 = and_r(v0, v58);
			v60 = bic_r(v0, v58);
			v61 = any(&v59);
			if v61 {
				v63 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v66 = cgt_r(v63, v64);
				v67 = and_r(v59, v66);
				v68 = bic_r(v59, v66);
				v69 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
				v70 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
				v71 = bsl_r(v68, v70, v69);
				v74 = v71;
				break 'b12;
			} else {
				v74 = splat(v4 as u32);
				break 'b12;
			}
		}
		v75 = ld_u32(((cx.fp as u64).wrapping_add(5900)) as *const u8, iota(0), 24);
		v76 = ld_u32(((cx.fp as u64).wrapping_add(5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v60, add_r(sub_r(v75, v76), v23), v74), |j| (((cx.fp as u64).wrapping_add(5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v81 = fla((cx.fp as u64).wrapping_add(12288), 24);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(5888), &v0, 24);
		return ;
	}
}

/// `phase_ixhash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff4fba2efce5f240(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v15 = fla((cx.fp as u64).wrapping_add(3584), 472);
		cpy(at((cx.fp as u64).wrapping_add(3584), iota(0), 472), l64(a2), &v1, 472);
		v17 = fla((cx.fp as u64).wrapping_add(3804), 472);
		v18 = ld_u32(((cx.fp as u64).wrapping_add(3804)) as *const u8, iota(0), 472);
		v19 = bsl_r(v1, { let w0 = words1(a3); let w1 = words1(v18); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v20 = lda_u64(a1, v1);
		v22 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v26 = add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1])));
		v27 = ld_u32(((cx.fp as u64).wrapping_add(3584)) as *const u8, iota(0), 472);
		v28 = cge_r(v19, v27);
		v29 = v28;
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(20224), 472);
			cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(3584), &v30, 472);
			v35 = if049e1b0fd98f8d0(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v30, a0, v33, v19);
			v36 = add_r(v35, splat(4u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v30, v36), 1);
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
			v51 = bsl_r(v46, { let w0 = words1(a3); let w1 = words1(v50); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v52 = add64(v15, splat64(56u64 as u64));
			v53 = cat_w(v19, R([vdupq_n_u32(0); 1]));
			v55 = add64(v52, mul64(v53, splat64(32u64 as u64)));
			v56 = add64(v15, splat64(16u64 as u64));
			v59 = lda_u32(add64(v56, mul64(v53, splat64(4u64 as u64))), v46);
			v60 = ifa0bc0375335da5a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v46, v49, v51, v55, v59);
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

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff764bca15a514f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v162: i64;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = if6d8aaa23b085ff2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		v54 = fla((cx.fp as u64).wrapping_add(18176), 80);
		idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v53);
		v56 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(0u32 as u32));
		v59 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v59);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(1u32 as u32));
		v63 = ia46d5c3ef022f2e1(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v58, v62);
		v64 = id60d0ba9bab1056b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = i3083a495936fb4de(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = i58b0ca702ad7e3aa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = i7a7b93064f2a6ecb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v28, v68);
							idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v110);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v28, v68);
								idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v129);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = i64bb8c7be52631c8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v123, a1, v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 1]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = i110da716bcdf7419(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v58, v62, v98, v95, v97);
							v159 = bsl_r(v155, v158, v68);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v159, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v162 = ((-1i64 as i32) as i64);
					v163 = i5ce484353930391b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, v162, v162);
					v165 = cgt_r(v82, splat(64u32 as u32));
					v166 = and_r(v50, v165);
					v167 = bic_r(v50, v165);
					v168 = bsl_r(v166, splat(1u32 as u32), v83);
					v169 = cgt_r(v163, splat(16u32 as u32));
					v172 = and_r(v169, ceq_r(v168, splat(0u32 as u32)));
					v173 = and_r(v167, v172);
					v174 = bsl_r(v173, splat(2u32 as u32), v168);
					v176 = cne_r(v174, splat(0u32 as u32));
					v177 = and_r(v50, v176);
					v178 = any(&v177);
					if v178 {
						{ let i = words1(v42); stj_u32(v177, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v182 = orr_r(v49, v177);
						v185 = v182;
						break 'b18;
					} else {
						v185 = v49;
						break 'b18;
					}
				}
				v186 = bic_r(v50, v185);
				v187 = any(&v186);
				if v187 {
					v189 = v63;
					v190 = bic_r(v186, v189);
					v192 = add_r(v82, bsl_r(v190, splat(1u32 as u32), splat(0u32 as u32)));
					v195 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v192, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v186, add_r(v195, mul_r(splat(4u32 as u32), add_r(v84, v163))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v186, bsl_r(v190, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v186, orr_r(v192, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

