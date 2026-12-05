//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
pub(super) unsafe fn ibf94d171a87c8861(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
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
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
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
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: u32;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u64;
	let mut v208: u64;
	let mut v212: u32;
	let mut v214: R<2>;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v269: R<2>;
	let mut v273: R<2>;
	let mut v274: R<4>;
	let mut v292: R<2>;
	let mut v293: u32;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v294: bool;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v435: u32;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v357: R<2>;
	let mut v358: u32;
	let mut v351: R<2>;
	let mut v456: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v313: u32;
	let mut v316: R<4>;
	let mut v359: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v462: u32;
	let mut v463: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v468: R<2>;
	let mut v474: R<2>;
	let mut v480: R<2>;
	let mut v486: R<2>;
	let mut v492: R<2>;
	let mut v494: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v500: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v326: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v396: R<2>;
	let mut v397: u32;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v510: R<2>;
	let mut v513: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: u64;
	let mut v520: R<2>;
	let mut v521: R<4>;
	let mut v523: R<4>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v501: R<2>;
	let mut v502: bool;
	let mut v383: R<4>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v361: R<2>;
	let mut v363: u32;
	let mut v365: R<4>;
	let mut v370: R<4>;
	let mut v371: i32;
	let mut v375: R<2>;
	let mut v398: bool;
	let mut v394: R<2>;
	let mut v534: R<2>;
	let mut v536: R<4>;
	let mut v541: R<2>;
	let mut v547: R<2>;
	let mut v564: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v572: R<2>;
	let mut v573: u32;
	let mut v389: u32;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v552: u32;
	let mut v553: u64;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v574: bool;
	let mut v418: R<4>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v400: R<2>;
	let mut v403: R<4>;
	let mut v562: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v424: u32;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v593: u32;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v615: R<2>;
	let mut v617: R<4>;
	let mut v622: R<4>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: bool;
	let mut v629: u32;
	let mut v630: u64;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v646: u32;
	let mut v647: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u32;
	v13 = k;
	v43 = 0u32;
	v73 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v76 = (((a3 as u64)) as *const u32).read_unaligned();
	v77 = (cx.fp as u64).wrapping_add(7936);
	v78 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v80 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
	core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v83 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v83);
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
			v125 = and_r(v13, v124);
			v126 = bic_r(v13, v125);
			v127 = any(&v126);
			if v127 {
				v130 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v130);
				v133 = (((v91.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v133);
				v136 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v136);
				v139 = (((v91.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v139);
				v142 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v142);
				v145 = (((v91.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v126, v77, v145);
				v147 = v143.wrapping_add(324u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				v152 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v148 as u32), v117), splat(3u32 as u32))));
				v155 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v126, v152), 1);
				v158 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v155.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v159 = and_r(v126, v158);
				v160 = orr_r(v125, v159);
				v161 = bic_r(v126, v160);
				v162 = any(&v161);
				if v162 {
					v165 = (((v94 as u64)) as *const u32).read_unaligned();
					v167 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v168 = i941a209dd616bf32(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v161, v131, v140, v143, v117, v165);
					v169 = i67eda304513c985d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v161, v131, v140, v143, v117, v165, v167);
					v170 = cne_r(v169, splat(4294967295u32 as u32));
					v172 = and_r(v170, cne_r(v169, splat(4294967294u32 as u32)));
					v174 = and_r(v172, cne_r(v169, splat(4294967293u32 as u32)));
					v178 = ceq_r(and_r(v174, cne_r(v169, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
					v179 = and_r(v161, v178);
					v180 = orr_r(v160, v179);
					v181 = bic_r(v161, v180);
					v182 = any(&v181);
					if v182 {
						'b18: {
							v185 = (((v147 as u64)) as *const u32).read_unaligned();
							v189 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v185 as u32), v117), splat(0u32 as u32))));
							v192 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v181, v189), 1);
							v193 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v131, v192, v165);
							v194 = and_r(v155, splat(268435455u32 as u32));
							v195 = add_r(v193, splat(8u32 as u32));
							v198 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v181, v195), 1);
							v199 = (cx.fp as u64).wrapping_add(23552);
							v200 = v91.wrapping_add(56u64);
							v201 = (((v200 as u64)) as *const u32).read_unaligned();
							v202 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v77, v201);
							v203 = v91.wrapping_add(60u64);
							v204 = (((v203 as u64)) as *const u32).read_unaligned();
							v205 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v77, v204);
							v206 = (cx.fp as u64).wrapping_add(25088);
							if43f96b001c56725(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v91, v202, v205, 5u32, v167, 2u32);
							v208 = (cx.fp as u64).wrapping_add(35840);
							core::ptr::copy((v208 as u64) as *const u8, (v206 as u64) as *mut u8, 48);
							core::ptr::copy((v206 as u64) as *const u8, (v199 as u64) as *mut u8, 48);
							v212 = (((v206.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							v214 = add_r(splat(v167.wrapping_mul(8u32) as u32), v169);
							v216 = (((v140.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v219 = add_r(add_r(splat(v216 as u32), mul_r(splat(128u32 as u32), v214)), splat(8u32 as u32));
							v222 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v181, v219), 1);
							v223 = cne_r(v222, splat(0u32 as u32));
							v224 = ib233f4b411fd8461(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v181, v131, v140, v143, v117, v165);
							v226 = cne_r(v224, splat(4294967295u32 as u32));
							v227 = and_r(v181, v226);
							v228 = any(&v227);
							if v228 {
								v231 = i5ce858d7ffc83f91(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v227, v77, v131, v134, v137, v140, v199, v143, v146, v117, v165, v167);
								v233 = ceq_r(v231, splat(4294967295u32 as u32));
								v234 = and_r(v227, v233);
								v235 = orr_r(v180, v234);
								v236 = bic_r(v227, v235);
								v237 = any(&v236);
								if v237 {
									'b24: {
										v244 = mul_r(splat(4u32 as u32), v231);
										v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(2u32 as u32))));
										v250 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v247), 1);
										v251 = cat_w(v250, R([vdupq_n_u32(0); 2]));
										v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(1u32 as u32))));
										v257 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v254), 1);
										v260 = add64(v251, sx64(v257));
										v261 = cne_r(v194, splat(268435455u32 as u32));
										v264 = and_r(v261, cne_r(v194, splat(268435454u32 as u32)));
										v265 = and_r(v236, v264);
										v266 = any(&v265);
										if v266 {
											v269 = add_r(splat(5u32 as u32), v169);
											v273 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v265, v269), 4);
											v274 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v265, v77, v273);
											(v292, v293) = (v265, 0u32);
											'l23: loop {
												'b35: {
													v294 = any(&v292);
													if v294 {
														v302 = clt_r(splat(v293 as u32), v198);
														v303 = and_r(v292, v302);
														v304 = any(&v303);
														if v304 {
															v307 = if56c8499e7fc6aff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v77, v131, v134, v137, v140, v199, v143, v117, v193, v293);
															i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v303, v274, v194, splat(v293 as u32), v307);
															v309 = bic_r(v303, v235);
															v310 = any(&v309);
															if v310 {
																v313 = v293.wrapping_add(1u32);
																(v292, v293) = (v309, v313);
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
													v296 = bic_r(v265, v235);
													v297 = v223;
													v298 = and_r(v296, v297);
													v299 = any(&v298);
													if v299 {
														v316 = ib41d1731411f391a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v298, v77, v131, v140, v199, v143, v117);
														i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v298, v274, v194, v198, v316);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v321 = eq64(v251, splat64((0i64 as i64) as u64));
												v322 = bic_r(v296, v321);
												v324 = bsl_r(v322, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v326 = lda_u64(add64(v274, splat64(600u64 as u64)), v296);
												v331 = add64(v274, add64(v326, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
												v332 = v324;
												sta_u32(v331, v296, v332);
												i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v296, v274, v194, v332);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v279 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v244, splat(3u32 as u32))));
									v282 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v236, v279), 1);
									v283 = eq64(v251, v260);
									v286 = orr_r(v283, ceq_r(v282, splat(268435455u32 as u32)));
									v287 = and_r(v236, v286);
									v288 = orr_r(v235, v287);
									v289 = bic_r(v236, v288);
									v290 = any(&v289);
									if v290 {
										'b44: {
											v336 = i3d5c83a57c753650(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v289, v131, v140, v143, v117, v165);
											v337 = add_r(splat(5u32 as u32), v336);
											v341 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v289, v337), 4);
											v342 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v289, v77, v341);
											v344 = lt64s(splat64((0i64 as i64) as u64), v251);
											v345 = and_r(v289, v344);
											v346 = any(&v345);
											if v346 {
												(v357, v358) = (v345, 0u32);
												'l43: loop {
													'b57: {
														v359 = any(&v357);
														if v359 {
															v378 = clt_r(splat(v358 as u32), v198);
															v379 = and_r(v357, v378);
															v380 = any(&v379);
															if v380 {
																v383 = if56c8499e7fc6aff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v379, v77, v131, v134, v137, v140, v199, v143, v117, v193, v358);
																i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v379, v342, v282, splat(v358 as u32), v383);
																v385 = bic_r(v379, v288);
																v386 = any(&v385);
																if v386 {
																	v389 = v358.wrapping_add(1u32);
																	(v357, v358) = (v385, v389);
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
													v361 = bic_r(v345, v288);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v361, v342, v282, v198, v251);
													v363 = ((-1i64 as i32) as u32);
													v365 = lda_u64(add64(v342, splat64(600u64 as u64)), v361);
													v370 = add64(v342, add64(v365, cat_w(mul_r(splat(4u32 as u32), v282), R([vdupq_n_u32(0); 2]))));
													v371 = (v363 as i32);
													sta_u32(v370, v361, splat(v371 as u32));
													i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v361, v342, v282, splat(v371 as u32));
													v375 = bsl_r(v361, add_r(v282, splat(1u32 as u32)), v282);
													v351 = v375;
													break 'b44;
												}
											} else {
												v351 = v282;
												break 'b44;
											}
										}
										'b59: {
											v353 = lt64s(splat64((0i64 as i64) as u64), v260);
											v354 = and_r(v289, v353);
											v355 = any(&v354);
											if v355 {
												(v396, v397) = (v354, 0u32);
												'l58: loop {
													'b72: {
														v398 = any(&v396);
														if v398 {
															v413 = clt_r(splat(v397 as u32), v198);
															v414 = and_r(v396, v413);
															v415 = any(&v414);
															if v415 {
																v418 = if56c8499e7fc6aff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v414, v77, v131, v134, v137, v140, v199, v143, v117, v193, v397);
																i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v414, v342, v351, splat(v397 as u32), v418);
																v420 = bic_r(v414, v288);
																v421 = any(&v420);
																if v421 {
																	v424 = v397.wrapping_add(1u32);
																	(v396, v397) = (v420, v424);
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
													v400 = bic_r(v354, v288);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, v342, v351, v198, v260);
													v403 = lda_u64(add64(v342, splat64(600u64 as u64)), v400);
													sta_u32(add64(v342, add64(v403, cat_w(mul_r(splat(4u32 as u32), v351), R([vdupq_n_u32(0); 2])))), v400, splat((1i64 as i32) as u32));
													i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v400, v342, v351, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v394 = orr_r(v288, v289);
										v240 = v394;
										break 'b18;
									} else {
										v240 = v288;
										break 'b18;
									}
								} else {
									v240 = v235;
									break 'b18;
								}
							} else {
								v240 = v180;
								break 'b18;
							}
						}
						v241 = bic_r(v181, v240);
						v242 = any(&v241);
						if v242 {
							v428 = ceq_r(v194, splat(268435455u32 as u32));
							v429 = and_r(v241, v428);
							v430 = orr_r(v240, v429);
							v431 = bic_r(v241, v430);
							v432 = any(&v431);
							if v432 {
								'b38: {
									v435 = (((v147 as u64)) as *const u32).read_unaligned();
									v439 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v435 as u32), v117), splat(2u32 as u32))));
									v442 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v431, v439), 1);
									v444 = v442;
									v446 = and_r(v223, splat(if ((v212 != 0u32)) { u32::MAX } else { 0 }));
									v447 = v446;
									v448 = and_r(v431, v447);
									v449 = any(&v448);
									if v449 {
										v452 = fla((cx.fp as u64).wrapping_add(27392), 128);
										v453 = i5e863c8835847f29(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v448, v77, v131, v134, v137, v140, v199, v143, v117, v193, v452);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v456 = v444;
									v458 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v459 = and_r(v431, v458);
									v460 = any(&v459);
									if v460 {
										'b60: {
											v462 = (((v200 as u64)) as *const u32).read_unaligned();
											v463 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v459, v77, v462);
											v464 = id0ff8088febbe6b0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v459, v77, v131, v134, v137, v140, v199, v143, v117, v193, v168);
											v465 = mul_r(splat(8u32 as u32), v194);
											v468 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(0u32 as u32))));
											{ let i = words2(v468); stj_u32(v459, v168, |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v474 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(1u32 as u32))));
											{ let i = words2(v474); stj_u32(v459, v464, |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v480 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(2u32 as u32))));
											{ let i = words2(v480); stj_u32(v459, splat(0u32 as u32), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v486 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(3u32 as u32))));
											{ let i = words2(v486); stj_u32(v459, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v492 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(4u32 as u32))));
											v494 = add64(splat64(v463 as u64), cat_w(v492, R([vdupq_n_u32(0); 2])));
											v495 = and_r(v459, v447);
											v496 = bic_r(v459, v447);
											v497 = any(&v495);
											if v497 {
												v504 = mul_r(splat(8u32 as u32), v168);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(2u32 as u32))));
												v510 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v507), 1);
												v513 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v504, splat(1u32 as u32))));
												v516 = ld_u32((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v495, v513), 1);
												v517 = sub_r(v516, splat(1u32 as u32));
												v518 = (cx.fp as u64).wrapping_add(32768);
												core::ptr::copy((v77 as u64) as *const u8, (v518 as u64) as *mut u8, 176);
												v520 = iceb09d5a8f6393c7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v518, v510, v464);
												v521 = fla((cx.fp as u64).wrapping_add(39168), 80);
												i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v518, v520);
												v523 = fla((cx.fp as u64).wrapping_add(51200), 80);
												cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v495, 80);
												v525 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v495, v521, v464, v517);
												v526 = lo::<2, 4>(v525);
												v529 = v526;
												break 'b60;
											} else {
												v529 = splat(v43 as u32);
												break 'b60;
											}
										}
										'b73: {
											{ let i = words2(v492); stj_u32(v459, bsl_r(v496, splat(0u32 as u32), v529), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v534 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(5u32 as u32))));
											v536 = add64(splat64(v463 as u64), cat_w(v534, R([vdupq_n_u32(0); 2])));
											{ let i = words2(v534); stj_u32(v459, bsl_r(v496, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v541 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(6u32 as u32))));
											{ let i = words2(v541); stj_u32(v459, splat(0u32 as u32), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v547 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v465, splat(7u32 as u32))));
											{ let i = words2(v547); stj_u32(v459, splat(0u32 as u32), |j| ((0u64.wrapping_add((v463 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v497 {
												v552 = (((v203 as u64)) as *const u32).read_unaligned();
												v553 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v495, v77, v552);
												v554 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v556 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i77b6b71fee36901f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v495, v77, v140, v199, v553, v169, v554, v198, splat(if false { u32::MAX } else { 0 }), orr_r(v556, add_r(v194, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v562 = orr_r(v430, v459);
										v500 = v562;
										break 'b54;
									} else {
										v500 = v430;
										break 'b54;
									}
								}
								v501 = bic_r(v431, v500);
								v502 = any(&v501);
								if v502 {
									v564 = add_r(splat(5u32 as u32), v169);
									v568 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v501, v564), 4);
									v569 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v501, v77, v568);
									(v572, v573) = (v501, 0u32);
									'l69: loop {
										'b80: {
											v574 = any(&v572);
											if v574 {
												v582 = clt_r(splat(v573 as u32), v198);
												v583 = and_r(v572, v582);
												v584 = any(&v583);
												if v584 {
													v587 = if56c8499e7fc6aff(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v583, v77, v131, v134, v137, v140, v199, v143, v117, v193, v573);
													i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v583, v569, v194, splat(v573 as u32), v587);
													v589 = bic_r(v583, v500);
													v590 = any(&v589);
													if v590 {
														v593 = v573.wrapping_add(1u32);
														(v572, v573) = (v589, v593);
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
											v576 = v223;
											v577 = and_r(v501, v576);
											v578 = bic_r(v501, v576);
											v579 = any(&v577);
											if v579 {
												v596 = i00df6bb6faeba488(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v131, v140, v143, v117, v165, v167);
												v597 = id2ac8caad84bb7a0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v77, v131, v134, v137, v140, v199, v143, v146, v117, v193, v596, v165, v167);
												v600 = v597;
												break 'b85;
											} else {
												v600 = splat(v43 as u32);
												break 'b85;
											}
										}
										'b88: {
											v601 = bsl_r(v578, splat(4294967295u32 as u32), v600);
											if v579 {
												v606 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v601), splat(2u32 as u32))));
												v609 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v577, v606), 1);
												i6631ff387c6dd902(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v577, v569, v194, v198, cat_w(sub_r(splat(4294967295u32 as u32), v609), R([vdupq_n_u32(0); 2])));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										'b91: {
											v615 = v456;
											v617 = lda_u64(add64(v569, splat64(600u64 as u64)), v501);
											v622 = add64(v569, add64(v617, cat_w(mul_r(splat(4u32 as u32), v194), R([vdupq_n_u32(0); 2]))));
											v623 = v615;
											sta_u32(v622, v501, v623);
											i0e316599d7cb4fef(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v501, v569, v194, v623);
											v626 = and_r(v501, v447);
											v627 = any(&v626);
											if v627 {
												v629 = (((v203 as u64)) as *const u32).read_unaligned();
												v630 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v629);
												v631 = fla((cx.fp as u64).wrapping_add(27392), 128);
												v632 = id0ff8088febbe6b0(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v131, v134, v137, v140, v199, v143, v117, v193, v168);
												v633 = cne_r(v632, splat(4294967295u32 as u32));
												v634 = R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i77b6b71fee36901f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v77, v140, v199, v630, v169, v631, v198, v633, orr_r(v634, add_r(v194, splat(1u32 as u32))));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										v642 = and_r(v446, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v643 = and_r(v501, v642);
										v644 = any(&v643);
										if v644 {
											v646 = (((v203 as u64)) as *const u32).read_unaligned();
											v647 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, v77, v646);
											v648 = (((v200 as u64)) as *const u32).read_unaligned();
											v649 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, v77, v648);
											v651 = (((v649.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i308ce5df755b6d04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v643, splat64(v647 as u64), splat(v651 as u32), v169, v569, v194);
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

/// `clif_t_hop`, called.
pub(super) unsafe fn ibfcac2853e825135(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v7 = add_r(splat(a3 as u32), a4);
	v8 = a3.wrapping_add(1u32);
	v10 = clt_r(v7, splat(v8 as u32));
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, splat(v8 as u32));
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, splat(v8 as u32));
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, splat(v8 as u32));
}

