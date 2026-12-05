//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
pub(super) unsafe fn i75627bf24f64bbe7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v43: u32;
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
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<2>;
	let mut v220: u32;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: R<4>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<4>;
	let mut v265: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v273: R<2>;
	let mut v277: R<2>;
	let mut v278: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v298: bool;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: u64;
	let mut v458: u32;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v347: R<2>;
	let mut v348: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: bool;
	let mut v466: R<4>;
	let mut v467: R<2>;
	let mut v311: u32;
	let mut v312: R<4>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v357: R<2>;
	let mut v470: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v365: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v488: R<2>;
	let mut v494: R<2>;
	let mut v500: R<2>;
	let mut v506: R<2>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v330: R<2>;
	let mut v332: R<4>;
	let mut v337: R<4>;
	let mut v338: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v534: R<2>;
	let mut v535: R<4>;
	let mut v537: R<4>;
	let mut v539: R<4>;
	let mut v540: R<2>;
	let mut v543: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v389: u32;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v367: R<2>;
	let mut v369: u32;
	let mut v371: R<4>;
	let mut v376: R<4>;
	let mut v377: i32;
	let mut v381: R<2>;
	let mut v406: bool;
	let mut v402: R<2>;
	let mut v548: R<2>;
	let mut v550: R<4>;
	let mut v555: R<2>;
	let mut v561: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v583: R<4>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v397: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v566: u32;
	let mut v567: u64;
	let mut v568: R<4>;
	let mut v570: R<2>;
	let mut v588: bool;
	let mut v426: u32;
	let mut v427: R<4>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v408: R<2>;
	let mut v411: R<4>;
	let mut v576: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v434: R<2>;
	let mut v600: u32;
	let mut v601: R<4>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v608: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v621: R<2>;
	let mut v624: R<2>;
	let mut v630: R<2>;
	let mut v632: R<4>;
	let mut v637: R<4>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v644: u32;
	let mut v645: u64;
	let mut v646: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v661: u32;
	let mut v662: u64;
	let mut v663: u32;
	let mut v664: u64;
	let mut v666: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = i040e627893afe532(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = ie33df322426dc27b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = i54dbd0ecaeca633f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = i7429d79168640a6e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = i35d23403e5eb33ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = and_r(v231, v237);
							v239 = orr_r(v186, v238);
							v240 = bic_r(v231, v239);
							v241 = any(&v240);
							if v241 {
								'b25: {
									v248 = mul_r(splat(4u32 as u32), v235);
									v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
									v254 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v251), 1);
									v255 = cat_w(v254, R([vdupq_n_u32(0); 2]));
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v258), 1);
									v264 = add64(v255, sx64(v261));
									v265 = cne_r(v200, splat(268435455u32 as u32));
									v268 = and_r(v265, cne_r(v200, splat(268435454u32 as u32)));
									v269 = and_r(v240, v268);
									v270 = any(&v269);
									if v270 {
										v273 = add_r(splat(5u32 as u32), v175);
										v277 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v269, v273), 4);
										v278 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(v297, v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = (words2(v297)[first(&v307) & 7] as u32);
														v312 = icce5ac7e45c1c78f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v311);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, v297, v312);
														v314 = bic_r(v307, v239);
														v315 = any(&v314);
														if v315 {
															v319 = bsl_r(v314, add_r(v297, splat(1u32 as u32)), v297);
															(v296, v297) = (v314, v319);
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
												v300 = bic_r(v269, v239);
												v301 = v227;
												v302 = and_r(v300, v301);
												v303 = any(&v302);
												if v303 {
													v322 = ia7afbf987d14e1c2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v322);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v327 = eq64(v255, splat64((0i64 as i64) as u64));
											v328 = bic_r(v300, v327);
											v330 = bsl_r(v328, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v332 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v337 = add64(v278, add64(v332, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
											v338 = v330;
											sta_u32(v337, v300, v338);
											i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v338);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
								v286 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v283), 1);
								v287 = eq64(v255, v264);
								v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
								v291 = and_r(v240, v290);
								v292 = orr_r(v239, v291);
								v293 = bic_r(v240, v292);
								v294 = any(&v293);
								if v294 {
									'b45: {
										v342 = if5947bdbb58436e0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v343 = add_r(splat(5u32 as u32), v342);
										v347 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v343), 4);
										v348 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v347);
										v350 = lt64s(splat64((0i64 as i64) as u64), v255);
										v351 = and_r(v293, v350);
										v352 = any(&v351);
										if v352 {
											(v363, v364) = (v351, splat(0u32 as u32));
											'l44: loop {
												'b58: {
													v365 = any(&v363);
													if v365 {
														v384 = clt_r(v364, v204);
														v385 = and_r(v363, v384);
														v386 = any(&v385);
														if v386 {
															v389 = (words2(v364)[first(&v385) & 7] as u32);
															v390 = icce5ac7e45c1c78f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v76, v137, v140, v143, v146, v205, v149, v104, v199, v389);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v348, v286, v364, v390);
															v392 = bic_r(v385, v292);
															v393 = any(&v392);
															if v393 {
																v397 = bsl_r(v392, add_r(v364, splat(1u32 as u32)), v364);
																(v363, v364) = (v392, v397);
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
												v367 = bic_r(v351, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v367, v348, v286, v204, v255);
												v369 = ((-1i64 as i32) as u32);
												v371 = lda_u64(add64(v348, splat64(600u64 as u64)), v367);
												v376 = add64(v348, add64(v371, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 2]))));
												v377 = (v369 as i32);
												sta_u32(v376, v367, splat(v377 as u32));
												i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v367, v348, v286, splat(v377 as u32));
												v381 = bsl_r(v367, add_r(v286, splat(1u32 as u32)), v286);
												v357 = v381;
												break 'b45;
											}
										} else {
											v357 = v286;
											break 'b45;
										}
									}
									'b60: {
										v359 = lt64s(splat64((0i64 as i64) as u64), v264);
										v360 = and_r(v293, v359);
										v361 = any(&v360);
										if v361 {
											(v404, v405) = (v360, splat(0u32 as u32));
											'l59: loop {
												'b73: {
													v406 = any(&v404);
													if v406 {
														v421 = clt_r(v405, v204);
														v422 = and_r(v404, v421);
														v423 = any(&v422);
														if v423 {
															v426 = (words2(v405)[first(&v422) & 7] as u32);
															v427 = icce5ac7e45c1c78f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v76, v137, v140, v143, v146, v205, v149, v104, v199, v426);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v348, v357, v405, v427);
															v429 = bic_r(v422, v292);
															v430 = any(&v429);
															if v430 {
																v434 = bsl_r(v429, add_r(v405, splat(1u32 as u32)), v405);
																(v404, v405) = (v429, v434);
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
												v408 = bic_r(v360, v292);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, v348, v357, v204, v264);
												v411 = lda_u64(add64(v348, splat64(600u64 as u64)), v408);
												sta_u32(add64(v348, add64(v411, cat_w(mul_r(splat(4u32 as u32), v357), R([vdupq_n_u32(0); 2])))), v408, splat((1i64 as i32) as u32));
												i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v408, v348, v357, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v402 = orr_r(v292, v293);
									v244 = v402;
									break 'b19;
								} else {
									v244 = v292;
									break 'b19;
								}
							} else {
								v244 = v239;
								break 'b19;
							}
						} else {
							v244 = v186;
							break 'b19;
						}
					}
					v245 = bic_r(v187, v244);
					v246 = any(&v245);
					if v246 {
						v438 = ceq_r(v200, splat(268435455u32 as u32));
						v439 = and_r(v245, v438);
						v440 = orr_r(v244, v439);
						v441 = bic_r(v245, v440);
						v442 = any(&v441);
						if v442 {
							'b39: {
								v445 = (((v153 as u64)) as *const u32).read_unaligned();
								v449 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v445 as u32), v104), splat(2u32 as u32))));
								v452 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v441, v449), 1);
								v454 = v452;
								v455 = v227;
								v456 = and_r(v441, v455);
								v457 = (cx.fp as u64).wrapping_add(23584);
								v458 = (((base_on(&v456, (v457 as u64)) as u64)) as *const u32).read_unaligned();
								v460 = and_r(v227, splat(if ((v458 != 0u32)) { u32::MAX } else { 0 }));
								v461 = v460;
								v462 = and_r(v441, v461);
								v463 = any(&v462);
								if v463 {
									v466 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v467 = ia21c04e577b355e5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v462, v76, v137, v140, v143, v146, v205, v149, v104, v199, v466);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v470 = v454;
								v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v473 = and_r(v441, v472);
								v474 = any(&v473);
								if v474 {
									'b61: {
										v476 = (((v206 as u64)) as *const u32).read_unaligned();
										v477 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v476);
										v478 = i36bc72209c75f79e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v479 = mul_r(splat(8u32 as u32), v200);
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(0u32 as u32))));
										{ let i = words2(v482); stj_u32(v473, v174, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32))));
										{ let i = words2(v488); stj_u32(v473, v478, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32))));
										{ let i = words2(v494); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(3u32 as u32))));
										{ let i = words2(v500); stj_u32(v473, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v506 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(4u32 as u32))));
										v508 = add64(splat64(v477 as u64), cat_w(v506, R([vdupq_n_u32(0); 2])));
										v509 = and_r(v473, v461);
										v510 = bic_r(v473, v461);
										v511 = any(&v509);
										if v511 {
											v518 = mul_r(splat(8u32 as u32), v174);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v518, splat(2u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v509, v521), 1);
											v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v518, splat(1u32 as u32))));
											v530 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v509, v527), 1);
											v531 = sub_r(v530, splat(1u32 as u32));
											v532 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v509, 176);
											v534 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v524, v478);
											v535 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v534);
											v537 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v509, 80);
											v539 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v535, v478, v531);
											v540 = lo::<2, 4>(v539);
											v543 = v540;
											break 'b61;
										} else {
											v543 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words2(v506); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), v543), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(5u32 as u32))));
										v550 = add64(splat64(v477 as u64), cat_w(v548, R([vdupq_n_u32(0); 2])));
										{ let i = words2(v548); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(6u32 as u32))));
										{ let i = words2(v555); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v561 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(7u32 as u32))));
										{ let i = words2(v561); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v511 {
											v566 = (((v209 as u64)) as *const u32).read_unaligned();
											v567 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v566);
											v568 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v570 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i3812b86197826e1b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v146, v205, v567, v175, v568, v204, false, orr_r(v570, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v576 = orr_r(v440, v473);
									v514 = v576;
									break 'b55;
								} else {
									v514 = v440;
									break 'b55;
								}
							}
							v515 = bic_r(v441, v514);
							v516 = any(&v515);
							if v516 {
								v578 = add_r(splat(5u32 as u32), v175);
								v582 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v515, v578), 4);
								v583 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v515, v76, v582);
								(v586, v587) = (v515, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v588 = any(&v586);
										if v588 {
											v595 = clt_r(v587, v204);
											v596 = and_r(v586, v595);
											v597 = any(&v596);
											if v597 {
												v600 = (words2(v587)[first(&v596) & 7] as u32);
												v601 = icce5ac7e45c1c78f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v76, v137, v140, v143, v146, v205, v149, v104, v199, v600);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v583, v200, v587, v601);
												v603 = bic_r(v596, v514);
												v604 = any(&v603);
												if v604 {
													v608 = bsl_r(v603, add_r(v587, splat(1u32 as u32)), v587);
													(v586, v587) = (v603, v608);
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
										v590 = and_r(v515, v455);
										v591 = bic_r(v515, v455);
										v592 = any(&v590);
										if v592 {
											v611 = i6e46420c7f0fca2e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v137, v146, v149, v104, v171, v173);
											v612 = i49de5e676f6de084(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v611, v171, v173);
											v615 = v612;
											break 'b86;
										} else {
											v615 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v616 = bsl_r(v591, splat(4294967295u32 as u32), v615);
										if v592 {
											v621 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v616), splat(2u32 as u32))));
											v624 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v590, v621), 1);
											i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v583, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v624), R([vdupq_n_u32(0); 2])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v630 = v470;
										v632 = lda_u64(add64(v583, splat64(600u64 as u64)), v515);
										v637 = add64(v583, add64(v632, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 2]))));
										v638 = v630;
										sta_u32(v637, v515, v638);
										i71d5ef36ad1eff10(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v515, v583, v200, v638);
										v641 = and_r(v515, v461);
										v642 = any(&v641);
										if v642 {
											v644 = (((v209 as u64)) as *const u32).read_unaligned();
											v645 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v644);
											v646 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v647 = i36bc72209c75f79e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v648 = cne_r(v647, splat(4294967295u32 as u32));
											v649 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i15bbdcaef1d9b660(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v146, v205, v645, v175, v646, v204, v648, orr_r(v649, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v657 = and_r(v460, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v470.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v658 = and_r(v515, v657);
									v659 = any(&v658);
									if v659 {
										v661 = (((v209 as u64)) as *const u32).read_unaligned();
										v662 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v661);
										v663 = (((v206 as u64)) as *const u32).read_unaligned();
										v664 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v663);
										v666 = (((v664.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										if4d725fd541e9eb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, splat64(v662 as u64), splat(v666 as u32), v175, v583, v200);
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

/// `k0_pass_keep_inner`, called.
pub(super) unsafe fn i7575b50a1858aa9a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v17: R<2>;
	let mut v50: u32;
	let mut v52: R<2>;
	let mut v66: i64;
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
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: u64;
	let mut v113: u32;
	let mut v114: bool;
	let mut v128: R<2>;
	let mut v125: u32;
	let mut v126: bool;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: u32;
	let mut v141: R<2>;
	let mut v137: u32;
	let mut v139: R<2>;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v142: R<2>;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v229: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v230: bool;
	let mut v183: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v189: u32;
	let mut v190: R<4>;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v232: R<2>;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v256: u32;
	let mut v259: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v265: u64;
	let mut v266: u32;
	let mut v271: u32;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<4>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v224: R<2>;
	let mut v279: bool;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v281: u32;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v301: R<2>;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v334: u32;
	let mut v327: u32;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v349: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v361: u32;
	let mut v359: u32;
	let mut v365: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v373: u64;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v400: u64;
	let mut v402: u32;
	let mut v404: R<2>;
	let mut v405: u32;
	let mut v406: R<4>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v433: R<2>;
	let mut v436: R<4>;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<4>;
	let mut v644: u64;
	let mut v645: u64;
	let mut v456: R<2>;
	let mut v457: R<4>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v465: R<4>;
	let mut v468: R<4>;
	let mut v469: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: bool;
	let mut v500: u32;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u32;
	let mut v510: R<2>;
	let mut v518: u32;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v575: bool;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<4>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v570: R<2>;
	let mut v571: bool;
	let mut v526: R<2>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: bool;
	let mut v641: u32;
	let mut v596: R<4>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v582: R<2>;
	let mut v586: bool;
	let mut v606: R<2>;
	let mut v609: u32;
	let mut v610: R<2>;
	let mut v611: u32;
	let mut v612: R<2>;
	let mut v614: R<4>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v624: R<2>;
	let mut v625: bool;
	let mut v629: u32;
	v17 = k;
	v50 = 0u32;
	v52 = R([vdupq_n_u32(0); 2]);
	v66 = 0i64;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(8704);
	v77 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, a29);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = a29.wrapping_sub(v86);
			v104 = ceq_r(a30, splat(0u32 as u32));
			v105 = and_r(v17, v104);
			v106 = any(&v105);
			if v106 {
				'b8: {
					v108 = a27.wrapping_add(0u64);
					v113 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v114 = (v102 >= v113);
					if v114 {
						v128 = splat(if v114 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v125 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v126 = (v125 != 0u32);
							if v126 {
								v141 = splat(if v126 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v137 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v139 = bsl_r(v105, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
								v141 = v139;
								break 'b13;
							}
						}
						v142 = bsl_r(v105, v141, splat(if v114 { u32::MAX } else { 0 }));
						v128 = v142;
						break 'b8;
					}
				}
				v129 = v128;
				v130 = bic_r(v105, v129);
				v132 = (words2(bsl_r(v130, splat(0u32 as u32), splat(1u32 as u32)))[first(&v105) & 7] as u32);
				(((v108 as u64)) as *mut u32).write_unaligned(v132);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v118 = a27.wrapping_add(0u64);
		v119 = (((v118 as u64)) as *const u32).read_unaligned();
		v120 = (v119 != 0u32);
		if v120 {
			return ;
		} else {
			v146 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v146);
			v149 = (((v147.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v149 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v154 = (((v90.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v154);
					v157 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v158 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v17, v76, v157);
					if v106 {
						(v164, v165, v166, v167, v168) = (v105, splat(0u32 as u32), splat(v50 as u32), splat64(v66 as u64), splat(v50 as u32));
						'l18: loop {
							v169 = any(&v164);
							if v169 {
								v172 = (((v158.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v173 = (v172 as u32);
								v174 = bsl_r(v164, splat(v173 as u32), v166);
								v175 = v173;
								v177 = clt_r(v165, splat(v175 as u32));
								v178 = and_r(v164, v177);
								v179 = any(&v178);
								if v179 {
									'b32: {
										v183 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v165));
										v186 = ld_u64((0u64.wrapping_add((v158 as u64))) as *const u8, ix_on(v178, v183), 1);
										v187 = bsl_w(v178, v186, v167);
										v189 = (words2((lo::<2, 4>(v187)))[first(&v178) & 7] as u32);
										v190 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v178, 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v195 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v197 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words2(iota(0)); stj_u32(v178, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v199 = (l64(v190)[first(&v178) & 7] as u64);
										v200 = iff99ea645e63c1c8(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v178, v155, v189, 0u32, v199);
										v201 = bsl_r(v178, splat(v200 as u32), v168);
										v202 = v200;
										if ((v202 == 4294967295u32)) {
											break 'b32;
										} else {
											if v179 {
												(((v155.wrapping_add(((v202 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
												v214 = v155.wrapping_add(((v202.wrapping_add(8u32) as u64)));
												v215 = v155.wrapping_add(376u64);
												v216 = (((v215 as u64)) as *const u64).read_unaligned();
												(((v214 as u64)) as *mut u32).write_unaligned(((v216 as u32)));
												(((v215 as u64)) as *mut u64).write_unaligned(((v202 as u64)));
												break 'b32;
											} else {
												break 'b32;
											}
										}
									}
									if v179 {
										v224 = bsl_r(v178, add_r(v165, splat(1u32 as u32)), v165);
										(v164, v165, v166, v167, v168) = (v178, v224, v174, v187, v201);
										continue 'l18;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						}
					} else {
						break 'b19;
					}
				}
				(v227, v228, v229) = (v17, 0u32, v52);
				'l22: loop {
					'b31: {
						v230 = any(&v227);
						if v230 {
							v237 = splat(if ((v228 < 8u32)) { u32::MAX } else { 0 });
							v238 = and_r(v227, v237);
							v239 = any(&v238);
							if v239 {
								v246 = (((v147.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v228)) as u64))) as u64)) as *const u32).read_unaligned();
								v248 = splat(if ((v246 == 4294967295u32)) { u32::MAX } else { 0 });
								v249 = and_r(v238, v248);
								v250 = orr_r(v229, v249);
								v251 = bic_r(v238, v250);
								v252 = any(&v251);
								if v252 {
									v256 = if any(&v251) { v228.wrapping_add(1u32) } else { v228 };
									(v227, v228, v229) = (v251, v256, v250);
									continue 'l22;
								} else {
									v232 = v250;
									break 'b31;
								}
							} else {
								v232 = v229;
								break 'b31;
							}
						} else {
							v232 = v229;
							break 'b31;
						}
					}
					v233 = bic_r(v17, v232);
					v234 = any(&v233);
					if v234 {
						v259 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v76 as u64) as *const u8, (v259 as u64) as *mut u8, 176);
						v261 = (((v93 as u64)) as *const u64).read_unaligned();
						v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v233, v259, ((v261 as u32)));
						v265 = (((v263.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v266 = (v265 as u32);
						v271 = (((v147.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v266)) as u64))) as u64)) as *const u32).read_unaligned();
						(v274, v275, v276, v277, v278) = (v233, 0u32, splat64(v66 as u64), splat(v50 as u32), 0u32);
						'l41: loop {
							'b46: {
								v279 = any(&v274);
								if v279 {
									v286 = splat(if ((v275 < v266)) { u32::MAX } else { 0 });
									v287 = and_r(v274, v286);
									v288 = any(&v287);
									if v288 {
										'b51: {
											v291 = add_r(splat(v275 as u32), a30);
											v292 = clt_r(v291, splat(v266 as u32));
											v293 = v292;
											v294 = and_r(v287, v293);
											v295 = any(&v294);
											if v295 {
												v301 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v291), splat(0u32 as u32))));
												v304 = ld_u64((0u64.wrapping_add((v263 as u64))) as *const u8, ix_on(v294, v301), 1);
												v306 = bsl_w(v294, v304, v276);
												v308 = i9f17e24a206568ad(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v294, v155, (lo::<2, 4>(v306)));
												v310 = bsl_r(v294, ceq_r(v308, splat(4294967295u32 as u32)), v292);
												(v313, v314) = (v310, v306);
												break 'b51;
											} else {
												(v313, v314) = (v292, v276);
												break 'b51;
											}
										}
										v315 = v313;
										v316 = and_r(v287, v315);
										v317 = bic_r(v287, v315);
										v319 = bsl_r(v317, splat(0u32 as u32), bsl_r(v316, splat(1u32 as u32), v277));
										v320 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v287, v319, a30, a31, a27);
										v322 = if any(&v287) { v278.wrapping_add(v320) } else { v278 };
										v323 = bic_r(v287, v232);
										v324 = any(&v323);
										if v324 {
											v327 = if any(&v323) { v275.wrapping_add(a31) } else { v275 };
											(v274, v275, v276, v277, v278) = (v323, v327, v314, v319, v322);
											continue 'l41;
										} else {
											v281 = v322;
											break 'b46;
										}
									} else {
										v281 = v278;
										break 'b46;
									}
								} else {
									v281 = v278;
									break 'b46;
								}
							}
							'b52: {
								v282 = and_r(v233, v104);
								v283 = any(&v282);
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned(v281);
									break 'b52;
								} else {
									break 'b52;
								}
							}
							'b57: {
								v334 = (((v118 as u64)) as *const u32).read_unaligned();
								if v283 {
									v337 = i172eeef90af05400(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v282, v155, v334);
									v338 = bsl_r(v282, splat(v337 as u32), splat(0u32 as u32));
									v341 = v338;
									break 'b57;
								} else {
									v341 = splat(0u32 as u32);
									break 'b57;
								}
							}
							'b60: {
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned((words2(v341)[last(&v282)] as u32));
									break 'b60;
								} else {
									break 'b60;
								}
							}
							'b63: {
								v347 = (((v118 as u64)) as *const u32).read_unaligned();
								v349 = i05663a14b073f05b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v155, v334);
								v351 = (((v155.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v352 = (v351 as u32);
								if ((v352 == 0u32)) {
									v361 = 0u32;
									break 'b63;
								} else {
									v359 = (((v155.wrapping_add(((v352.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v361 = v359;
									break 'b63;
								}
							}
							'b66: {
								if ((v349 != v361)) {
									v365 = 32u32.wrapping_add(4u32.wrapping_mul(v349));
									v368 = v365;
									break 'b66;
								} else {
									v368 = 0u32;
									break 'b66;
								}
							}
							'b69: {
								v369 = v155.wrapping_add(352u64);
								v370 = (((v369 as u64)) as *const u64).read_unaligned();
								v371 = 384u64.wrapping_add(v370);
								v373 = v371.wrapping_add(((v368 as u64)));
								v374 = v334.wrapping_sub(v347);
								v378 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v101, 12u32, splat64(v373.wrapping_add((((v374 as u64)).wrapping_mul(64u64))) as u64));
								v379 = v378;
								v380 = bic_r(v233, v379);
								v382 = ifeadf9330d32d62f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, bsl_r(v380, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v283 {
									(((v118 as u64)) as *mut u32).write_unaligned(v382);
									break 'b69;
								} else {
									break 'b69;
								}
							}
							v388 = (((v118 as u64)) as *const u32).read_unaligned();
							if ((v388 == 0u32)) {
								return ;
							} else {
								if v234 {
									'b76: {
										if ((v368 != 0u32)) {
											i1d60ab22a6de6029(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v233, v155, v349, a30, a31);
											break 'b76;
										} else {
											break 'b76;
										}
									}
									v400 = (((v369 as u64)) as *const u64).read_unaligned();
									v402 = 384u32.wrapping_add(((v400 as u32)));
									(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v233, 0u32, splat64(v66 as u64), splat(v50 as u32), splat(0u32 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(v50 as u32), splat(0u32 as u32));
									'l77: loop {
										'b82: {
											v414 = any(&v404);
											if v414 {
												v418 = splat(if ((v405 < v266)) { u32::MAX } else { 0 });
												v419 = and_r(v404, v418);
												v420 = any(&v419);
												if v420 {
													'b87: {
														v423 = add_r(splat(v405 as u32), a30);
														v424 = clt_r(v423, splat(v266 as u32));
														v425 = v424;
														v426 = and_r(v419, v425);
														v427 = any(&v426);
														if v427 {
															v433 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v423), splat(0u32 as u32))));
															v436 = ld_u64((0u64.wrapping_add((v263 as u64))) as *const u8, ix_on(v426, v433), 1);
															v438 = bsl_w(v426, v436, v406);
															v440 = bsl_r(v426, (lo::<2, 4>(v438)), splat(0u32 as u32));
															v441 = i9f17e24a206568ad(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v426, v155, v440);
															v442 = bsl_r(v426, v441, splat(4294967295u32 as u32));
															v444 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v423));
															v447 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v426, v444), 1);
															v448 = bsl_r(v426, v447, splat(0u32 as u32));
															(v451, v452, v453, v454) = (v442, v448, v440, v438);
															break 'b87;
														} else {
															(v451, v452, v453, v454) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v406);
															break 'b87;
														}
													}
													'b93: {
														v456 = and_r(v424, ceq_r(v451, splat(4294967295u32 as u32)));
														v457 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v458 = v456;
														v459 = and_r(v419, v458);
														v460 = bic_r(v419, v458);
														v462 = bsl_r(v460, splat(0u32 as u32), bsl_r(v459, splat(1u32 as u32), v407));
														v463 = fla((cx.fp as u64).wrapping_add(26880), 8);
														i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v462, a30, a31, a27);
														v465 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v419, 8);
														v468 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v469 = fla((cx.fp as u64).wrapping_add(27392), 8);
														i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v419, v452, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v419, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v419, 8);
														v474 = clt_r(v408, splat(v347 as u32));
														v475 = and_r(v419, v474);
														v476 = bic_r(v419, v474);
														v477 = sub_r(splat(v347 as u32), v408);
														v478 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v479 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v481 = clt_r(v477, v479);
														v482 = and_r(v475, v481);
														v483 = bic_r(v475, v481);
														v484 = bsl_r(v482, v477, v409);
														v485 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v486 = bsl_r(v483, v485, v484);
														v488 = bsl_r(v476, splat(0u32 as u32), bsl_r(v475, v486, v410));
														v489 = and_r(v419, v104);
														v490 = any(&v489);
														if v490 {
															(v496, v497) = (v489, splat(0u32 as u32));
															'l92: loop {
																v498 = any(&v496);
																if v498 {
																	v500 = (words2(v488)[first(&v496) & 7] as u32);
																	v502 = clt_r(v497, splat(v500 as u32));
																	v503 = and_r(v496, v502);
																	v504 = any(&v503);
																	if v504 {
																		v507 = v155.wrapping_add(376u64);
																		v508 = (((v507 as u64)) as *const u64).read_unaligned();
																		v509 = (v508 as u32);
																		v510 = add_r(splat(1u32 as u32), v497);
																		{ let i = words2(v510); stj_u32(v503, splat(v509 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v518 = (((v155.wrapping_add(((v509.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v507 as u64)) as *mut u64).write_unaligned(((v518 as u64)));
																		v521 = bic_r(v503, v232);
																		v522 = any(&v521);
																		if v522 {
																			v526 = bsl_r(v521, add_r(v497, splat(1u32 as u32)), v497);
																			(v496, v497) = (v521, v526);
																			continue 'l92;
																		} else {
																			break 'b93;
																		}
																	} else {
																		break 'b93;
																	}
																} else {
																	break 'b93;
																}
															}
														} else {
															break 'b93;
														}
													}
													'b101: {
														if v427 {
															v529 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v530 = add_r(v408, v529);
															v532 = cne_r(v451, splat(4294967295u32 as u32));
															v533 = and_r(v426, v532);
															v534 = bic_r(v426, v532);
															v535 = bsl_r(v533, v451, v411);
															v537 = clt_r(v530, splat(v347 as u32));
															v538 = and_r(v534, v537);
															v539 = bic_r(v534, v537);
															v540 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v541 = add_r(splat(1u32 as u32), v540);
															v545 = ld_u32(base_on(&v538, 0u64.wrapping_add((a28 as u64))), ix_on(v538, v541), 4);
															v546 = bsl_r(v538, v545, v412);
															v550 = bsl_r(v539, add_r(splat(v402 as u32), mul_r(sub_r(v530, splat(v347 as u32)), splat(64u32 as u32))), v546);
															v551 = bsl_r(v534, v550, v535);
															v552 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v553 = add_r(v413, v552);
															v554 = add_r(v551, splat(4u32 as u32));
															{ let i = words2(v554); stj_u32(v426, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v573, v574) = (v426, splat(0u32 as u32));
															'l100: loop {
																'b110: {
																	v575 = any(&v573);
																	if v575 {
																		v589 = clt_r(v574, splat(4u32 as u32));
																		v590 = and_r(v573, v589);
																		v591 = any(&v590);
																		if v591 {
																			v596 = add64(add64(splat64(v155 as u64), cat_w(v551, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																			sta_u16(add64(v596, cat_w(mul_r(splat(2u32 as u32), v574), R([vdupq_n_u32(0); 2]))), v590, splat(0u16 as u32));
																			v601 = bic_r(v590, v232);
																			v602 = any(&v601);
																			if v602 {
																				v606 = bsl_r(v601, add_r(v574, splat(1u32 as u32)), v574);
																				(v573, v574) = (v601, v606);
																				continue 'l100;
																			} else {
																				break 'b110;
																			}
																		} else {
																			break 'b110;
																		}
																	} else {
																		break 'b110;
																	}
																}
																'b116: {
																	v577 = bic_r(v426, v232);
																	v578 = add_r(v551, splat(24u32 as u32));
																	{ let i = words2(v578); stj_u32(v577, splat(8u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v582 = add_r(v551, splat(28u32 as u32));
																	{ let i = words2(v582); stj_u32(v577, splat(0u32 as u32), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v586 = any(&v577);
																	if v586 {
																		v609 = 0u32;
																		'l115: loop {
																			v610 = add_r(v551, splat(32u32 as u32));
																			v611 = 4u32.wrapping_mul(v609);
																			v612 = add_r(v610, splat(v611 as u32));
																			v614 = add64(splat64(v155 as u64), cat_w(v612, R([vdupq_n_u32(0); 2])));
																			v616 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v577, v147, v266, v271, add_r(v553, v452), v609);
																			v617 = ibd61c29152bd4256(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v577, v147, v266, v271, v553, v609);
																			{ let i = words2(v612); stj_u32(v577, sub_r(v616, v617), |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v586 {
																				v629 = v609.wrapping_add(1u32);
																				if v586 {
																					if ((v629 < 8u32)) {
																						v609 = v629;
																						continue 'l115;
																					} else {
																						break 'b116;
																					}
																				} else {
																					break 'b116;
																				}
																			} else {
																				break 'b116;
																			}
																		}
																	} else {
																		break 'b116;
																	}
																}
																{ let i = words2(v551); stj_u32(v577, v453, |j| ((0u64.wrapping_add((v155 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v624 = and_r(v577, v458);
																v625 = any(&v624);
																if v625 {
																	ieb58935cf0f1ad77(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v624, v155, v551);
																	(v560, v561) = (v551, v550);
																	break 'b101;
																} else {
																	(v560, v561) = (v551, v550);
																	break 'b101;
																}
															}
														} else {
															(v560, v561) = (v411, v412);
															break 'b101;
														}
													}
													v562 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v564 = bsl_r(v419, add_r(v408, v562), v408);
													v565 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v566 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v568 = bsl_r(v419, add_r(v413, v566), v413);
													v570 = bic_r(v419, v232);
													v571 = any(&v570);
													if v571 {
														v641 = if any(&v570) { v405.wrapping_add(a31) } else { v405 };
														(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413) = (v570, v641, v454, v462, v564, v486, v488, v560, v561, v568);
														continue 'l77;
													} else {
														break 'b82;
													}
												} else {
													break 'b82;
												}
											} else {
												break 'b82;
											}
										}
										if v283 {
											v644 = v155.wrapping_add(368u64);
											v645 = (((v644 as u64)) as *const u64).read_unaligned();
											(((v644 as u64)) as *mut u64).write_unaligned(v645.wrapping_add(((v334 as u64))));
											if ((v334 > v347)) {
												(((v369 as u64)) as *mut u64).write_unaligned(((v402.wrapping_add(v374.wrapping_mul(64u32)).wrapping_sub(384u32) as u64)));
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
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `rl_cell`, called.
pub(super) unsafe fn i757ecbb5cbec603f(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: u64;
	let mut v72: R<4>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v103: R<4>;
	let mut v107: R<4>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v114: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				v31 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, a3, a4);
						v42 = fla((cx.fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 7] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v41);
							v56 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v43, v41);
							v60 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v42, a4, v31);
					(v50, v51) = (v34, v63);
					break 'b8;
				} else {
					(v50, v51) = (v8, splat64(v10 as u64));
					break 'b8;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				'b15: {
					if v53 {
						(v67, v68) = (0u32, splat64(v10 as u64));
						'l14: loop {
							'b20: {
								v69 = fla((cx.fp as u64).wrapping_add(7168), 32);
								v71 = ((v67 as u64)).wrapping_mul(8u64);
								v72 = add64(v69, splat64(v71 as u64));
								v73 = 11u32.wrapping_add(v67);
								v74 = iaaea363111286775(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a3, a4);
								v75 = fla((cx.fp as u64).wrapping_add(15616), 80);
								v76 = (l64(a0)[first(&v52) & 7] as u64);
								v78 = eq64(a0, splat64(v76 as u64));
								v79 = bic_r(v52, v78);
								v80 = any(&v79);
								if v80 {
									i08b17944268d9a2c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v74);
									v103 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v76, v74);
									v107 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v110 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v75, a4, splat(v73 as u32));
							v111 = bsl_w(v52, v110, v68);
							{ let i = words2(iota(0)); stj_u64(v52, v111, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v71 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v53 {
								v114 = v67.wrapping_add(1u32);
								if v53 {
									if ((v114 < 4u32)) {
										(v67, v68) = (v114, v111);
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
				v88 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
				v89 = fla((cx.fp as u64).wrapping_add(7168), 32);
				v90 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v91 = i5c12e9451c3f04ac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a0, v88, v89, v90);
				v93 = ceq_r(v91, R([vdupq_n_u32(0); 2]));
				v94 = and_r(v52, v93);
				v95 = bsl_w(v94, splat64((0i64 as i64) as u64), v51);
				v96 = orr_r(v50, v94);
				v97 = bic_r(v52, v96);
				v98 = any(&v97);
				if v98 {
					v122 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v123 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v97, a0, v122);
					v124 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v125 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v129 = lda_u32(add64(v123, cat_w(add_r(v125, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v97);
					v131 = bsl_w(v97, cat_w(v129, R([vdupq_n_u32(0); 2])), v95);
					v39 = v131;
					break 'b5;
				} else {
					v39 = v95;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = i76762fc06c27a13a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_digests_items_n`, called.
pub(super) unsafe fn i75992cc32c2e1664(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v46: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v44: u32;
	'b3: {
		v3 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		if820f6151bd697bf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v39 = (((v30 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v41.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `k0_pass_stmts_inner`, called.
pub(super) unsafe fn i75a5b8d56b2b4b92(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v10: R<2>;
	let mut v42: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v110: R<2>;
	let mut v107: u32;
	let mut v108: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v124: R<2>;
	let mut v153: u32;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v175: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v182: u32;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v172: u32;
	let mut v173: u32;
	let mut v205: bool;
	let mut v189: u32;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v233: R<4>;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v248: R<2>;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	v10 = k;
	v42 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(8704);
	v59 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(52224);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, a29);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v84 = a29.wrapping_sub(v68);
			v86 = ceq_r(a30, splat(0u32 as u32));
			v87 = and_r(v10, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v90 = a27.wrapping_add(0u64);
					v95 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v96 = (v84 >= v95);
					if v96 {
						v110 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v107 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v108 = (v107 != 0u32);
							if v108 {
								v123 = splat(if v108 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v119 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v121 = bsl_r(v87, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
								v123 = v121;
								break 'b13;
							}
						}
						v124 = bsl_r(v87, v123, splat(if v96 { u32::MAX } else { 0 }));
						v110 = v124;
						break 'b8;
					}
				}
				v111 = v110;
				v112 = bic_r(v87, v111);
				v114 = (words2(bsl_r(v112, splat(0u32 as u32), splat(1u32 as u32)))[first(&v87) & 7] as u32);
				(((v90 as u64)) as *mut u32).write_unaligned(v114);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v101 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v102 = (v101 != 0u32);
		if v102 {
			return ;
		} else {
			'b16: {
				v128 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v128);
				v130 = (cx.fp as u64).wrapping_add(35328);
				core::ptr::copy((v58 as u64) as *const u8, (v130 as u64) as *mut u8, 176);
				v132 = (((v75 as u64)) as *const u64).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v10, v130, ((v132 as u32)));
				v136 = (((v72.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v58, v136);
				v139 = (((v134.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v140 = (v139 as u32);
				v144 = v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v140)) as u64)));
				v145 = (((v144 as u64)) as *const u32).read_unaligned();
				v148 = 400u32.wrapping_add(4u32.wrapping_mul(v140.wrapping_add(1u32)));
				if ((v145 > 0u32)) {
					v153 = v145;
					break 'b16;
				} else {
					v153 = 1u32;
					break 'b16;
				}
			}
			v157 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v10, v83, 2u32, splat64(((v148.wrapping_add(40u32.wrapping_mul(v153)) as u64)) as u64));
			v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
			v160 = and_r(v10, v159);
			v161 = bic_r(v10, v160);
			v162 = any(&v161);
			if v162 {
				'b23: {
					if v162 {
						if ((0u32 < v84)) {
							(v166, v167) = (0u32, 0u32);
							'l24: loop {
								v172 = (((v129.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
								v173 = v167.wrapping_add(v172);
								if v162 {
									v189 = v166.wrapping_add(1u32);
									if v162 {
										if ((v189 < v84)) {
											(v166, v167) = (v189, v173);
											continue 'l24;
										} else {
											v175 = v173;
											break 'b23;
										}
									} else {
										v175 = v173;
										break 'b23;
									}
								} else {
									v175 = v173;
									break 'b23;
								}
							}
						} else {
							v175 = 0u32;
							break 'b23;
						}
					} else {
						v175 = 0u32;
						break 'b23;
					}
				}
				v176 = fla((cx.fp as u64).wrapping_add(22528), 168);
				v177 = fla((cx.fp as u64).wrapping_add(27904), 168);
				i607663bbedcfcbdf(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v137, v84);
				v179 = fla((cx.fp as u64).wrapping_add(47104), 168);
				cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(47104), &v161, 168);
				cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(27904), &v161, 168);
				v182 = i9cb1736a1eabcfef(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v161, v58, v134, v84);
				(v197, v198, v199, v200, v201, v202, v203, v204) = (v161, splat(0u32 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v175 as u32), splat(v42 as u32), splat(v42 as u32));
				'l25: loop {
					v205 = any(&v197);
					if v205 {
						v208 = clt_r(v198, splat(v182 as u32));
						v209 = and_r(v197, v208);
						v210 = any(&v209);
						if v210 {
							'b38: {
								v213 = add_r(v198, a30);
								v214 = clt_r(v213, splat(v182 as u32));
								v215 = v214;
								v216 = and_r(v209, v215);
								v217 = any(&v216);
								if v217 {
									v220 = ifafc65ca38a01b34(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v216, v176, v213);
									v221 = bsl_r(v216, v220, v214);
									v224 = v221;
									break 'b38;
								} else {
									v224 = v214;
									break 'b38;
								}
							}
							'b41: {
								v225 = fla((cx.fp as u64).wrapping_add(34304), 8);
								v226 = v224;
								v227 = and_r(v209, v226);
								v228 = bic_r(v209, v226);
								v230 = bsl_r(v228, splat(0u32 as u32), bsl_r(v227, splat(1u32 as u32), v199));
								v231 = fla((cx.fp as u64).wrapping_add(34560), 8);
								i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v230, a30, a31, a27);
								v233 = fla((cx.fp as u64).wrapping_add(38400), 8);
								cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(38400), &v209, 8);
								cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(34560), &v209, 8);
								v236 = any(&v227);
								if v236 {
									v238 = bsl_r(v227, splat(v148 as u32), v200);
									v239 = (((v144 as u64)) as *const u32).read_unaligned();
									v240 = bsl_r(v227, splat(v239 as u32), v201);
									v242 = add_r(v238, mul_r(splat(32u32 as u32), v240));
									v243 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v248 = add_r(v242, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v202, v243)), splat(0u32 as u32))));
									{ let i = words2(v248); stj_u32(v227, splat(v84 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v252 = bsl_r(v227, splat(v148 as u32), v203);
									v253 = (((v144 as u64)) as *const u32).read_unaligned();
									v254 = bsl_r(v227, splat(v253 as u32), v204);
									v256 = add_r(v252, mul_r(splat(32u32 as u32), v254));
									v257 = ld_u32(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 8);
									v262 = add_r(v256, mul_r(splat(4u32 as u32), add_r(mul_r(splat(2u32 as u32), add_r(v202, v257)), splat(1u32 as u32))));
									{ let i = words2(v262); stj_u32(v227, v213, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									(v268, v269, v270, v271) = (v238, v240, v252, v254);
									break 'b41;
								} else {
									(v268, v269, v270, v271) = (v200, v201, v203, v204);
									break 'b41;
								}
							}
							v272 = fla((cx.fp as u64).wrapping_add(34308), 8);
							v273 = ld_u32(((cx.fp as u64).wrapping_add(34308)) as *const u8, iota(0), 8);
							v275 = bsl_r(v209, add_r(v202, v273), v202);
							v276 = bic_r(v209, v160);
							v277 = any(&v276);
							if v277 {
								v280 = bsl_r(v276, add_r(v198, splat(a31 as u32)), v198);
								(v197, v198, v199, v200, v201, v202, v203, v204) = (v276, v280, v230, v268, v269, v275, v270, v271);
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
	}
}

/// `semi_change_clear_items_inner`, called.
pub(super) unsafe fn i75d843c971a75ae7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = ifb76c0ca8293a693(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_print`, called.
pub(super) unsafe fn i76004924969418db(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v17: R<4>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v35: R<4>;
	let mut v39: R<2>;
	v1 = k;
	(v12, v13, v14) = (v1, splat(0u32 as u32), splat64(2685821657736338717u64 as u64));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v22 = clt_r(v13, a3);
				v23 = and_r(v12, v22);
				v24 = any(&v23);
				if v24 {
					v30 = lda_u32(add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v23);
					v31 = i1dfd2ae234aaa0ed(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, a1, v30);
					v35 = bsl_w(v23, mul64(eor_r(v14, v31), splat64(15485907386658061715u64 as u64)), v14);
					if v24 {
						v39 = bsl_r(v23, add_r(v13, splat(1u32 as u32)), v13);
						(v12, v13, v14) = (v23, v39, v35);
						continue 'l1;
					} else {
						v17 = v35;
						break 'b6;
					}
				} else {
					v17 = v14;
					break 'b6;
				}
			} else {
				v17 = v14;
				break 'b6;
			}
		}
		return (lo::<2, 4>(shr64(v17, (56u64 as u32) % 64)));
	}
}

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn i763675befab3a46d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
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
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words2(v120)[first(&v61) & 7] != 0);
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
								v143 = i44fec3dbcf7f9029(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_cell`, called.
pub(super) unsafe fn i76762fc06c27a13a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v41: R<4>;
	let mut v43: u32;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: u64;
	let mut v48: R<4>;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v96: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = ie2ceaedc25d7e5f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, a3, a4);
			v27 = fla((cx.fp as u64).wrapping_add(15616), 80);
			i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, a0, v26);
			v29 = fla((cx.fp as u64).wrapping_add(27648), 80);
			cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v23, 80);
			v31 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v23, v27, a4, v20);
			(v34, v35) = (v23, v31);
			break 'b3;
		} else {
			(v34, v35) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b10: {
				if v37 {
					(v43, v44) = (0u32, splat64(v10 as u64));
					'l9: loop {
						v45 = fla((cx.fp as u64).wrapping_add(7168), 32);
						v47 = ((v43 as u64)).wrapping_mul(8u64);
						v48 = add64(v45, splat64(v47 as u64));
						v49 = 11u32.wrapping_add(v43);
						v50 = i15b0aec17bb431b2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, a3, a4);
						v51 = fla((cx.fp as u64).wrapping_add(15616), 80);
						i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, a0, v50);
						v53 = fla((cx.fp as u64).wrapping_add(27648), 80);
						cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v36, 80);
						v55 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v36, v51, a4, splat(v49 as u32));
						v56 = bsl_w(v36, v55, v44);
						{ let i = words2(iota(0)); stj_u64(v36, v56, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v47 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v37 {
							v79 = v43.wrapping_add(1u32);
							if v37 {
								if ((v79 < 4u32)) {
									(v43, v44) = (v79, v56);
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v65 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v36, v62), 1);
			v66 = fla((cx.fp as u64).wrapping_add(7168), 32);
			v67 = fla((cx.fp as u64).wrapping_add(8192), 12);
			v68 = i5c12e9451c3f04ac(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v36, splat64(a0 as u64), v65, v66, v67);
			v70 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
			v71 = and_r(v36, v70);
			v72 = bsl_w(v71, splat64((0i64 as i64) as u64), v35);
			v73 = orr_r(v34, v71);
			v74 = bic_r(v36, v73);
			v75 = any(&v74);
			if v75 {
				v87 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v88 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v74, a0, v87);
				v89 = fla((cx.fp as u64).wrapping_add(8196), 12);
				v90 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v94 = lda_u32(add64(v88, cat_w(add_r(v90, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
				v96 = bsl_w(v74, cat_w(v94, R([vdupq_n_u32(0); 2])), v72);
				v41 = v96;
				break 'b8;
			} else {
				v41 = v72;
				break 'b8;
			}
		} else {
			v41 = v35;
			break 'b8;
		}
	}
	return v41;
}

/// `merge_seal_items_inner`, called.
pub(super) unsafe fn i767e9fb6522196a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_get`, called.
pub(super) unsafe fn i7697ede1aaab7698(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, splat64(((8u32.wrapping_mul(a1) as u64)) as u64))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, splat64(((4u32.wrapping_mul(a1) as u64)) as u64))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i76b7d594be1e1358(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u32;
		v17 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v17, a3, 1u32);
		v19 = lo::<2, 4>(v18);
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
					v49 = (words2(v48)[first(&v43) & 7] as u32);
					v51 = ceq_r(v48, splat(v49 as u32));
					v52 = and_r(v43, v51);
					v53 = (words2(a3)[first(&v52) & 7] as u32);
					v54 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v52, a0, a1, a2, 0u32, v53);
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

/// `order_passes_again`'s chunk of every lane.
pub(super) unsafe fn i76ba13e1ad98f15f(cx: Cx) {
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
	ifb83c02b9e18836f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `docs_of_docs_of_items_inner`, called.
pub(super) unsafe fn i76c749d49fcd191a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: R<4>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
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
								v115 = (words2(v114)[first(&v53) & 7] != 0);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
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
						v140 = (words2(v139)[first(&v53) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

