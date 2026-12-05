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
pub(super) unsafe fn ie03dbc507c7484c6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u32;
	let mut v88: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: u32;
	let mut v190: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v213: u32;
	let mut v215: R<1>;
	let mut v217: u32;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v293: R<1>;
	let mut v294: u32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v295: bool;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v436: u32;
	let mut v440: R<1>;
	let mut v443: R<1>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v358: R<1>;
	let mut v359: u32;
	let mut v352: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v314: u32;
	let mut v317: R<2>;
	let mut v360: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v463: u32;
	let mut v464: u64;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v475: R<1>;
	let mut v481: R<1>;
	let mut v487: R<1>;
	let mut v493: R<1>;
	let mut v495: R<2>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v501: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v327: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v397: R<1>;
	let mut v398: u32;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<2>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v384: R<2>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v362: R<1>;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v371: R<2>;
	let mut v372: i32;
	let mut v376: R<1>;
	let mut v399: bool;
	let mut v395: R<1>;
	let mut v535: R<1>;
	let mut v537: R<2>;
	let mut v542: R<1>;
	let mut v548: R<1>;
	let mut v565: R<1>;
	let mut v569: R<1>;
	let mut v570: R<2>;
	let mut v573: R<1>;
	let mut v574: u32;
	let mut v390: u32;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v553: u32;
	let mut v554: u64;
	let mut v555: R<2>;
	let mut v557: R<1>;
	let mut v575: bool;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v401: R<1>;
	let mut v404: R<2>;
	let mut v563: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v425: u32;
	let mut v588: R<2>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: bool;
	let mut v594: u32;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v616: R<1>;
	let mut v618: R<2>;
	let mut v623: R<2>;
	let mut v624: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v630: u32;
	let mut v631: u64;
	let mut v632: R<2>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v647: u32;
	let mut v648: u64;
	let mut v649: u32;
	let mut v650: u64;
	let mut v652: u32;
	v13 = k;
	v43 = 0u32;
	v74 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3 as u64)) as *const u32).read_unaligned();
	v78 = (cx.fp as u64).wrapping_add(7936);
	v79 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v81 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v81 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	core::ptr::copy((v79 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	v84 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v84 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v88 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v84);
			v92 = a1.wrapping_add((((v84.wrapping_mul(v74) as u64)).wrapping_mul(4u64)));
			v95 = a2.wrapping_add(((v84.wrapping_mul(v76) as u64)));
			v101 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v88).wrapping_mul(16u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v77) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v13, v125);
			v127 = bic_r(v13, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v92.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v131);
				v134 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v134);
				v137 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v137);
				v140 = (((v92.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v140);
				v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v143);
				v146 = (((v92.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v127, v78, v146);
				v148 = v144.wrapping_add(324u64);
				v149 = (((v148 as u64)) as *const u32).read_unaligned();
				v153 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v149 as u32), v118), splat(3u32 as u32))));
				v156 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v127, v153), 1);
				v159 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v156.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v160 = and_r(v127, v159);
				v161 = orr_r(v126, v160);
				v162 = bic_r(v127, v161);
				v163 = any(&v162);
				if v163 {
					v166 = (((v95 as u64)) as *const u32).read_unaligned();
					v168 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = i4597e5d80bf26aaa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v162, v132, v141, v144, v118, v166);
					v170 = ic6d621e58bf38cf0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v162, v132, v141, v144, v118, v166, v168);
					v171 = cne_r(v170, splat(4294967295u32 as u32));
					v173 = and_r(v171, cne_r(v170, splat(4294967294u32 as u32)));
					v175 = and_r(v173, cne_r(v170, splat(4294967293u32 as u32)));
					v179 = ceq_r(and_r(v175, cne_r(v170, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v180 = and_r(v162, v179);
					v181 = orr_r(v161, v180);
					v182 = bic_r(v162, v181);
					v183 = any(&v182);
					if v183 {
						'b18: {
							v186 = (((v148 as u64)) as *const u32).read_unaligned();
							v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), v118), splat(0u32 as u32))));
							v193 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v182, v190), 1);
							v194 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v132, v193, v166);
							v195 = and_r(v156, splat(268435455u32 as u32));
							v196 = add_r(v194, splat(8u32 as u32));
							v199 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v182, v196), 1);
							v200 = (cx.fp as u64).wrapping_add(23552);
							v201 = v92.wrapping_add(56u64);
							v202 = (((v201 as u64)) as *const u32).read_unaligned();
							v203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v78, v202);
							v204 = v92.wrapping_add(60u64);
							v205 = (((v204 as u64)) as *const u32).read_unaligned();
							v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v78, v205);
							v207 = (cx.fp as u64).wrapping_add(25088);
							i94b3c83de56f43d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v92, v203, v206, 5u32, v168, 2u32);
							v209 = (cx.fp as u64).wrapping_add(35840);
							core::ptr::copy((v209 as u64) as *const u8, (v207 as u64) as *mut u8, 48);
							core::ptr::copy((v207 as u64) as *const u8, (v200 as u64) as *mut u8, 48);
							v213 = (((v207.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							v215 = add_r(splat(v168.wrapping_mul(8u32) as u32), v170);
							v217 = (((v141.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v220 = add_r(add_r(splat(v217 as u32), mul_r(splat(128u32 as u32), v215)), splat(8u32 as u32));
							v223 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v182, v220), 1);
							v224 = cne_r(v223, splat(0u32 as u32));
							v225 = i701481a6841ab081(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v182, v132, v141, v144, v118, v166);
							v227 = cne_r(v225, splat(4294967295u32 as u32));
							v228 = and_r(v182, v227);
							v229 = any(&v228);
							if v229 {
								v232 = i15c6c6895bf96de8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v228, v78, v132, v135, v138, v141, v200, v144, v147, v118, v166, v168);
								v234 = ceq_r(v232, splat(4294967295u32 as u32));
								v235 = and_r(v228, v234);
								v236 = orr_r(v181, v235);
								v237 = bic_r(v228, v236);
								v238 = any(&v237);
								if v238 {
									'b24: {
										v245 = mul_r(splat(4u32 as u32), v232);
										v248 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(2u32 as u32))));
										v251 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v248), 1);
										v252 = cat_w(v251, R([vdupq_n_u32(0); 1]));
										v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(1u32 as u32))));
										v258 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v255), 1);
										v261 = add64(v252, sx64(v258));
										v262 = cne_r(v195, splat(268435455u32 as u32));
										v265 = and_r(v262, cne_r(v195, splat(268435454u32 as u32)));
										v266 = and_r(v237, v265);
										v267 = any(&v266);
										if v267 {
											v270 = add_r(splat(5u32 as u32), v170);
											v274 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v266, v270), 4);
											v275 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v266, v78, v274);
											(v293, v294) = (v266, 0u32);
											'l23: loop {
												'b35: {
													v295 = any(&v293);
													if v295 {
														v303 = clt_r(splat(v294 as u32), v199);
														v304 = and_r(v293, v303);
														v305 = any(&v304);
														if v305 {
															v308 = ie54044eb2bd4b309(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v304, v78, v132, v135, v138, v141, v200, v144, v118, v194, v294);
															iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v304, v275, v195, splat(v294 as u32), v308);
															v310 = bic_r(v304, v236);
															v311 = any(&v310);
															if v311 {
																v314 = v294.wrapping_add(1u32);
																(v293, v294) = (v310, v314);
																continue 'l23;
															} else {
																break 'b35;
															}
														} else {
															break 'b35;
														}
													} else {
														break 'b35;
													}
												}
												'b47: {
													v297 = bic_r(v266, v236);
													v298 = v224;
													v299 = and_r(v297, v298);
													v300 = any(&v299);
													if v300 {
														v317 = i1d4f15e04b455475(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v299, v78, v132, v141, v200, v144, v118);
														iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v299, v275, v195, v199, v317);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v322 = eq64(v252, splat64((0i64 as i64) as u64));
												v323 = bic_r(v297, v322);
												v325 = bsl_r(v323, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v327 = lda_u64(add64(v275, splat64(600u64 as u64)), v297);
												v332 = add64(v275, add64(v327, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
												v333 = v325;
												sta_u32(v332, v297, v333);
												if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v297, v275, v195, v333);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v280 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v245, splat(3u32 as u32))));
									v283 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v237, v280), 1);
									v284 = eq64(v252, v261);
									v287 = orr_r(v284, ceq_r(v283, splat(268435455u32 as u32)));
									v288 = and_r(v237, v287);
									v289 = orr_r(v236, v288);
									v290 = bic_r(v237, v289);
									v291 = any(&v290);
									if v291 {
										'b44: {
											v337 = id2baf2ee94f974f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v290, v132, v141, v144, v118, v166);
											v338 = add_r(splat(5u32 as u32), v337);
											v342 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v290, v338), 4);
											v343 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v290, v78, v342);
											v345 = lt64s(splat64((0i64 as i64) as u64), v252);
											v346 = and_r(v290, v345);
											v347 = any(&v346);
											if v347 {
												(v358, v359) = (v346, 0u32);
												'l43: loop {
													'b57: {
														v360 = any(&v358);
														if v360 {
															v379 = clt_r(splat(v359 as u32), v199);
															v380 = and_r(v358, v379);
															v381 = any(&v380);
															if v381 {
																v384 = ie54044eb2bd4b309(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v380, v78, v132, v135, v138, v141, v200, v144, v118, v194, v359);
																iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v380, v343, v283, splat(v359 as u32), v384);
																v386 = bic_r(v380, v289);
																v387 = any(&v386);
																if v387 {
																	v390 = v359.wrapping_add(1u32);
																	(v358, v359) = (v386, v390);
																	continue 'l43;
																} else {
																	break 'b57;
																}
															} else {
																break 'b57;
															}
														} else {
															break 'b57;
														}
													}
													v362 = bic_r(v346, v289);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v362, v343, v283, v199, v252);
													v364 = ((-1i64 as i32) as u32);
													v366 = lda_u64(add64(v343, splat64(600u64 as u64)), v362);
													v371 = add64(v343, add64(v366, cat_w(mul_r(splat(4u32 as u32), v283), R([vdupq_n_u32(0); 1]))));
													v372 = (v364 as i32);
													sta_u32(v371, v362, splat(v372 as u32));
													if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v362, v343, v283, splat(v372 as u32));
													v376 = bsl_r(v362, add_r(v283, splat(1u32 as u32)), v283);
													v352 = v376;
													break 'b44;
												}
											} else {
												v352 = v283;
												break 'b44;
											}
										}
										'b59: {
											v354 = lt64s(splat64((0i64 as i64) as u64), v261);
											v355 = and_r(v290, v354);
											v356 = any(&v355);
											if v356 {
												(v397, v398) = (v355, 0u32);
												'l58: loop {
													'b72: {
														v399 = any(&v397);
														if v399 {
															v414 = clt_r(splat(v398 as u32), v199);
															v415 = and_r(v397, v414);
															v416 = any(&v415);
															if v416 {
																v419 = ie54044eb2bd4b309(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v415, v78, v132, v135, v138, v141, v200, v144, v118, v194, v398);
																iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v415, v343, v352, splat(v398 as u32), v419);
																v421 = bic_r(v415, v289);
																v422 = any(&v421);
																if v422 {
																	v425 = v398.wrapping_add(1u32);
																	(v397, v398) = (v421, v425);
																	continue 'l58;
																} else {
																	break 'b72;
																}
															} else {
																break 'b72;
															}
														} else {
															break 'b72;
														}
													}
													v401 = bic_r(v355, v289);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v401, v343, v352, v199, v261);
													v404 = lda_u64(add64(v343, splat64(600u64 as u64)), v401);
													sta_u32(add64(v343, add64(v404, cat_w(mul_r(splat(4u32 as u32), v352), R([vdupq_n_u32(0); 1])))), v401, splat((1i64 as i32) as u32));
													if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v401, v343, v352, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v395 = orr_r(v289, v290);
										v241 = v395;
										break 'b18;
									} else {
										v241 = v289;
										break 'b18;
									}
								} else {
									v241 = v236;
									break 'b18;
								}
							} else {
								v241 = v181;
								break 'b18;
							}
						}
						v242 = bic_r(v182, v241);
						v243 = any(&v242);
						if v243 {
							v429 = ceq_r(v195, splat(268435455u32 as u32));
							v430 = and_r(v242, v429);
							v431 = orr_r(v241, v430);
							v432 = bic_r(v242, v431);
							v433 = any(&v432);
							if v433 {
								'b38: {
									v436 = (((v148 as u64)) as *const u32).read_unaligned();
									v440 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v436 as u32), v118), splat(2u32 as u32))));
									v443 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v432, v440), 1);
									v445 = v443;
									v447 = and_r(v224, splat(if ((v213 != 0u32)) { u32::MAX } else { 0 }));
									v448 = v447;
									v449 = and_r(v432, v448);
									v450 = any(&v449);
									if v450 {
										v453 = fla((cx.fp as u64).wrapping_add(27392), 128);
										v454 = ib0cebf7332e133a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v449, v78, v132, v135, v138, v141, v200, v144, v118, v194, v453);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v457 = v445;
									v459 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v457.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v460 = and_r(v432, v459);
									v461 = any(&v460);
									if v461 {
										'b60: {
											v463 = (((v201 as u64)) as *const u32).read_unaligned();
											v464 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v460, v78, v463);
											v465 = i4d978ae616577ecd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v460, v78, v132, v135, v138, v141, v200, v144, v118, v194, v169);
											v466 = mul_r(splat(8u32 as u32), v195);
											v469 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(0u32 as u32))));
											{ let i = words1(v469); stj_u32(v460, v169, |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v475 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(1u32 as u32))));
											{ let i = words1(v475); stj_u32(v460, v465, |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v481 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(2u32 as u32))));
											{ let i = words1(v481); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v487 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(3u32 as u32))));
											{ let i = words1(v487); stj_u32(v460, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v493 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(4u32 as u32))));
											v495 = add64(splat64(v464 as u64), cat_w(v493, R([vdupq_n_u32(0); 1])));
											v496 = and_r(v460, v448);
											v497 = bic_r(v460, v448);
											v498 = any(&v496);
											if v498 {
												v505 = mul_r(splat(8u32 as u32), v169);
												v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(2u32 as u32))));
												v511 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v496, v508), 1);
												v514 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(1u32 as u32))));
												v517 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v496, v514), 1);
												v518 = sub_r(v517, splat(1u32 as u32));
												v519 = fla((cx.fp as u64).wrapping_add(32768), 176);
												cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v78 as u64); 16], &v496, 176);
												v521 = i85543aacc8b853a4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v519, v511, v465);
												v522 = fla((cx.fp as u64).wrapping_add(39168), 80);
												ie4b5b79b105d3de4(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v519, v521);
												v524 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v496, 80);
												v526 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v496, v522, v465, v518);
												v527 = lo::<1, 2>(v526);
												v530 = v527;
												break 'b60;
											} else {
												v530 = splat(v43 as u32);
												break 'b60;
											}
										}
										'b73: {
											{ let i = words1(v493); stj_u32(v460, bsl_r(v497, splat(0u32 as u32), v530), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v535 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(5u32 as u32))));
											v537 = add64(splat64(v464 as u64), cat_w(v535, R([vdupq_n_u32(0); 1])));
											{ let i = words1(v535); stj_u32(v460, bsl_r(v497, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(6u32 as u32))));
											{ let i = words1(v542); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v548 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v466, splat(7u32 as u32))));
											{ let i = words1(v548); stj_u32(v460, splat(0u32 as u32), |j| ((0u64.wrapping_add((v464 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v498 {
												v553 = (((v204 as u64)) as *const u32).read_unaligned();
												v554 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v496, v78, v553);
												v555 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v557 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												iebf37b8a4410f0c1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v496, v78, v141, v200, v554, v170, v555, v199, splat(if false { u32::MAX } else { 0 }), orr_r(v557, add_r(v195, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v563 = orr_r(v431, v460);
										v501 = v563;
										break 'b54;
									} else {
										v501 = v431;
										break 'b54;
									}
								}
								v502 = bic_r(v432, v501);
								v503 = any(&v502);
								if v503 {
									v565 = add_r(splat(5u32 as u32), v170);
									v569 = ld_u32((0u64.wrapping_add((v92 as u64))) as *const u8, ix_on(v502, v565), 4);
									v570 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v502, v78, v569);
									(v573, v574) = (v502, 0u32);
									'l69: loop {
										'b80: {
											v575 = any(&v573);
											if v575 {
												v583 = clt_r(splat(v574 as u32), v199);
												v584 = and_r(v573, v583);
												v585 = any(&v584);
												if v585 {
													v588 = ie54044eb2bd4b309(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v78, v132, v135, v138, v141, v200, v144, v118, v194, v574);
													iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v570, v195, splat(v574 as u32), v588);
													v590 = bic_r(v584, v501);
													v591 = any(&v590);
													if v591 {
														v594 = v574.wrapping_add(1u32);
														(v573, v574) = (v590, v594);
														continue 'l69;
													} else {
														break 'b80;
													}
												} else {
													break 'b80;
												}
											} else {
												break 'b80;
											}
										}
										'b85: {
											v577 = v224;
											v578 = and_r(v502, v577);
											v579 = bic_r(v502, v577);
											v580 = any(&v578);
											if v580 {
												v597 = iea0f021105e72bd6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v132, v141, v144, v118, v166, v168);
												v598 = i3b1571a10ae0125c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v78, v132, v135, v138, v141, v200, v144, v147, v118, v194, v597, v166, v168);
												v601 = v598;
												break 'b85;
											} else {
												v601 = splat(v43 as u32);
												break 'b85;
											}
										}
										'b88: {
											v602 = bsl_r(v579, splat(4294967295u32 as u32), v601);
											if v580 {
												v607 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v602), splat(2u32 as u32))));
												v610 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v578, v607), 1);
												iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v578, v570, v195, v199, cat_w(sub_r(splat(4294967295u32 as u32), v610), R([vdupq_n_u32(0); 1])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v616 = v457;
											v618 = lda_u64(add64(v570, splat64(600u64 as u64)), v502);
											v623 = add64(v570, add64(v618, cat_w(mul_r(splat(4u32 as u32), v195), R([vdupq_n_u32(0); 1]))));
											v624 = v616;
											sta_u32(v623, v502, v624);
											if640ee0c05aa6e88(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v502, v570, v195, v624);
											v627 = and_r(v502, v448);
											v628 = any(&v627);
											if v628 {
												v630 = (((v204 as u64)) as *const u32).read_unaligned();
												v631 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v630);
												v632 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v633 = i4d978ae616577ecd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v132, v135, v138, v141, v200, v144, v118, v194, v169);
												v634 = cne_r(v633, splat(4294967295u32 as u32));
												v635 = R(core::array::from_fn(|r| vshlq_u32(v170.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												iebf37b8a4410f0c1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v627, v78, v141, v200, v631, v170, v632, v199, v634, orr_r(v635, add_r(v195, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v643 = and_r(v447, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v457.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v644 = and_r(v502, v643);
										v645 = any(&v644);
										if v645 {
											v647 = (((v204 as u64)) as *const u32).read_unaligned();
											v648 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, v78, v647);
											v649 = (((v201 as u64)) as *const u32).read_unaligned();
											v650 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, v78, v649);
											v652 = (((v650.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i67226097cea2f6dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v644, splat64(v648 as u64), splat(v652 as u32), v170, v570, v195);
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
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie086fa9e523f73ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: u32;
	let mut v142: u64;
	let mut v146: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v286: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v93 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v84) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v115 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v36, v135);
			v137 = bic_r(v36, v136);
			v138 = any(&v137);
			if v138 {
				v141 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v141);
				ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v142, v105.wrapping_add(16u64), 16u32);
				v146 = (((v105.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v146.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v152 = v102.wrapping_add(8u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v153);
					(((v154.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v157 = (((v152 as u64)) as *const u32).read_unaligned();
					v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v157);
					(((v158.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v161 = (((v152 as u64)) as *const u32).read_unaligned();
					v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v161);
					(((v162.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v165 = (((v152 as u64)) as *const u32).read_unaligned();
					v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v165);
					(((v166.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v169 = (((v152 as u64)) as *const u32).read_unaligned();
					v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v169);
					(((v170.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v152 as u64)) as *const u32).read_unaligned();
					v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v173);
					(((v174.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v177);
					(((v178.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v152 as u64)) as *const u32).read_unaligned();
					v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v181);
					(((v182.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v152 as u64)) as *const u32).read_unaligned();
					v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v185);
					(((v186.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v189 = (((v152 as u64)) as *const u32).read_unaligned();
					v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v189);
					(((v190.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v193 = (((v152 as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v193);
					(((v194.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v152 as u64)) as *const u32).read_unaligned();
					v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v197);
					(((v198.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v152 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v201);
					(((v202.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v205 = (((v152 as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v205);
					(((v206.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v209 = (((v152 as u64)) as *const u32).read_unaligned();
					v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v209);
					(((v210.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v152 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v213);
					(((v214.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v217 = (((v152 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v217);
					(((v218.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v152 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v221);
					(((v222.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v152 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v225);
					(((v226.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v152 as u64)) as *const u32).read_unaligned();
					v230 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v229);
					(((v230.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v152 as u64)) as *const u32).read_unaligned();
					v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v233);
					(((v234.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v152 as u64)) as *const u32).read_unaligned();
					v238 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v237);
					(((v238.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v152 as u64)) as *const u32).read_unaligned();
					v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v241);
					(((v242.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v152 as u64)) as *const u32).read_unaligned();
					v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v245);
					(((v246.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v152 as u64)) as *const u32).read_unaligned();
					v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v249);
					(((v250.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v152 as u64)) as *const u32).read_unaligned();
					v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v253);
					(((v254.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v152 as u64)) as *const u32).read_unaligned();
					v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v257);
					(((v258.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v152 as u64)) as *const u32).read_unaligned();
					v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v261);
					(((v262.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v152 as u64)) as *const u32).read_unaligned();
					v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v265);
					(((v266.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v152 as u64)) as *const u32).read_unaligned();
					v270 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v269);
					(((v270.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v152 as u64)) as *const u32).read_unaligned();
					v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v273);
					(((v274.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v152 as u64)) as *const u32).read_unaligned();
					v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v277);
					(((v278.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v152 as u64)) as *const u32).read_unaligned();
					v282 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v281);
					v283 = (((v152 as u64)) as *const u32).read_unaligned();
					v284 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v93, v283);
					v286 = (((v284.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v282, v286);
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

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie125a689ece70459(cx: Cx) {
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
	i31e7e3d05f466d78(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie13c8f74e202566a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie14c34d1554b5062(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	i4a2f00a8af0b87f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie19fa916bc2606ea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1db1a0ea7bae38d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: u8;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v10, v5);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v14, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v14, v13);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v32, v31);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie20227fa59a3c40a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v47: u32;
	let mut v59: bool;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<1>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v146: R<1>;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v220: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v241: u64;
	let mut v245: u64;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v147: R<1>;
	let mut v268: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: u64;
	let mut v279: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v692: u64;
	let mut v693: u32;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v358: R<2>;
	let mut v359: R<1>;
	let mut v363: R<1>;
	let mut v364: u32;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v377: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v368: R<1>;
	let mut v385: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v397: u32;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v425: R<2>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v431: R<1>;
	let mut v432: R<2>;
	let mut v434: R<1>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v446: R<2>;
	let mut v447: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v462: R<2>;
	let mut v463: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v407: u32;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v412: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v499: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v536: bool;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v526: R<1>;
	let mut v527: u32;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v422: u32;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v538: R<1>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: u32;
	let mut v632: R<1>;
	let mut v633: u32;
	let mut v603: R<1>;
	let mut v604: u32;
	let mut v605: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: u32;
	let mut v544: R<1>;
	let mut v545: R<2>;
	let mut v548: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<2>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v580: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v606: bool;
	let mut v644: R<2>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: bool;
	let mut v658: R<2>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v672: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v615: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v681: R<1>;
	let mut v685: R<1>;
	let mut v688: R<2>;
	let mut v689: R<1>;
	let mut v625: u32;
	v14 = k;
	v47 = 0u32;
	v59 = false;
	v75 = 0u64;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (cx.fp as u64).wrapping_add(8704);
	v82 = (cx.fp as u64).wrapping_add(14336);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a5, a3, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a5, a3, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v14, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words1(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 15] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((cx.fp as u64).wrapping_add(20992), 168);
			v151 = fla((cx.fp as u64).wrapping_add(26368), 168);
			i49c3629006aa6ec9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v95, v98);
			v153 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v14, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v14, 168);
			v156 = (cx.fp as u64).wrapping_add(31744);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v158);
			v160 = (cx.fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (cx.fp as u64).wrapping_add(46344);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v167 = (cx.fp as u64).wrapping_add(47104);
			core::ptr::copy((v160 as u64) as *const u8, (v167 as u64) as *mut u8, 16);
			v169 = (cx.fp as u64).wrapping_add(32256);
			core::ptr::copy((v167 as u64) as *const u8, (v169 as u64) as *mut u8, 16);
			core::ptr::copy((v169 as u64) as *const u8, (v156 as u64) as *mut u8, 16);
			v173 = (((v169.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v175);
			v178 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v178);
			v180 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v183 = lda_u32(add64(v181, splat64(332u64 as u64)), v14);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v187 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v188 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v189 = sub_r(v183, splat(1u32 as u32));
			v190 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v191 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 168)) as *const u64).read_unaligned();
			iaf02a7dbb201c995(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v191, v189);
			v193 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v14, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v14, 24);
			v196 = i327e1e05da7f3153(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v187);
			v197 = i80325e6767ef192f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, splat64(v156 as u64), v187, v196);
			v199 = ceq_r(v197, splat(4294967295u32 as u32));
			v200 = bic_r(v14, v199);
			v201 = bsl_r(v200, splat(0u32 as u32), v183);
			v202 = add_r(v201, splat(2u32 as u32));
			v204 = add_r(v202, mul_r(splat(2u32 as u32), v186));
			v205 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v14, 16);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v208 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v207, cat_w(add_r(v209, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v14, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v14, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v14, 16);
			v229 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v234 = lda_u32(add64(v229, cat_w(add_r(v230, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v14);
			v237 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v234, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v241 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v245 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v14, 0u32, splat(v47 as u32), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(v47 as u32), splat64(v75 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
			'l14: loop {
				'b19: {
					v268 = any(&v247);
					if v268 {
						v272 = clt_r(splat(v248 as u32), v204);
						v273 = and_r(v247, v272);
						v274 = any(&v273);
						if v274 {
							'b24: {
								v277 = i4827505a9f9074d0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v150, v176, v201, v204, v248, v245, a30, a31, a27);
								v279 = (v277.wrapping_shr(32u64 as u32) as u32);
								v282 = clt_r(a30, splat(((v277 as u32)) as u32));
								v283 = and_r(v273, v282);
								v284 = bic_r(v273, v282);
								v286 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v288 = ld_u32(base_on(&v283, 0u64.wrapping_add((v245 as u64))), ix_on(v283, a30), 4);
								v290 = bsl_r(v284, splat(4294967295u32 as u32), bsl_r(v283, v288, v249));
								v291 = bsl_r(v273, splat(if false { u32::MAX } else { 0 }), v250);
								v292 = bsl_r(v273, splat(if false { u32::MAX } else { 0 }), v251);
								v293 = bsl_r(v273, splat(4294967295u32 as u32), v252);
								v295 = cne_r(v290, splat(4294967295u32 as u32));
								v296 = and_r(v273, v295);
								v297 = any(&v296);
								if v297 {
									v300 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v301 = fla((cx.fp as u64).wrapping_add(39168), 32);
									iac2e72b6f55cd043(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v296, v150, v176, v179, v201, v290);
									v303 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v296, 32);
									v305 = add64(v300, splat64(0u64 as u64));
									cpy(at((cx.fp as u64).wrapping_add(38144).wrapping_add(0u64), iota(0), 32), at((cx.fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), &v296, 24);
									v309 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v313 = ld_u32(((cx.fp as u64).wrapping_add(39168).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v314 = bsl_r(v296, v309, v291);
									v315 = bsl_r(v296, v311, v292);
									v316 = bsl_r(v296, v313, v293);
									(v319, v320, v321) = (v314, v315, v316);
									break 'b24;
								} else {
									(v319, v320, v321) = (v291, v292, v293);
									break 'b24;
								}
							}
							'b27: {
								v322 = v319;
								v323 = and_r(v273, v322);
								v324 = bic_r(v273, v322);
								v325 = any(&v323);
								if v325 {
									v327 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v328 = i327e1e05da7f3153(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v323, v327);
									v329 = bsl_w(v323, v328, v253);
									v332 = v329;
									break 'b27;
								} else {
									v332 = v253;
									break 'b27;
								}
							}
							'b30: {
								v333 = bsl_w(v324, splat64(0u64 as u64), v332);
								if v325 {
									v335 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v336 = i80325e6767ef192f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v323, splat64(v156 as u64), v335, v333);
									v337 = bsl_r(v323, v336, v254);
									v340 = v337;
									break 'b30;
								} else {
									v340 = v254;
									break 'b30;
								}
							}
							v341 = bsl_r(v324, splat(4294967295u32 as u32), v340);
							v342 = and_r(v319, v320);
							v343 = ceq_r(v341, splat(4294967295u32 as u32));
							v344 = and_r(v342, v343);
							v345 = mul_r(splat(2u32 as u32), a30);
							v348 = add64(splat64(a28 as u64), mul64(cat_w(v345, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v349 = v344;
							v350 = and_r(v273, v349);
							v351 = bic_r(v273, v349);
							v353 = bsl_r(v351, splat(4294967295u32 as u32), bsl_r(v350, v290, v255));
							{ let i = words1(v345); stj_u32(v273, v353, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v355 = add_r(v345, splat(1u32 as u32));
							v358 = add64(splat64(a28 as u64), mul64(cat_w(v355, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v359 = lo::<1, 2>(v333);
							{ let i = words1(v355); stj_u32(v273, v359, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v363, v364, v365) = (v273, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v366 = any(&v363);
									if v366 {
										v377 = and_r(v344, clt_r(splat(v364 as u32), a30));
										v380 = and_r(v377, ceq_r(v365, splat(4294967295u32 as u32)));
										v381 = and_r(v363, v380);
										v382 = any(&v381);
										if v382 {
											'b41: {
												v385 = 2u32.wrapping_mul(v364);
												v388 = a28.wrapping_add((((v385 as u64)).wrapping_mul(4u64)));
												v389 = (((v388 as u64)) as *const u32).read_unaligned();
												v390 = (v389 != 4294967295u32);
												if v390 {
													v397 = (((a28.wrapping_add((((v385.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v399 = bsl_r(v381, ceq_r(splat(v397 as u32), v359), splat(if v390 { u32::MAX } else { 0 }));
													v402 = v399;
													break 'b41;
												} else {
													v402 = splat(if v390 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v403 = v402;
												v404 = and_r(v381, v403);
												v405 = any(&v404);
												if v405 {
													v407 = (((v388 as u64)) as *const u32).read_unaligned();
													v408 = fla((cx.fp as u64).wrapping_add(41472), 32);
													iac2e72b6f55cd043(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v404, v150, v176, v179, v201, splat(v407 as u32));
													v410 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v404, 32);
													v412 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v413 = i85af5e1e4959c4d0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v404, v408, v412);
													v414 = bsl_r(v404, v413, v402);
													v417 = v414;
													break 'b47;
												} else {
													v417 = v402;
													break 'b47;
												}
											}
											v418 = v417;
											v419 = and_r(v381, v418);
											v420 = bsl_r(v419, splat(v364 as u32), v365);
											if v382 {
												v422 = v364.wrapping_add(1u32);
												(v363, v364, v365) = (v381, v422, v420);
												continue 'l31;
											} else {
												v368 = v420;
												break 'b36;
											}
										} else {
											v368 = v365;
											break 'b36;
										}
									} else {
										v368 = v365;
										break 'b36;
									}
								}
								'b42: {
									v370 = and_r(v344, ceq_r(v368, splat(4294967295u32 as u32)));
									v371 = v370;
									v372 = and_r(v273, v371);
									v373 = bic_r(v273, v371);
									v374 = any(&v372);
									if v374 {
										v425 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v426 = i8784d41723a3396c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v372, v425);
										v427 = bsl_r(v372, v426, v256);
										v430 = v427;
										break 'b42;
									} else {
										v430 = v256;
										break 'b42;
									}
								}
								'b49: {
									v431 = bsl_r(v373, splat(0u32 as u32), v430);
									v432 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v434 = bsl_r(v373, splat(0u32 as u32), bsl_r(v372, splat(1u32 as u32), v257));
									v435 = fla((cx.fp as u64).wrapping_add(41984), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v434, a30, a31, a27);
									v437 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v273, 8);
									v440 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v441 = fla((cx.fp as u64).wrapping_add(42496), 8);
									iffa32dcebb8370b9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v431, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v273, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v273, 16);
									v446 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v451 = lda_u32(add64(v446, cat_w(add_r(v447, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
									v452 = bsl_r(v273, v451, v258);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v273, 16);
									v454 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v455 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v459 = lda_u32(add64(v454, cat_w(add_r(v455, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
									v460 = bsl_r(v273, v459, v259);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v273, 16);
									v462 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v463 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v467 = lda_u32(add64(v462, cat_w(add_r(v463, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
									v468 = bsl_r(v273, v467, v260);
									v469 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v472 = and_r(v370, clt_r(add_r(v452, v469), v220));
									v473 = v472;
									v474 = and_r(v273, v473);
									v475 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v479 = and_r(v472, cle_r(add_r(add_r(v460, v475), v431), v227));
									v480 = v479;
									v481 = and_r(v273, v480);
									v482 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v486 = and_r(v479, clt_r(add_r(v468, v482), v237));
									v487 = and_r(v273, v486);
									v488 = any(&v487);
									if v488 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v487, 16);
										v491 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										v492 = add_r(v491, splat(88u32 as u32));
										v495 = and_r(v492, splat(((!0u32)) as u32));
										v496 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v499 = lda_u32(add64(v496, cat_w(v492, R([vdupq_n_u32(0); 1]))), v487);
										v503 = bsl_r(v487, add_r(v495, mul_r(v499, splat((1i64 as i32) as u32))), v261);
										v504 = add_r(v503, v460);
										v505 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v508 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v509 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words1(iota(0)); stj_u32(v487, v509, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v533, v534, v535) = (v487, v262, v506);
										'l48: loop {
											'b58: {
												v536 = any(&v533);
												if v536 {
													v589 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v590 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v591 = id12b37bd05eac84f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v533, v589, v507, v590);
													v592 = bsl_r(v533, v591, v534);
													v593 = cne_r(v591, splat(0u32 as u32));
													v596 = and_r(v593, cne_r(v592, splat(4294967295u32 as u32)));
													v597 = and_r(v533, v596);
													v598 = any(&v597);
													if v598 {
														(v603, v604, v605) = (v597, 0u32, v535);
														'l60: loop {
															v606 = any(&v603);
															if v606 {
																v609 = clt_r(splat(v604 as u32), v592);
																v610 = and_r(v603, v609);
																v611 = any(&v610);
																if v611 {
																	v615 = bsl_r(v610, add_r(v605, splat(1u32 as u32)), v605);
																	v617 = add64(splat64(v173 as u64), cat_w(v605, R([vdupq_n_u32(0); 1])));
																	v618 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(16 * r))));
																	v619 = 8u32.wrapping_mul(v604);
																	{ let i = words1(v605); stj_u8(v610, and_r(R(core::array::from_fn(|r| vshlq_u32(v618.0[r], vdupq_n_s32(-(((v619 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v611 {
																		v625 = v604.wrapping_add(1u32);
																		(v603, v604, v605) = (v610, v625, v615);
																		continue 'l60;
																	} else {
																		(v533, v534, v535) = (v597, v592, v615);
																		continue 'l48;
																	}
																} else {
																	(v533, v534, v535) = (v597, v592, v605);
																	continue 'l48;
																}
															} else {
																(v533, v534, v535) = (v597, v592, v605);
																continue 'l48;
															}
														}
													} else {
														v538 = v592;
														break 'b58;
													}
												} else {
													v538 = v534;
													break 'b58;
												}
											}
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v487, 16);
											v540 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v541 = add_r(v540, splat(64u32 as u32));
											v542 = (!7u32);
											v544 = and_r(v541, splat(v542 as u32));
											v545 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v548 = lda_u32(add64(v545, cat_w(v541, R([vdupq_n_u32(0); 1]))), v487);
											v552 = bsl_r(v487, add_r(v544, mul_r(v548, splat((8i64 as i32) as u32))), v263);
											v553 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v556 = add_r(v552, mul_r(splat(8u32 as u32), add_r(v452, v553)));
											v558 = add64(splat64(v173 as u64), cat_w(v556, R([vdupq_n_u32(0); 1])));
											v559 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words1(v556); stj_u64(v487, cat_w(add_r(add_r(v460, v559), v431), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 16], &v487, 16);
											v565 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v566 = add_r(v565, splat(72u32 as u32));
											v568 = and_r(v566, splat(v542 as u32));
											v569 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v572 = lda_u32(add64(v569, cat_w(v566, R([vdupq_n_u32(0); 1]))), v487);
											v576 = bsl_r(v487, add_r(v568, mul_r(v572, splat((8i64 as i32) as u32))), v264);
											v577 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v580 = add_r(v576, mul_r(splat(8u32 as u32), add_r(v452, v577)));
											{ let i = words1(v580); stj_u64(v487, v333, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v584 = add_r(v213, v452);
											v585 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v587 = bsl_r(v487, add_r(v584, v585), splat(4294967295u32 as u32));
											(v513, v514, v515, v516, v517) = (v587, v538, v503, v552, v576);
											break 'b49;
										}
									} else {
										(v513, v514, v515, v516, v517) = (splat(4294967295u32 as u32), v262, v261, v263, v264);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v273, v513, |j| ((0u64.wrapping_add((v241 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v520 = bic_r(v273, v486);
									v522 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, splat(1u32 as u32), v265));
									v523 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v522, a30, a31, a27);
									v524 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, v431, v266));
									v527 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v526, a30, a31, a27);
									{ let i = words1(iota(0)); stj_u32(v273, splat(v527 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v530 = and_r(v273, v109);
									v531 = any(&v530);
									if v531 {
										v628 = (words1(v213)[first(&v530) & 15] as u32);
										v629 = (words1(v452)[first(&v530) & 15] as u32);
										v630 = (words1(v468)[first(&v530) & 15] as u32);
										v631 = (words1(v460)[first(&v530) & 15] as u32);
										v632 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(16 * r))));
										v633 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v530) as u64 * 4)) as *const u32).read_unaligned();
										i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v530, v156, v628, v629, v523, v630, v631, v633);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v640 = and_r(v319, cne_r(v321, splat(4294967295u32 as u32)));
									v641 = and_r(v273, v640);
									v642 = any(&v641);
									if v642 {
										'b70: {
											v644 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words1(iota(0)); stj_u32(v641, v341, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v648 = and_r(ceq_r(v320, R([vdupq_n_u32(0); 1])), v343);
											v649 = and_r(v641, v648);
											v650 = bic_r(v641, v648);
											v651 = any(&v649);
											if v651 {
												v658 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v659 = i80325e6767ef192f(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v649, splat64(v156 as u64), v658, v333);
												v660 = cne_r(v659, splat(4294967295u32 as u32));
												v661 = v660;
												v662 = and_r(v649, v661);
												v663 = add_r(v213, v452);
												v664 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v668 = and_r(v660, clt_r(v659, add_r(v663, v664)));
												v669 = and_r(v649, v668);
												v670 = bic_r(v649, v668);
												v672 = bsl_r(v670, splat(0u32 as u32), bsl_r(v669, v659, v267));
												{ let i = words1(iota(0)); stj_u32(v649, v672, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v676, v677) = (v659, v672);
												break 'b70;
											} else {
												(v676, v677) = (v514, v267);
												break 'b70;
											}
										}
										v678 = and_r(v650, v371);
										v679 = bic_r(v650, v371);
										{ let i = words1(iota(0)); stj_u32(v678, v513, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v681 = and_r(v679, v349);
										v685 = ld_u32(base_on(&v681, 0u64.wrapping_add((v241 as u64))), ix_on(v681, v368), 4);
										{ let i = words1(iota(0)); stj_u32(v681, v685, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v688 = add64(splat64(v176 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
										v689 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(16 * r))));
										{ let i = words1(v321); stj_u32(v641, v689, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v654, v655) = (v676, v677);
										break 'b67;
									} else {
										(v654, v655) = (v514, v267);
										break 'b67;
									}
								}
								(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v273, v279, v290, v319, v320, v321, v333, v341, v353, v431, v434, v452, v460, v468, v515, v654, v516, v517, v522, v526, v655);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v692 = v106.wrapping_add(380u64);
					v693 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 168)) as *const u32).read_unaligned();
					(((v692 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v693)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22081f8b3aeeadc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v58: u32;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<1>;
	let mut v82: R<2>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v94: R<1>;
	let mut v98: R<1>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words1(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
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
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words1(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words1(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words1(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 1])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words1(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i16991ac752908d46(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22936a25dbab53c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (cx.fp as u64).wrapping_add(12032);
		iea38c2eeb85bb777(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v11 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

