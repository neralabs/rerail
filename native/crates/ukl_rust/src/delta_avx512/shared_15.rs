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
pub(super) unsafe fn i22e08dc87e90e747(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v149: u32;
	let mut v150: R<2>;
	let mut v152: u32;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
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
	let mut v192: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: R<2>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v231: u64;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v261: R<1>;
	let mut v265: R<1>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v278: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v315: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v462: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v483: R<2>;
	let mut v484: R<1>;
	let mut v328: u32;
	let mut v329: R<2>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v374: R<1>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v336: R<1>;
	let mut v339: R<2>;
	let mut v382: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v493: u32;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v525: R<2>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v531: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v535: R<1>;
	let mut v541: R<1>;
	let mut v547: R<1>;
	let mut v549: R<2>;
	let mut v550: R<1>;
	let mut v553: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v384: R<1>;
	let mut v386: u32;
	let mut v388: R<2>;
	let mut v393: R<2>;
	let mut v394: i32;
	let mut v398: R<1>;
	let mut v423: bool;
	let mut v419: R<1>;
	let mut v560: R<2>;
	let mut v588: R<1>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v414: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v576: u32;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v580: R<1>;
	let mut v598: bool;
	let mut v443: u32;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v425: R<1>;
	let mut v428: R<2>;
	let mut v586: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v451: R<1>;
	let mut v610: u32;
	let mut v611: R<2>;
	let mut v613: R<1>;
	let mut v614: bool;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v602: bool;
	let mut v618: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v634: R<1>;
	let mut v640: R<1>;
	let mut v642: R<2>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: bool;
	let mut v671: u32;
	let mut v672: R<2>;
	let mut v673: u32;
	let mut v674: R<2>;
	let mut v676: R<1>;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64 + 7936);
	v78 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64 + 49664);
	{ let f = [(v80 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
	{ let f = [(v78 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v77 as u64) as *mut u8, 176); }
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
			v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v137 as u32));
			v140 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v140 as u32));
			v143 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v144 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v143 as u32));
			v146 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v147 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v146 as u32));
			v149 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v149 as u32));
			v152 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v153 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v124, v77, splat(v152 as u32));
			v154 = add64(v150, splat64(324u64 as u64));
			v155 = lda_u32(v154, v124);
			v162 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v155, v105), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v124);
			v165 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v162.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v166 = and_r(v124, v165);
			v167 = orr_r(v123, v166);
			v168 = bic_r(v124, v167);
			v169 = any(&v168);
			if v169 {
				v172 = (((v94 as u64)) as *const u32).read_unaligned();
				v174 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v175 = i4609d0600a9abb35(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172);
				v176 = i60097e27797a604e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, v138, v147, v150, v105, v172, v174);
				v177 = cne_r(v176, splat(4294967295u32 as u32));
				v179 = and_r(v177, cne_r(v176, splat(4294967294u32 as u32)));
				v181 = and_r(v179, cne_r(v176, splat(4294967293u32 as u32)));
				v185 = ceq_r(and_r(v181, cne_r(v176, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v186 = and_r(v168, v185);
				v187 = orr_r(v167, v186);
				v188 = bic_r(v168, v187);
				v189 = any(&v188);
				if v189 {
					'b17: {
						v192 = lda_u32(v154, v188);
						v199 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v192, v105), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v188);
						v200 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v199, splat(v172 as u32));
						v201 = and_r(v162, splat(268435455u32 as u32));
						v205 = lda_u32(add64(v138, cat_w(add_r(v200, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v188);
						v206 = fla(cx.fp as u64 + 23552, 48);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, splat(v208 as u32));
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, splat(v211 as u32));
						v213 = fla(cx.fp as u64 + 25088, 48);
						v214 = (l64(v209)[first(&v188)] as u64);
						v216 = eq64(v209, splat64(v214 as u64));
						v217 = bic_r(v188, v216);
						v218 = (l64(v212)[first(&v188)] as u64);
						v220 = eq64(v212, splat64(v218 as u64));
						v221 = bic_r(v188, v220);
						v222 = orr_r(v217, v221);
						v223 = any(&v222);
						if v223 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
							v227 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v188, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v214, v218, 5u32, v174, 2u32);
							v231 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v231 as u64); 16], &v188, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v188, 48);
						v236 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v238 = lda_u32(add64(v147, splat64(324u64 as u64)), v188);
						v244 = lda_u32(add64(v147, cat_w(add_r(add_r(v238, mul_r(splat(128u32 as u32), v236)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v188);
						v245 = cne_r(v244, splat(0u32 as u32));
						v246 = ib51c13b9a277e5a2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v138, v147, v150, v105, v172);
						v248 = cne_r(v246, splat(4294967295u32 as u32));
						v249 = and_r(v188, v248);
						v250 = any(&v249);
						if v250 {
							v252 = i8835c8145712edc5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v249, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v153, v105, v172, v174);
							v254 = ceq_r(v252, splat(4294967295u32 as u32));
							v255 = and_r(v249, v254);
							v256 = orr_r(v187, v255);
							v257 = bic_r(v249, v256);
							v258 = any(&v257);
							if v258 {
								'b28: {
									v265 = mul_r(splat(4u32 as u32), v252);
									v271 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v265, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v257);
									v272 = cat_w(v271, R([vdupq_n_u32(0); 1]));
									v278 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v265, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v257);
									v281 = add64(v272, sx64(v278));
									v282 = cne_r(v201, splat(268435455u32 as u32));
									v285 = and_r(v282, cne_r(v201, splat(268435454u32 as u32)));
									v286 = and_r(v257, v285);
									v287 = any(&v286);
									if v287 {
										v290 = add_r(splat(5u32 as u32), v176);
										v294 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v286, v290), 4);
										v295 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v286, v77, v294);
										(v313, v314) = (v286, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v315 = any(&v313);
												if v315 {
													v323 = clt_r(v314, v205);
													v324 = and_r(v313, v323);
													v325 = any(&v324);
													if v325 {
														v328 = (words1(v314)[first(&v324)] as u32);
														v329 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v324, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v328);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v324, v295, v201, v314, v329);
														v331 = bic_r(v324, v256);
														v332 = any(&v331);
														if v332 {
															v336 = bsl_r(v331, add_r(v314, splat(1u32 as u32)), v314);
															(v313, v314) = (v331, v336);
															continue 'l27;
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
											'b51: {
												v317 = bic_r(v286, v256);
												v318 = v245;
												v319 = and_r(v317, v318);
												v320 = any(&v319);
												if v320 {
													v339 = i1c311b6b4d9b76b0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v319, splat64(v77 as u64), v138, v147, v206, v150, v105);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v319, v295, v201, v205, v339);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v344 = eq64(v272, splat64((0i64 as i64) as u64));
											v345 = bic_r(v317, v344);
											v347 = bsl_r(v345, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v349 = lda_u64(add64(v295, splat64(600u64 as u64)), v317);
											v354 = add64(v295, add64(v349, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v355 = v347;
											sta_u32(v354, v317, v355);
											ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v317, v295, v201, v355);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v303 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v265, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v257);
								v304 = eq64(v272, v281);
								v307 = orr_r(v304, ceq_r(v303, splat(268435455u32 as u32)));
								v308 = and_r(v257, v307);
								v309 = orr_r(v256, v308);
								v310 = bic_r(v257, v309);
								v311 = any(&v310);
								if v311 {
									'b48: {
										v359 = iaed565c1028d1bca(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v138, v147, v150, v105, v172);
										v360 = add_r(splat(5u32 as u32), v359);
										v364 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v310, v360), 4);
										v365 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v310, v77, v364);
										v367 = lt64s(splat64((0i64 as i64) as u64), v272);
										v368 = and_r(v310, v367);
										v369 = any(&v368);
										if v369 {
											(v380, v381) = (v368, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v382 = any(&v380);
													if v382 {
														v401 = clt_r(v381, v205);
														v402 = and_r(v380, v401);
														v403 = any(&v402);
														if v403 {
															v406 = (words1(v381)[first(&v402)] as u32);
															v407 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v402, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v406);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v402, v365, v303, v381, v407);
															v409 = bic_r(v402, v309);
															v410 = any(&v409);
															if v410 {
																v414 = bsl_r(v409, add_r(v381, splat(1u32 as u32)), v381);
																(v380, v381) = (v409, v414);
																continue 'l47;
															} else {
																break 'b61;
															}
														} else {
															break 'b61;
														}
													} else {
														break 'b61;
													}
												}
												v384 = bic_r(v368, v309);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v384, v365, v303, v205, v272);
												v386 = ((-1i64 as i32) as u32);
												v388 = lda_u64(add64(v365, splat64(600u64 as u64)), v384);
												v393 = add64(v365, add64(v388, cat_w(mul_r(splat(4u32 as u32), v303), R([vdupq_n_u32(0); 1]))));
												v394 = (v386 as i32);
												sta_u32(v393, v384, splat(v394 as u32));
												ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v384, v365, v303, splat(v394 as u32));
												v398 = bsl_r(v384, add_r(v303, splat(1u32 as u32)), v303);
												v374 = v398;
												break 'b48;
											}
										} else {
											v374 = v303;
											break 'b48;
										}
									}
									'b63: {
										v376 = lt64s(splat64((0i64 as i64) as u64), v281);
										v377 = and_r(v310, v376);
										v378 = any(&v377);
										if v378 {
											(v421, v422) = (v377, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v423 = any(&v421);
													if v423 {
														v438 = clt_r(v422, v205);
														v439 = and_r(v421, v438);
														v440 = any(&v439);
														if v440 {
															v443 = (words1(v422)[first(&v439)] as u32);
															v444 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v439, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v443);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v439, v365, v374, v422, v444);
															v446 = bic_r(v439, v309);
															v447 = any(&v446);
															if v447 {
																v451 = bsl_r(v446, add_r(v422, splat(1u32 as u32)), v422);
																(v421, v422) = (v446, v451);
																continue 'l62;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
												v425 = bic_r(v377, v309);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v425, v365, v374, v205, v281);
												v428 = lda_u64(add64(v365, splat64(600u64 as u64)), v425);
												sta_u32(add64(v365, add64(v428, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 1])))), v425, splat((1i64 as i32) as u32));
												ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v425, v365, v374, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v419 = orr_r(v309, v310);
									v261 = v419;
									break 'b22;
								} else {
									v261 = v309;
									break 'b22;
								}
							} else {
								v261 = v256;
								break 'b22;
							}
						} else {
							v261 = v187;
							break 'b22;
						}
					}
					v262 = bic_r(v188, v261);
					v263 = any(&v262);
					if v263 {
						v455 = ceq_r(v201, splat(268435455u32 as u32));
						v456 = and_r(v262, v455);
						v457 = orr_r(v261, v456);
						v458 = bic_r(v262, v457);
						v459 = any(&v458);
						if v459 {
							'b42: {
								v462 = lda_u32(v154, v458);
								v469 = lda_u32(add64(v150, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v462, v105), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v458);
								v471 = v469;
								v472 = v245;
								v473 = and_r(v458, v472);
								v474 = fla(cx.fp as u64 + 23584, 48);
								v475 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v477 = and_r(v245, cne_r(v475, splat(0u32 as u32)));
								v478 = v477;
								v479 = and_r(v458, v478);
								v480 = any(&v479);
								if v480 {
									v483 = fla(cx.fp as u64 + 27392, 128);
									v484 = i1dfea0e7e059bd3a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v479, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v483);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v487 = v471;
								v489 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v487.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v490 = and_r(v458, v489);
								v491 = any(&v490);
								if v491 {
									'b64: {
										v493 = (((v207 as u64)) as *const u32).read_unaligned();
										v494 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v490, v77, splat(v493 as u32));
										v495 = i20d392265146014c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v490, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v175);
										v496 = mul_r(splat(8u32 as u32), v201);
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, v175);
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, v495);
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, splat(0u32 as u32));
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, splat(268435455u32 as u32));
										v525 = add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
										v526 = and_r(v490, v478);
										v527 = bic_r(v490, v478);
										v528 = any(&v526);
										if v528 {
											v535 = mul_r(splat(8u32 as u32), v175);
											v541 = lda_u32(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v535, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v526);
											v547 = lda_u32(add64(v147, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v535, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v526);
											v549 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, v77, v541, v495, sub_r(v547, splat(1u32 as u32)));
											v550 = lo::<1, 2>(v549);
											v553 = v550;
											break 'b64;
										} else {
											v553 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										sta_u32(v525, v490, bsl_r(v527, splat(0u32 as u32), v553));
										v560 = add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
										sta_u32(v560, v490, bsl_r(v527, splat(0u32 as u32), splat(1u32 as u32)));
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, splat(0u32 as u32));
										sta_u32(add64(v494, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v496, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v490, splat(0u32 as u32));
										if v528 {
											v576 = (((v210 as u64)) as *const u32).read_unaligned();
											v577 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, v77, splat(v576 as u32));
											v578 = fla(cx.fp as u64 + 27392, 128);
											v580 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i0d54ebe099b31d2d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v526, splat64(v77 as u64), v147, v206, v577, v176, v578, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v580, add_r(v201, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v586 = orr_r(v457, v490);
									v531 = v586;
									break 'b58;
								} else {
									v531 = v457;
									break 'b58;
								}
							}
							v532 = bic_r(v458, v531);
							v533 = any(&v532);
							if v533 {
								v588 = add_r(splat(5u32 as u32), v176);
								v592 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v532, v588), 4);
								v593 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v532, v77, v592);
								(v596, v597) = (v532, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v598 = any(&v596);
										if v598 {
											v605 = clt_r(v597, v205);
											v606 = and_r(v596, v605);
											v607 = any(&v606);
											if v607 {
												v610 = (words1(v597)[first(&v606)] as u32);
												v611 = i2b192c62b250a168(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v606, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v610);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v606, v593, v201, v597, v611);
												v613 = bic_r(v606, v531);
												v614 = any(&v613);
												if v614 {
													v618 = bsl_r(v613, add_r(v597, splat(1u32 as u32)), v597);
													(v596, v597) = (v613, v618);
													continue 'l73;
												} else {
													break 'b84;
												}
											} else {
												break 'b84;
											}
										} else {
											break 'b84;
										}
									}
									'b89: {
										v600 = and_r(v532, v472);
										v601 = bic_r(v532, v472);
										v602 = any(&v600);
										if v602 {
											v621 = icc7f4f4b1f205633(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v600, v138, v147, v150, v105, v172, v174);
											v622 = i6cc983606bc636df(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v600, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v153, v105, v200, v621, v172, v174);
											v625 = v622;
											break 'b89;
										} else {
											v625 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v626 = bsl_r(v601, splat(4294967295u32 as u32), v625);
										if v602 {
											v634 = lda_u32(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v626), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v600);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v600, v593, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v634), R([vdupq_n_u32(0); 1])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v640 = v487;
										v642 = lda_u64(add64(v593, splat64(600u64 as u64)), v532);
										v647 = add64(v593, add64(v642, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v648 = v640;
										sta_u32(v647, v532, v648);
										ie9c9af553fca5416(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v532, v593, v201, v648);
										v651 = and_r(v532, v478);
										v652 = any(&v651);
										if v652 {
											v654 = (((v210 as u64)) as *const u32).read_unaligned();
											v655 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, v77, splat(v654 as u32));
											v656 = fla(cx.fp as u64 + 27392, 128);
											v657 = i20d392265146014c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, splat64(v77 as u64), v138, v141, v144, v147, v206, v150, v105, v200, v175);
											v658 = cne_r(v657, splat(4294967295u32 as u32));
											v659 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i0d54ebe099b31d2d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v651, splat64(v77 as u64), v147, v206, v655, v176, v656, v205, v658, orr_r(v659, add_r(v201, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v667 = and_r(v477, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v487.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v668 = and_r(v532, v667);
									v669 = any(&v668);
									if v669 {
										v671 = (((v210 as u64)) as *const u32).read_unaligned();
										v672 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v668, v77, splat(v671 as u32));
										v673 = (((v207 as u64)) as *const u32).read_unaligned();
										v674 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v668, v77, splat(v673 as u32));
										v676 = lda_u32(add64(v674, splat64(360u64 as u64)), v668);
										ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v668, v672, v676, v176, v593, v201);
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

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2303d3a460088586(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ia1d906911317d560(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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

/// `wave_retract_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i232c52364ebe9c9d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v10: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u32;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	'b5: {
		v10 = k;
		v26 = (l64(a0)[first(&v10)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v10, v28);
		v30 = (l64(a3)[first(&v10)] as u64);
		v32 = eq64(a3, splat64(v30 as u64));
		v33 = bic_r(v10, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = a2.wrapping_add(20u64);
				v38 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v38.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v48 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v48 as u32));
					v51 = lda_u32(add64(v49, splat64(320u64 as u64)), v10);
					v52 = add_r(splat(320u32 as u32), v51);
					v54 = lda_u32(add64(v49, splat64(616u64 as u64)), v10);
					v56 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v52, v54).0[r], vdupq_n_s32(-2))));
					v59 = v56;
					break 'b6;
				} else {
					v59 = splat(0u32 as u32);
					break 'b6;
				}
			}
			'b9: {
				v61 = cgt_r(v59, splat(0u32 as u32));
				v62 = and_r(v10, v61);
				v63 = bsl_r(v62, v59, splat(0u32 as u32));
				v64 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v64.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v71 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v70 as u32));
					v73 = lda_u32(add64(v71, splat64(320u64 as u64)), v10);
					v74 = add_r(splat(320u32 as u32), v73);
					v76 = lda_u32(add64(v71, splat64(616u64 as u64)), v10);
					v78 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v74, v76).0[r], vdupq_n_s32(-2))));
					v81 = v78;
					break 'b9;
				} else {
					v81 = splat(0u32 as u32);
					break 'b9;
				}
			}
			'b12: {
				v83 = cgt_r(v81, v63);
				v84 = and_r(v10, v83);
				v85 = bsl_r(v84, v81, v63);
				v86 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v86.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v92 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v93 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v92 as u32));
					v95 = lda_u32(add64(v93, splat64(320u64 as u64)), v10);
					v96 = add_r(splat(320u32 as u32), v95);
					v98 = lda_u32(add64(v93, splat64(616u64 as u64)), v10);
					v100 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v96, v98).0[r], vdupq_n_s32(-2))));
					v103 = v100;
					break 'b12;
				} else {
					v103 = splat(0u32 as u32);
					break 'b12;
				}
			}
			'b15: {
				v105 = cgt_r(v103, v85);
				v106 = and_r(v10, v105);
				v107 = bsl_r(v106, v103, v85);
				v108 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v108.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v114 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v115 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v114 as u32));
					v117 = lda_u32(add64(v115, splat64(320u64 as u64)), v10);
					v118 = add_r(splat(320u32 as u32), v117);
					v120 = lda_u32(add64(v115, splat64(616u64 as u64)), v10);
					v122 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v118, v120).0[r], vdupq_n_s32(-2))));
					v125 = v122;
					break 'b15;
				} else {
					v125 = splat(0u32 as u32);
					break 'b15;
				}
			}
			'b18: {
				v127 = cgt_r(v125, v107);
				v128 = and_r(v10, v127);
				v129 = bsl_r(v128, v125, v107);
				v130 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v130.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v136 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v137 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v136 as u32));
					v139 = lda_u32(add64(v137, splat64(320u64 as u64)), v10);
					v140 = add_r(splat(320u32 as u32), v139);
					v142 = lda_u32(add64(v137, splat64(616u64 as u64)), v10);
					v144 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v140, v142).0[r], vdupq_n_s32(-2))));
					v147 = v144;
					break 'b18;
				} else {
					v147 = splat(0u32 as u32);
					break 'b18;
				}
			}
			'b21: {
				v149 = cgt_r(v147, v129);
				v150 = and_r(v10, v149);
				v151 = bsl_r(v150, v147, v129);
				v152 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v152.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v158 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v159 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v158 as u32));
					v161 = lda_u32(add64(v159, splat64(320u64 as u64)), v10);
					v162 = add_r(splat(320u32 as u32), v161);
					v164 = lda_u32(add64(v159, splat64(616u64 as u64)), v10);
					v166 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v162, v164).0[r], vdupq_n_s32(-2))));
					v169 = v166;
					break 'b21;
				} else {
					v169 = splat(0u32 as u32);
					break 'b21;
				}
			}
			'b24: {
				v171 = cgt_r(v169, v151);
				v172 = and_r(v10, v171);
				v173 = bsl_r(v172, v169, v151);
				v174 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v174.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v180 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v181 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v180 as u32));
					v183 = lda_u32(add64(v181, splat64(320u64 as u64)), v10);
					v184 = add_r(splat(320u32 as u32), v183);
					v186 = lda_u32(add64(v181, splat64(616u64 as u64)), v10);
					v188 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v184, v186).0[r], vdupq_n_s32(-2))));
					v191 = v188;
					break 'b24;
				} else {
					v191 = splat(0u32 as u32);
					break 'b24;
				}
			}
			'b27: {
				v193 = cgt_r(v191, v173);
				v194 = and_r(v10, v193);
				v195 = bsl_r(v194, v191, v173);
				v196 = (((v37 as u64)) as *const u32).read_unaligned();
				if ((((v196.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v202 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v203 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, splat(v202 as u32));
					v205 = lda_u32(add64(v203, splat64(320u64 as u64)), v10);
					v206 = add_r(splat(320u32 as u32), v205);
					v208 = lda_u32(add64(v203, splat64(616u64 as u64)), v10);
					v210 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v206, v208).0[r], vdupq_n_s32(-2))));
					v213 = v210;
					break 'b27;
				} else {
					v213 = splat(0u32 as u32);
					break 'b27;
				}
			}
			v215 = cgt_r(v213, v195);
			v216 = and_r(v10, v215);
			v217 = bsl_r(v216, v213, v195);
			v45 = v217;
			break 'b5;
		} else {
			v43 = i84a37f01160d767f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v10, v26, a1, a2, v30, a4, a5);
			v45 = v43;
			break 'b5;
		}
	}
	return v45;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23447dbe87d9726d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i23a6f9abc625dcb9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v15: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v32: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v56: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v112: R<1>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v15 = 0i64;
		v16 = (l64(a0)[first(&v1)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			(v27, v28, v29, v30, v31) = (v1, splat(12u32 as u32), splat(v8 as u32), v6, splat64(v15 as u64));
			'l3: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						v38 = clt_r(v28, a2);
						v39 = and_r(v27, v38);
						v40 = any(&v39);
						if v40 {
							v48 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v28, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
							(v51, v52, v53, v54, v55) = (v39, splat(0u32 as u32), v29, v30, v31);
							'l10: loop {
								'b15: {
									v56 = any(&v51);
									if v56 {
										v68 = clt_r(v52, v48);
										v69 = and_r(v51, v68);
										v70 = any(&v69);
										if v70 {
											'b20: {
												v73 = add_r(v28, splat(8u32 as u32));
												v75 = add_r(v73, mul_r(splat(4u32 as u32), v52));
												v77 = cge_r(v75, a2);
												v78 = and_r(v69, v77);
												v79 = bsl_r(v78, splat(4294967295u32 as u32), v53);
												v80 = orr_r(v54, v78);
												v81 = bic_r(v69, v80);
												v82 = any(&v81);
												if v82 {
													'b21: {
														v89 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v75)), R([vdupq_n_u32(0); 1]))), v81);
														v90 = ceq_r(v89, splat(1u32 as u32));
														v91 = v90;
														v92 = and_r(v81, v91);
														v93 = any(&v92);
														if v93 {
															v104 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v75, splat(2u32 as u32))));
															v107 = lda_u32(add64(a0, cat_w(v104, R([vdupq_n_u32(0); 1]))), v92);
															v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
															v112 = lda_u32(add64(a0, cat_w(add_r(v104, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
															v117 = bsl_w(v92, orr_r(v108, shl64(cat_w(v112, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v55);
															v119 = bsl_r(v92, eq64(v117, a3), v90);
															(v122, v123) = (v119, v117);
															break 'b21;
														} else {
															(v122, v123) = (v90, v55);
															break 'b21;
														}
													}
													v124 = v122;
													v125 = and_r(v81, v124);
													v126 = bsl_r(v125, v75, v79);
													v127 = orr_r(v80, v125);
													(v96, v97, v98) = (v127, v126, v123);
													break 'b20;
												} else {
													(v96, v97, v98) = (v80, v79, v55);
													break 'b20;
												}
											}
											v99 = bic_r(v69, v96);
											v100 = any(&v99);
											if v100 {
												v130 = bsl_r(v99, add_r(v52, splat(1u32 as u32)), v52);
												(v51, v52, v53, v54, v55) = (v99, v130, v97, v96, v98);
												continue 'l10;
											} else {
												(v58, v59, v60) = (v96, v97, v98);
												break 'b15;
											}
										} else {
											(v58, v59, v60) = (v54, v53, v55);
											break 'b15;
										}
									} else {
										(v58, v59, v60) = (v54, v53, v55);
										break 'b15;
									}
								}
								v61 = bic_r(v39, v58);
								v65 = bsl_r(v61, add_r(v28, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v48))), v28);
								(v27, v28, v29, v30, v31) = (v61, v65, v59, v58, v60);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v34 = bic_r(v1, v30);
				v35 = bsl_r(v34, splat(4294967295u32 as u32), v29);
				v25 = v35;
				break 'b4;
			}
		} else {
			v23 = ib09915ea77994baa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2, a3);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

