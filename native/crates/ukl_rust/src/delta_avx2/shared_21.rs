//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55e702958b9c4afe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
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
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<1>;
	let mut v220: u32;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v298: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v445: u32;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: u64;
	let mut v458: u32;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v357: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v319: R<1>;
	let mut v322: R<2>;
	let mut v365: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v506: R<1>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v514: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v543: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v367: R<1>;
	let mut v369: u32;
	let mut v371: R<2>;
	let mut v376: R<2>;
	let mut v377: i32;
	let mut v381: R<1>;
	let mut v406: bool;
	let mut v402: R<1>;
	let mut v548: R<1>;
	let mut v550: R<2>;
	let mut v555: R<1>;
	let mut v561: R<1>;
	let mut v578: R<1>;
	let mut v582: R<1>;
	let mut v583: R<2>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v397: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v566: u32;
	let mut v567: u64;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v588: bool;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v408: R<1>;
	let mut v411: R<2>;
	let mut v576: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v434: R<1>;
	let mut v600: u32;
	let mut v601: R<2>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v608: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v630: R<1>;
	let mut v632: R<2>;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v644: u32;
	let mut v645: u64;
	let mut v646: R<2>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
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
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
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
				v174 = i97146dbc3a816d5f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = idfa923f27bfe9909(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = i0bc2f4c1a9b54129(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = i9122962971a46edb(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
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
									v255 = cat_w(v254, R([vdupq_n_u32(0); 1]));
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
										v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, splat(0u32 as u32));
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(v297, v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = (words1(v297)[first(&v307) & 7] as u32);
														v312 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v311);
														id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, v297, v312);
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
													v322 = i4cad2b5c1e560f81(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v322);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v327 = eq64(v255, splat64((0i64 as i64) as u64));
											v328 = bic_r(v300, v327);
											v330 = bsl_r(v328, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v332 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v337 = add64(v278, add64(v332, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v338 = v330;
											sta_u32(v337, v300, v338);
											id4186647dbf62dc3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v338);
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
										v342 = i45bab30f158c3141(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v343 = add_r(splat(5u32 as u32), v342);
										v347 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v343), 4);
										v348 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v347);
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
															v389 = (words1(v364)[first(&v385) & 7] as u32);
															v390 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v76, v137, v140, v143, v146, v205, v149, v104, v199, v389);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v385, v348, v286, v364, v390);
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
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v367, v348, v286, v204, v255);
												v369 = ((-1i64 as i32) as u32);
												v371 = lda_u64(add64(v348, splat64(600u64 as u64)), v367);
												v376 = add64(v348, add64(v371, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 1]))));
												v377 = (v369 as i32);
												sta_u32(v376, v367, splat(v377 as u32));
												id4186647dbf62dc3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v367, v348, v286, splat(v377 as u32));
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
															v426 = (words1(v405)[first(&v422) & 7] as u32);
															v427 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v76, v137, v140, v143, v146, v205, v149, v104, v199, v426);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v422, v348, v357, v405, v427);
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
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, v348, v357, v204, v264);
												v411 = lda_u64(add64(v348, splat64(600u64 as u64)), v408);
												sta_u32(add64(v348, add64(v411, cat_w(mul_r(splat(4u32 as u32), v357), R([vdupq_n_u32(0); 1])))), v408, splat((1i64 as i32) as u32));
												id4186647dbf62dc3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v408, v348, v357, splat((1i64 as i32) as u32));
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
									v467 = i9d184ac63162fe2c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v462, v76, v137, v140, v143, v146, v205, v149, v104, v199, v466);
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
										v477 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v476);
										v478 = i562e909757ed252d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v473, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v479 = mul_r(splat(8u32 as u32), v200);
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(0u32 as u32))));
										{ let i = words1(v482); stj_u32(v473, v174, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32))));
										{ let i = words1(v488); stj_u32(v473, v478, |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32))));
										{ let i = words1(v494); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(3u32 as u32))));
										{ let i = words1(v500); stj_u32(v473, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v506 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(4u32 as u32))));
										v508 = add64(splat64(v477 as u64), cat_w(v506, R([vdupq_n_u32(0); 1])));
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
											v534 = ib769e8aaef3388b2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v524, v478);
											v535 = fla((cx.fp as u64).wrapping_add(39168), 80);
											i31453eb93664cd96(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v532, v534);
											v537 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v509, 80);
											v539 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v509, v535, v478, v531);
											v540 = lo::<1, 2>(v539);
											v543 = v540;
											break 'b61;
										} else {
											v543 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v506); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), v543), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(5u32 as u32))));
										v550 = add64(splat64(v477 as u64), cat_w(v548, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v548); stj_u32(v473, bsl_r(v510, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(6u32 as u32))));
										{ let i = words1(v555); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v561 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(7u32 as u32))));
										{ let i = words1(v561); stj_u32(v473, splat(0u32 as u32), |j| ((0u64.wrapping_add((v477 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v511 {
											v566 = (((v209 as u64)) as *const u32).read_unaligned();
											v567 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v566);
											v568 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v570 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											iedffc59bb868846a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v146, v205, v567, v175, v568, v204, false, orr_r(v570, add_r(v200, splat(1u32 as u32))));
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
								v583 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v515, v76, v582);
								(v586, v587) = (v515, splat(0u32 as u32));
								'l70: loop {
									'b81: {
										v588 = any(&v586);
										if v588 {
											v595 = clt_r(v587, v204);
											v596 = and_r(v586, v595);
											v597 = any(&v596);
											if v597 {
												v600 = (words1(v587)[first(&v596) & 7] as u32);
												v601 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v76, v137, v140, v143, v146, v205, v149, v104, v199, v600);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v596, v583, v200, v587, v601);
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
											v611 = ib6656c89c59325e9(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v137, v146, v149, v104, v171, v173);
											v612 = i481f067ca697d43f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v611, v171, v173);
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
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v583, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v624), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v630 = v470;
										v632 = lda_u64(add64(v583, splat64(600u64 as u64)), v515);
										v637 = add64(v583, add64(v632, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v638 = v630;
										sta_u32(v637, v515, v638);
										id4186647dbf62dc3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v515, v583, v200, v638);
										v641 = and_r(v515, v461);
										v642 = any(&v641);
										if v642 {
											v644 = (((v209 as u64)) as *const u32).read_unaligned();
											v645 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v644);
											v646 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v647 = i562e909757ed252d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v648 = cne_r(v647, splat(4294967295u32 as u32));
											v649 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											id94bc019d05e5b30(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v641, v76, v146, v205, v645, v175, v646, v204, v648, orr_r(v649, add_r(v200, splat(1u32 as u32))));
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
										v662 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v661);
										v663 = (((v206 as u64)) as *const u32).read_unaligned();
										v664 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, v76, v663);
										v666 = (((v664.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i9e4bd50731ce14f7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v658, splat64(v662 as u64), splat(v666 as u32), v175, v583, v200);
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

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55e8d7c29b8adc04(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
									v68 = ie43981d18c61917b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v50, a2);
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
						v107 = i7a55efb7d6a603fa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a2, v106);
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
										v132 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v126, a1, v131, v106);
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
												v162 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v158, a1, v144, v106);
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
											v172 = ie43981d18c61917b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v169, a0, a1, v144, a2);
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
									v210 = i7a55efb7d6a603fa(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, a0, a2, v208);
									v212 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, v203, 0u32, v189, v210);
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
						v194 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v114, v193, 0u32, 0u32, v192);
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
										v245 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, v241, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v233, (32u64 as u32) % 64))), v223));
										v246 = ie43981d18c61917b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, a0, a1, v245, a2);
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

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55f48236d0c81a9c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v231: R<2>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, true);
				v113 = fla((cx.fp as u64).wrapping_add(116736), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(116736), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(100352), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(100352), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ic2a0b31d51abf091(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					i64a8a3ed051b944f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v148, v110, v116, v129, v128, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(99328), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(99336), 16);
					v172 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(99340), 16);
					v176 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					{ let i = words1(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					cpyb((cx.fp as u64).wrapping_add(99840), (cx.fp as u64).wrapping_add(99328), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = i9b1e71ac5d1b60b3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(44800), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(112640), 216);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(51712), 216);
			ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(67584), 472);
				if94b4519b10eb8ef(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110, v128);
				v221 = fla((cx.fp as u64).wrapping_add(134144), 472);
				cpyb((cx.fp as u64).wrapping_add(67584), (cx.fp as u64).wrapping_add(134144), &v213, 472);
				v223 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i507a43b4cda9d790(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v129, v219, v128);
				v225 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v213, 280);
				v227 = fla((cx.fp as u64).wrapping_add(82688), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(82688), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(89600), 216);
				ibbdc79410d703dd3(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = iee3c659fd17cf31d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5600ab288befa238(cx: Cx) {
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
	ic8adccfbb0735e04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i562e909757ed252d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i8907e0cbd7321ad6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5636e89df9a7d55d(cx: Cx) {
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
	ie2a218b98d7c0402(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56546287f6dcba99(cx: Cx) {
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
	i449476bf66299695(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i566a862c6b305ae4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<1>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v136: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(7936);
	v81 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ice7e62389eb2b8cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if37bec4321cb163c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5679411093dedeba(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v26: u64;
	let mut v32: u64;
	let mut v30: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v50: R<1>;
	let mut v51: i64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v76: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: u64;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: u64;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v233: R<1>;
	let mut v129: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v130: u64;
	let mut v150: bool;
	let mut v137: u32;
	let mut v152: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: bool;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v230: R<1>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v201: R<1>;
	let mut v202: u64;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	'b3: {
		v9 = k;
		v13 = 0u64;
		v15 = 0u32;
		v26 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v26)) {
			v32 = a2;
			break 'b3;
		} else {
			v30 = (((a0 as u64)) as *const u64).read_unaligned();
			v32 = v30;
			break 'b3;
		}
	}
	if ((v32 == 0u64)) {
		return ;
	} else {
		v37 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, 0u64, 0u32, a1);
		v39 = v37;
		v41 = lo::<1, 2>(shr64(v39, (56u64 as u32) % 64));
		v43 = orr_r(shl64(v39, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v45, v46, v47) = (v9, v43, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v48 = any(&v45);
				if v48 {
					v63 = eq64(and_r(v46, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v64 = and_r(v45, v63);
					v65 = any(&v64);
					if v65 {
						v69 = bsl_w(v64, shl64(v46, (1u64 as u32) % 64), v46);
						v71 = bsl_r(v64, add_r(v47, splat(1u32 as u32)), v47);
						(v45, v46, v47) = (v64, v69, v71);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v50 = add_r(v47, splat(1u32 as u32));
			v51 = (v32 as i64);
			ife6c623e706fd671(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, v37, v51.wrapping_neg());
			v54 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v54.wrapping_sub(v32));
			v57 = a0.wrapping_add(8u64);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			if ((v58 == 2u64)) {
				i9a0993fc7d77f0c4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
				return ;
			} else {
				v76 = (((v57 as u64)) as *const u64).read_unaligned();
				if ((v76 == 1u64)) {
					iccaa42c337303e52(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v32);
					return ;
				} else {
					v81 = (((v57 as u64)) as *const u64).read_unaligned();
					if ((v81 == 0u64)) {
						v84 = ia0a41ecb1aae32ea(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v9, a0, a1, v51);
						v86 = ne64(v84, splat64((0i64 as i64) as u64));
						v87 = and_r(v9, v86);
						v88 = bic_r(v9, v87);
						v89 = any(&v88);
						if v89 {
							'b25: {
								if v89 {
									v129 = 0u32;
									'l24: loop {
										v130 = a0.wrapping_add(80u64);
										(((v130.wrapping_add(((v129 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v89 {
											v137 = v129.wrapping_add(1u32);
											if v89 {
												if ((v137 < 256u32)) {
													v129 = v137;
													continue 'l24;
												} else {
													(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
													break 'b25;
												}
											} else {
												(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
												break 'b25;
											}
										} else {
											(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
											break 'b25;
										}
									}
								} else {
									(v145, v146, v147, v148, v149) = (v88, splat(0u32 as u32), splat64(v13 as u64), splat(v15 as u32), splat(v15 as u32));
									break 'b25;
								}
							}
							'l25: loop {
								v150 = any(&v145);
								if v150 {
									v152 = cat_w(v146, R([vdupq_n_u32(0); 1]));
									v154 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
									v156 = lt64(v152, splat64(v154 as u64));
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										'b39: {
											v161 = a0.wrapping_add(1360u64);
											v164 = add64(splat64(v161 as u64), mul64(cat_w(v146, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
											v166 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v157, v146), 16);
											v168 = ge64s(splat64((0i64 as i64) as u64), v166);
											v169 = and_r(v157, v168);
											v170 = bic_r(v157, v169);
											v171 = bic_r(v170, v87);
											v172 = any(&v171);
											if v172 {
												v176 = ld_u64((0u64.wrapping_add((v161 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v171, v146), 16);
												v178 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v171, 0u64, 0u32, v176);
												v179 = bsl_w(v171, v178, v147);
												v181 = v179;
												v184 = bsl_r(v171, (lo::<1, 2>(shr64(v181, (56u64 as u32) % 64))), v148);
												v186 = orr_r(shl64(v181, (8u64 as u32) % 64), splat64(128u64 as u64));
												(v195, v196, v197) = (v171, v186, splat(0u32 as u32));
												'l38: loop {
													'b46: {
														v198 = any(&v195);
														if v198 {
															v214 = eq64(and_r(v196, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
															v215 = and_r(v195, v214);
															v216 = any(&v215);
															if v216 {
																v220 = bsl_w(v215, shl64(v196, (1u64 as u32) % 64), v196);
																v222 = bsl_r(v215, add_r(v197, splat(1u32 as u32)), v197);
																(v195, v196, v197) = (v215, v220, v222);
																continue 'l38;
															} else {
																break 'b46;
															}
														} else {
															break 'b46;
														}
													}
													v201 = bsl_r(v171, add_r(v197, splat(1u32 as u32)), v149);
													v202 = a0.wrapping_add(80u64);
													v204 = add64(splat64(v202 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
													v205 = ld_u8((0u64.wrapping_add((v202 as u64))) as *const u8, ix_on(v171, v184), 1);
													v208 = cgt_r(v201, v205);
													v209 = and_r(v171, v208);
													v210 = any(&v209);
													if v210 {
														{ let i = words1(v184); stj_u8(v209, and_r(v201, splat(0xff)), |j| ((0u64.wrapping_add((v202 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													} else {
														(v189, v190, v191) = (v179, v184, v201);
														break 'b39;
													}
												}
											} else {
												(v189, v190, v191) = (v147, v148, v149);
												break 'b39;
											}
										}
										v192 = bic_r(v157, v87);
										v193 = any(&v192);
										if v193 {
											v230 = bsl_r(v192, add_r(v146, splat(1u32 as u32)), v146);
											(v145, v146, v147, v148, v149) = (v192, v230, v189, v190, v191);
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
					} else {
						v91 = mul_r(v41, splat(32u32 as u32));
						v93 = clt_r(v50, splat(32u32 as u32));
						v94 = bic_r(v9, v93);
						v95 = bsl_r(v94, splat(32u32 as u32), v50);
						v97 = sub_r(add_r(v91, v95), splat(1u32 as u32));
						v98 = a0.wrapping_add(51536u64);
						v101 = add64(splat64(v98 as u64), mul64(cat_w(v97, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v102 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v103 = (v32 as u32);
						v105 = cgt_r(v102, splat(v103 as u32));
						v106 = and_r(v9, v105);
						v107 = bic_r(v9, v105);
						v108 = ld_u32(base_on(&v106, 0u64.wrapping_add((v98 as u64))), ix_on(v106, v97), 4);
						{ let i = words1(v97); stj_u32(v9, bsl_r(v107, splat(0u32 as u32), sub_r(v108, splat(v103 as u32))), |j| ((0u64.wrapping_add((v98 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v112 = ld_u32((0u64.wrapping_add((v98 as u64))) as *const u8, ix_on(v9, v97), 4);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = v113;
						v115 = and_r(v9, v114);
						v116 = a0.wrapping_add(80u64);
						v118 = add64(splat64(v116 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
						v119 = ld_u8(base_on(&v115, 0u64.wrapping_add((v116 as u64))), ix_on(v115, v41), 1);
						v123 = and_r(v113, cge_r(v95, v119));
						v124 = and_r(v9, v123);
						v125 = any(&v124);
						if v125 {
							v233 = i6d3f9cee8995952f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v124, a0, v41);
							{ let i = words1(v41); stj_u8(v124, v233, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `chains_place_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5679e9e69e52e926(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(52736);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v113 = (cx.fp as u64).wrapping_add(26624);
			i798404389f09bf9b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v100, v53, v70);
			v115 = (cx.fp as u64).wrapping_add(50176);
			core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
			core::ptr::copy((v113 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
			v119 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v100, v53, v119);
			v122 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v81));
			v125 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v100, v122), 1);
			v126 = add_r(v122, splat(4u32 as u32));
			v129 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v100, v126), 1);
			v131 = (((v120.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			(v134, v135, v136) = (v100, splat(0u32 as u32), v99);
			'l11: loop {
				v137 = any(&v134);
				if v137 {
					v140 = clt_r(v135, v129);
					v141 = and_r(v134, v140);
					v142 = any(&v141);
					if v142 {
						'b18: {
							v147 = add_r(splat(v131 as u32), mul_r(splat(4u32 as u32), add_r(v125, v135)));
							v150 = ld_u32((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v141, v147), 1);
							v151 = (words1(v135)[first(&v141) & 7] as u32);
							v152 = i5c8fdc5d8c9088c6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v141, v112, v120, v81, v151, v150);
							v154 = cne_r(v152, splat(0u32 as u32));
							v155 = and_r(v141, v154);
							v156 = any(&v155);
							if v156 {
								v159 = add_r(v122, splat(12u32 as u32));
								{ let i = words1(v159); stj_u32(v155, v152, |j| ((0u64.wrapping_add((v120 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v163 = orr_r(v136, v155);
								v166 = v163;
								break 'b18;
							} else {
								v166 = v136;
								break 'b18;
							}
						}
						v167 = bic_r(v141, v166);
						v168 = any(&v167);
						if v168 {
							v171 = bsl_r(v167, add_r(v135, splat(1u32 as u32)), v135);
							(v134, v135, v136) = (v167, v171, v166);
							continue 'l11;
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

/// `enc_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57133587d8f5a6f6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v8 = 0i64;
		v9 = a3;
		v10 = and_r(v1, v9);
		v11 = lda_u32(a1, v10);
		v14 = and_r(a3, ceq_r(v11, splat(0u32 as u32)));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v14);
		v17 = any(&v15);
		if v17 {
			v20 = lda_u32(add64(a1, splat64(16u64 as u64)), v15);
			v22 = if00493f88ce32cec(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v15, a0, add_r(v20, splat(a2 as u32)), 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat64(v8 as u64);
			break 'b3;
		}
	}
	return bsl_w(v16, splat64((0i64 as i64) as u64), v25);
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i57510f79882d5c92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v42: bool;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v35 = 0u32;
	v42 = false;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					(v74, v75, v76, v77) = (0u32, splat(if v42 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v57, v117, v75);
								v119 = (words1(v118)[first(&v57) & 7] != 0);
								v121 = bsl_r(v57, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v57, v107);
							if v109 {
								v136 = a2.wrapping_add(((v74.wrapping_mul(v47) as u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v108, 176);
								v139 = (l64(v137)[first(&v108) & 7] as u64);
								v140 = ic7299882d5c7787c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v139, v136);
								v141 = bsl_r(v108, splat(v140 as u32), v76);
								v142 = v140;
								v143 = bsl_r(v108, splat(v142 as u32), v77);
								(v146, v147) = (v143, v141);
								break 'b25;
							} else {
								(v146, v147) = (v77, v76);
								break 'b25;
							}
						}
						v148 = bsl_r(v132, splat(0u32 as u32), v146);
						v149 = (words1(v148)[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v84, a3, v149);
						if v58 {
							v152 = v74.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									(v74, v75, v76, v77) = (v152, v106, v147, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