/// `clif_t_ld`, called.
pub(super) unsafe fn ibffddd52e206e1a2(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v9: R<4>;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 2]));
		v12 = i91d0881b6bd0657c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, splat64(((a2 as u64)) as u64)), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn ibfff05cf104e1626(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<4>;
	let mut v39: R<2>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `wave_head_claim_items_inner`, called.
pub(super) unsafe fn ic01c52c995b8bcae(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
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
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atom_hash`, called.
pub(super) unsafe fn ic01f45b52f91be8c(cx: Cx, k: R<2>, a0: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: u32;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: bool;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v93: R<4>;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v82: u32;
	let mut v84: R<2>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words2(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = iaca829e68026185d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, 0u32, v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(splat(v45 as u32), v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(4 * r))));
									v58 = 8u32.wrapping_mul(v45);
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32(-(((v58 as u32) % 32) as i32))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 2]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 2]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v82 = v45.wrapping_add(1u32);
									v84 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v82, v84, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v87 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v88 = bsl_w(v28, v87, v22);
				v91 = v88;
				break 'b12;
			} else {
				v91 = v22;
				break 'b12;
			}
		}
		v93 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v91, cat_w(v20, R([vdupq_n_u32(0); 2])));
		return v93;
	}
}

/// `consolidate_passes_items_inner`, called.
pub(super) unsafe fn ic05ccfb31355d983(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i43dc4832938a4b7d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `src_place`, called.
pub(super) unsafe fn ic07d0060b5501985(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v13: bool;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v40: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v107: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v77: R<2>;
	v0 = k;
	v8 = 0u32;
	v13 = false;
	v14 = a4.wrapping_mul(16u32);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v14 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v14 as u32));
	v18 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v20 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), a5));
	v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
	v25 = add_r(v16, sub_r(a5, v18));
	v28 = clt_r(sub_r(splat(a3 as u32), v16), splat(v14 as u32));
	v29 = bic_r(v0, v28);
	v31 = bsl_r(v29, add_r(v16, splat(v14 as u32)), splat(a3 as u32));
	(v33, v34, v35, v36, v37) = (v0, v16, splat(v8 as u32), splat(if v13 { u32::MAX } else { 0 }), v25);
	'l1: loop {
		'b6: {
			v38 = any(&v33);
			if v38 {
				v43 = clt_r(v34, v31);
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					'b10: {
						v49 = ceq_r(v34, v18);
						v50 = and_r(v44, v49);
						v51 = bic_r(v44, v50);
						v52 = any(&v51);
						if v52 {
							v57 = clt_r(sub_r(v31, v34), splat(a4 as u32));
							v58 = and_r(v51, v57);
							v59 = bic_r(v51, v57);
							v60 = bsl_r(v58, v31, v35);
							v62 = bsl_r(v59, add_r(v34, splat(a4 as u32)), v60);
							(v69, v70, v71, v72) = (v51, v34, v62, v36);
							'l9: loop {
								'b17: {
									v73 = any(&v69);
									if v73 {
										v80 = clt_r(v70, v71);
										v81 = and_r(v69, v80);
										v82 = any(&v81);
										if v82 {
											v86 = R(core::array::from_fn(|r| vshlq_u32(add_r(v70, v71).0[r], vdupq_n_s32(-1))));
											v88 = add_r(splat(a2 as u32), mul_r(splat(4u32 as u32), v86));
											v91 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v88), 1);
											v92 = icfed822f6ed42aa5(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v81, splat64(a0 as u64), v91, v23);
											v93 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v92.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v94 = ceq_r(v92, splat((0i64 as i32) as u32));
											v98 = bsl_r(v81, orr_r(v93, and_r(v94, clt_r(v91, v23))), v72);
											v99 = v98;
											v100 = and_r(v81, v99);
											v101 = bic_r(v81, v99);
											v103 = bsl_r(v100, add_r(v86, splat(1u32 as u32)), v70);
											v104 = bsl_r(v101, v86, v71);
											(v69, v70, v71, v72) = (v81, v103, v104, v98);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v77 = bsl_r(v51, add_r(v37, sub_r(v70, v34)), v37);
								(v65, v66, v67) = (v62, v72, v77);
								break 'b10;
							}
						} else {
							(v65, v66, v67) = (v35, v36, v37);
							break 'b10;
						}
					}
					if v45 {
						v107 = add_r(v34, splat(a4 as u32));
						(v33, v34, v35, v36, v37) = (v44, v107, v65, v66, v67);
						continue 'l1;
					} else {
						v40 = v67;
						break 'b6;
					}
				} else {
					v40 = v37;
					break 'b6;
				}
			} else {
				v40 = v37;
				break 'b6;
			}
		}
		return v40;
	}
}

/// `wv_counts`, called.
pub(super) unsafe fn ic0d0161d35766937(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v46: u32;
	let mut v20: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v44: u32;
	'b3: {
		v1 = k;
		v15 = idb57b232f44e2a49(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
		if ((v15 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v27, a4);
			v32 = (((a0.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((!((((v32 & 16777216u32)) != 0u32)))) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v15).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v46 = v44;
				break 'b3;
			}
		}
	}
	return v46;
}

/// `sk_group_add_own`, called.
pub(super) unsafe fn ic0e5119c2e2f8c35(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u64) {
	let mut v7: R<2>;
	let mut v14: u32;
	let mut v23: i64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v39: u64;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v69: i64;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: u64;
	let mut v82: i64;
	let mut v83: R<4>;
	let mut v84: i64;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v109: u32;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v126: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v127: R<4>;
	let mut v130: u32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v176: R<2>;
	let mut v181: R<2>;
	let mut v179: R<2>;
	let mut v120: bool;
	let mut v142: u32;
	let mut v182: u32;
	let mut v185: u32;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u64;
	v7 = k;
	v14 = 0u32;
	v23 = 0i64;
	v24 = 0u64;
	v25 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, a1);
	if ((0u32 < v25)) {
		(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (0u32, splat64(v23 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32), splat64(v24 as u64), splat(v14 as u32), splat(v14 as u32), splat(v14 as u32));
		'l3: loop {
			'b6: {
				v37 = add_r(splat(v28 as u32), a3);
				v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v40 = (v39 as u32);
				v42 = clt_r(v37, splat(v25 as u32));
				v43 = and_r(v7, v42);
				v44 = bic_r(v7, v42);
				v45 = any(&v43);
				if v45 {
					v49 = i10cfe179cd9912e1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v43, a1, v37, a2);
					v50 = bsl_w(v43, v49, v29);
					v53 = v50;
					break 'b6;
				} else {
					v53 = v29;
					break 'b6;
				}
			}
			'b9: {
				v54 = bsl_w(v44, splat64((0i64 as i64) as u64), v53);
				v55 = (v40 == 3u32);
				if v55 {
					(v60, v61, v62) = (splat(if v55 { u32::MAX } else { 0 }), v30, v31);
					break 'b9;
				} else {
					v58 = (v40 == 1u32);
					if v58 {
						v75 = cge_r(v37, splat(v25 as u32));
						v76 = v75;
						v77 = bic_r(v7, v76);
						v78 = any(&v77);
						if v78 {
							v81 = a0.wrapping_add(24u64);
							v82 = (((v81 as u64)) as *const i64).read_unaligned();
							v83 = sub64(v54, splat64(v82 as u64));
							v84 = (((v81 as u64)) as *const i64).read_unaligned();
							v85 = ge64s(v54, splat64(v84 as u64));
							v87 = and_r(v85, ge64s(v83, splat64((0i64 as i64) as u64)));
							v90 = and_r(v87, lt64s(v83, splat64((4096i64 as i64) as u64)));
							v91 = and_r(v77, v90);
							v92 = bic_r(v77, v90);
							v95 = bsl_r(v92, splat(4294967295u32 as u32), bsl_r(v91, (lo::<2, 4>(v83)), v30));
							v96 = bsl_r(v77, v95, v31);
							v98 = bsl_r(v77, cne_r(v96, splat(4294967295u32 as u32)), v75);
							(v60, v61, v62) = (v98, v95, v96);
							break 'b9;
						} else {
							(v60, v61, v62) = (v75, v30, v31);
							break 'b9;
						}
					} else {
						(v60, v61, v62) = (splat(if v58 { u32::MAX } else { 0 }), v30, v31);
						break 'b9;
					}
				}
			}
			'b16: {
				v63 = v60;
				v64 = and_r(v7, v63);
				v65 = bic_r(v7, v63);
				v67 = bsl_r(v65, splat(0u32 as u32), bsl_r(v64, splat(1u32 as u32), v32));
				v68 = i09e28a0238e744e1(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, v67, a3, a4, a5);
				v69 = (a5 as i64);
				v71 = ceq_r(a3, splat(0u32 as u32));
				v72 = and_r(v7, v71);
				v73 = any(&v72);
				if v73 {
					((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v68);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v109 = ((((((v69 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 != 0u32)) {
					'b23: {
						if v45 {
							v122 = ic1ed2c8909fecdb8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v43, a0, v54);
							v123 = bsl_w(v43, v122, v33);
							v126 = v123;
							break 'b23;
						} else {
							v126 = v33;
							break 'b23;
						}
					}
					v127 = bsl_w(v44, splat64(0u64 as u64), v126);
					v130 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<2, 4>(and_r(v127, splat64(65535u64 as u64)))), a3, a4, a5);
					v133 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, (lo::<2, 4>(shr64(v127, (16u64 as u32) % 64))), a3, a4, a5);
					v135 = eq64(v127, splat64(1u64 as u64));
					v136 = and_r(v7, v135);
					v137 = bic_r(v7, v135);
					v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v34));
					v140 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v7, v139, a3, a4, a5);
					if v73 {
						'b36: {
							v142 = v25.wrapping_sub(v28);
							if ((v142 < a4)) {
								v146 = bsl_r(v72, splat(v142 as u32), v35);
								v150 = v146;
								break 'b36;
							} else {
								v148 = bsl_r(v72, splat(a4 as u32), v35);
								v150 = v148;
								break 'b36;
							}
						}
						v151 = cat_w(v150, R([vdupq_n_u32(0); 2]));
						v152 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v152 as u64), v151))[last(&v72)] as u64));
						if ((v40 == 1u32)) {
							v157 = a0.wrapping_add(40u64);
							v158 = (v130 as u64);
							v161 = v158.wrapping_add((((v133 as u64)).wrapping_shl(16u64 as u32)));
							v162 = (((v157 as u64)) as *const u64).read_unaligned();
							(((v157 as u64)) as *mut u64).write_unaligned(v162.wrapping_add(v161));
							v165 = a0.wrapping_add(32u64);
							v166 = (v140 as u64);
							v167 = (((v165 as u64)) as *const u64).read_unaligned();
							(((v165 as u64)) as *mut u64).write_unaligned(v167.wrapping_add(v166));
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						} else {
							(v115, v116, v117, v118) = (v127, v139, v150, v36);
							break 'b26;
						}
					} else {
						(v115, v116, v117, v118) = (v127, v139, v35, v36);
						break 'b26;
					}
				} else {
					if v73 {
						'b29: {
							if ((v25.wrapping_sub(v28) < a4)) {
								v176 = bsl_r(v72, splat(v25 as u32), v36);
								v181 = v176;
								break 'b29;
							} else {
								v179 = bsl_r(v72, splat(v28.wrapping_add(a4) as u32), v36);
								v181 = v179;
								break 'b29;
							}
						}
						v182 = (words2(v181)[first(&v72) & 7] as u32);
						ifade1ade44d9c951(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v72, a0, a1, a2, v28, v182);
						(v115, v116, v117, v118) = (v33, v34, v35, v181);
						break 'b26;
					} else {
						(v115, v116, v117, v118) = (v33, v34, v35, v36);
						break 'b26;
					}
				}
			}
			v120 = any(&v7);
			if v120 {
				v185 = v28.wrapping_add(a4);
				if v120 {
					if ((v185 < v25)) {
						(v28, v29, v30, v31, v32, v33, v34, v35, v36) = (v185, v54, v61, v62, v67, v115, v116, v117, v118);
						continue 'l3;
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

/// `wv_rhead`, called.
pub(super) unsafe fn ic11a51072808bfab(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v16 = add64(a0, splat64(184u64 as u64));
		v17 = lda_u64(v16, v0);
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32(add64(v17, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v30 = lda_u64(v16, v27);
			v36 = lda_u32(add64(v30, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v27);
			(v39, v40) = (v27, v36);
			break 'b3;
		} else {
			(v39, v40) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b9: {
				v44 = add64(a0, splat64(200u64 as u64));
				v45 = fla((cx.fp as u64).wrapping_add(9728), 48);
				cpy(at((cx.fp as u64).wrapping_add(9728), iota(0), 48), l64(v44), &v41, 48);
				v47 = fla((cx.fp as u64).wrapping_add(9760), 48);
				v48 = ld_u32(((cx.fp as u64).wrapping_add(9760)) as *const u8, iota(0), 48);
				v49 = cle_r(v48, splat(1u32 as u32));
				v50 = v49;
				v51 = bic_r(v41, v50);
				v52 = fla((cx.fp as u64).wrapping_add(9764), 48);
				v53 = ld_u32(((cx.fp as u64).wrapping_add(9764)) as *const u8, iota(0), 48);
				v57 = ceq_r(orr_r(v49, ceq_r(v53, splat(2u32 as u32))), R([vdupq_n_u32(0); 2]));
				v58 = and_r(v41, v57);
				v59 = any(&v58);
				if v59 {
					v64 = lda_u64(v16, v58);
					v70 = lda_u32(add64(v64, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v58);
					v71 = bsl_r(v58, v70, v40);
					v72 = orr_r(v39, v58);
					(v75, v76) = (v72, v71);
					break 'b9;
				} else {
					(v75, v76) = (v39, v40);
					break 'b9;
				}
			}
			v77 = bic_r(v41, v75);
			v78 = any(&v77);
			if v78 {
				v80 = lda_u64(v16, v77);
				v81 = i164286bbddd98e8f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v77, v80, a2, a3, a4);
				v82 = bsl_r(v77, v81, v76);
				v62 = v82;
				break 'b8;
			} else {
				v62 = v76;
				break 'b8;
			}
		} else {
			v62 = v40;
			break 'b8;
		}
	}
	return v62;
}

/// `sk_add_shared`, called.
pub(super) unsafe fn ic1ed2c8909fecdb8(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i83d8625f42f4fe25(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `wave_source_count_items_inner`, called.
pub(super) unsafe fn ic1ff447f71858982(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<2>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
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
			if v59 {
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words2(v118)[first(&v58) & 7] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (cx.fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words2(v152)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_enc_items_inner`, called.
pub(super) unsafe fn ic228ced4c4bd355a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = ic3b7037129a41090(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `wave_filter_write`'s chunk of every lane.
pub(super) unsafe fn ic2348ea223c3211d(cx: Cx) {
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
	if91382754d0e9f80(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ic_run_start`, called.
pub(super) unsafe fn ic24a4b842d4103c8(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

