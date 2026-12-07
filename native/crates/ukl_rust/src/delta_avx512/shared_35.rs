//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i672e43acd5566562(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v57: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v120: R<1>;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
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
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u32;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: u32;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v219: u32;
	let mut v221: R<1>;
	let mut v223: u32;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v276: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: bool;
	let mut v301: bool;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v446: u32;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v314: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v370: R<1>;
	let mut v371: u32;
	let mut v364: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v320: u32;
	let mut v323: R<2>;
	let mut v372: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v475: u32;
	let mut v476: u64;
	let mut v477: u64;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v484: R<2>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v496: R<1>;
	let mut v502: R<1>;
	let mut v508: R<1>;
	let mut v514: R<1>;
	let mut v516: R<2>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v522: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v407: R<1>;
	let mut v408: u32;
	let mut v526: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v394: R<2>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v374: R<1>;
	let mut v377: R<2>;
	let mut v386: R<1>;
	let mut v409: bool;
	let mut v405: R<1>;
	let mut v543: R<1>;
	let mut v545: R<2>;
	let mut v550: R<1>;
	let mut v556: R<1>;
	let mut v573: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v581: R<1>;
	let mut v582: u32;
	let mut v400: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v561: u32;
	let mut v562: u64;
	let mut v563: R<2>;
	let mut v565: R<1>;
	let mut v583: bool;
	let mut v429: R<2>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v411: R<1>;
	let mut v414: R<2>;
	let mut v571: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: bool;
	let mut v435: u32;
	let mut v595: R<2>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v601: u32;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v617: R<2>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v628: u32;
	let mut v629: u64;
	let mut v630: R<2>;
	let mut v631: u64;
	let mut v636: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v654: u32;
	let mut v655: u64;
	let mut v656: u32;
	let mut v657: u64;
	let mut v659: u32;
	v14 = k;
	v57 = 0u32;
	v75 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v77 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3 as u64)) as *const u32).read_unaligned();
	v79 = (fp as u64).wrapping_add(7936);
	v80 = (fp as u64).wrapping_add(50176);
	ic086693179f2f1dc(cx, fp.wrapping_add(33280), v14, v79.wrapping_sub(v80));
	v83 = fla((fp as u64).wrapping_add(7936), 176);
	v84 = (l64(v83)[first(&v14) & 15] as u64);
	core::ptr::copy((v84 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	v86 = if762121b01fc084b(cx, fp.wrapping_add(33280), v14, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v90 = id2ad57e00e046617(cx, fp.wrapping_add(33280), v14, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v75) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v77) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v107 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v108 = (v107 != 0u32);
			if v108 {
				v115 = v108;
				break 'b5;
			} else {
				v112 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v113 = (v112 != 0u32);
				v115 = v113;
				break 'b5;
			}
		}
		if v115 {
			return ;
		} else {
			v120 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(16u32) as u32), a28);
			v125 = (((v104.wrapping_add((((0u32.wrapping_add(v78) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v127 = cge_r(v120, splat(v125 as u32));
			v128 = and_r(v14, v127);
			v129 = bic_r(v14, v128);
			v130 = any(&v129);
			if v130 {
				v133 = (((v94.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v133);
				v136 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v136);
				v139 = (((v94.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v139);
				v142 = (((v94.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v142);
				v145 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v146 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v145);
				v148 = (((v94.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v149 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v129, v79, v148);
				v150 = v146.wrapping_add(324u64);
				v151 = (((v150 as u64)) as *const u32).read_unaligned();
				v155 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v151 as u32), v120), splat(3u32 as u32))));
				v158 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v129, v155), 1);
				v161 = cne_r(R([{ let r = 0usize; vshlq_u32(v158.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(6u32 as u32));
				v162 = and_r(v129, v161);
				v163 = orr_r(v128, v162);
				v164 = bic_r(v129, v163);
				v165 = any(&v164);
				if v165 {
					v168 = (((v97 as u64)) as *const u32).read_unaligned();
					v170 = (((v97.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v171 = id4ba4ad76c7e3da9(cx, fp.wrapping_add(33280), v164, v134, v143, v146, v120, v168);
					v172 = ia437266e32228d99(cx, fp.wrapping_add(33280), v164, v134, v143, v146, v120, v168, v170);
					v173 = cne_r(v172, splat(4294967295u32 as u32));
					v175 = and_r(v173, cne_r(v172, splat(4294967294u32 as u32)));
					v177 = and_r(v175, cne_r(v172, splat(4294967293u32 as u32)));
					v181 = ceq_r(and_r(v177, cne_r(v172, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v182 = and_r(v164, v181);
					v183 = orr_r(v163, v182);
					v184 = bic_r(v164, v183);
					v185 = any(&v184);
					if v185 {
						'b18: {
							v188 = (((v150 as u64)) as *const u32).read_unaligned();
							v192 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v188 as u32), v120), splat(0u32 as u32))));
							v195 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v184, v192), 1);
							v196 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(33280), v184, v134, v195, v168);
							v197 = and_r(v158, splat(268435455u32 as u32));
							v198 = add_r(v196, splat(8u32 as u32));
							v201 = ldg_u32_o((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v184, v198), 1);
							v202 = v94.wrapping_add(56u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v203);
							v205 = v94.wrapping_add(60u64);
							v206 = (((v205 as u64)) as *const u32).read_unaligned();
							v207 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v206);
							v209 = (((v94.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v210 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v184, v79, v209);
							v211 = (fp as u64).wrapping_add(23552);
							v212 = (fp as u64).wrapping_add(36864);
							i27403fcc039bc34a(cx, fp.wrapping_add(33280), v184, v94, v204, v207, 5u32, v170, 2u32, v210, v211.wrapping_sub(v212));
							v215 = fla((fp as u64).wrapping_add(23552), 56);
							v216 = (l64(v215)[first(&v184) & 15] as u64);
							core::ptr::copy((v216 as u64) as *const u8, (v211 as u64) as *mut u8, 56);
							v219 = (((v211.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v221 = add_r(splat(v170.wrapping_mul(8u32) as u32), v172);
							v223 = (((v143.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v226 = add_r(add_r(splat(v223 as u32), mul_r(splat(128u32 as u32), v221)), splat(8u32 as u32));
							v229 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v184, v226), 1);
							v230 = cne_r(v229, splat(0u32 as u32));
							v231 = i860427cd393c593f(cx, fp.wrapping_add(33280), v184, splat64(v134 as u64), v143, v146, v120, v168);
							v233 = cne_r(v231, splat(4294967295u32 as u32));
							v234 = and_r(v184, v233);
							v235 = any(&v234);
							if v235 {
								v238 = ibe21b429bbb17efa(cx, fp.wrapping_add(33280), v234, v79, v134, v137, v140, v143, v211, v146, v149, v120, v168, v170);
								v240 = ceq_r(v238, splat(4294967295u32 as u32));
								v241 = and_r(v234, v240);
								v242 = orr_r(v183, v241);
								v243 = bic_r(v234, v242);
								v244 = any(&v243);
								if v244 {
									'b24: {
										v251 = mul_r(splat(4u32 as u32), v238);
										v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(2u32 as u32))));
										v257 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v254), 1);
										v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
										v261 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(1u32 as u32))));
										v264 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v261), 1);
										v267 = add64(v258, sx64(v264));
										v268 = cne_r(v197, splat(268435455u32 as u32));
										v271 = and_r(v268, cne_r(v197, splat(268435454u32 as u32)));
										v272 = and_r(v243, v271);
										v273 = any(&v272);
										if v273 {
											v276 = add_r(splat(5u32 as u32), v172);
											v280 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v276.0[r], v272.0[r]) }]);
											v281 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v272, v79, v280);
											(v299, v300) = (v272, 0u32);
											'l23: loop {
												'b35: {
													v301 = any(&v299);
													if v301 {
														v309 = clt_r(splat(v300 as u32), v201);
														v310 = and_r(v299, v309);
														v311 = any(&v310);
														if v311 {
															v314 = i83199650982907a2(cx, fp.wrapping_add(33280), v310, v79, v134, v137, v140, v143, v211, v146, v120, v196, v300);
															ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v310, v281, v197, splat(v300 as u32), v314);
															v316 = bic_r(v310, v242);
															v317 = any(&v316);
															if v317 {
																v320 = v300.wrapping_add(1u32);
																(v299, v300) = (v316, v320);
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
													v303 = bic_r(v272, v242);
													v304 = v230;
													v305 = and_r(v303, v304);
													v306 = any(&v305);
													if v306 {
														v323 = i159c420fa3320016(cx, fp.wrapping_add(33280), v305, v79, v134, v143, v211, v146, v120);
														ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v305, v281, v197, v201, v323);
														break 'b47;
													} else {
														break 'b47;
													}
												}
												v328 = eq64(v258, splat64((0i64 as i64) as u64));
												v329 = bic_r(v303, v328);
												v330 = bsl_r(v329, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v332 = lda_u64_o(add64(v281, splat64(600u64 as u64)), v303);
												sta_u32_o(add64(v281, add64(v332, cat_w(mul_r(splat(4u32 as u32), v197), R([vdupq_n_u32(0); 1])))), v303, v330);
												i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v303, v281, v197, v330);
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
									v286 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v251, splat(3u32 as u32))));
									v289 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v243, v286), 1);
									v290 = eq64(v258, v267);
									v293 = orr_r(v290, ceq_r(v289, splat(268435455u32 as u32)));
									v294 = and_r(v243, v293);
									v295 = orr_r(v242, v294);
									v296 = bic_r(v243, v295);
									v297 = any(&v296);
									if v297 {
										'b44: {
											v341 = i860427cd393c593f(cx, fp.wrapping_add(35328), v296, splat64(v134 as u64), v143, v146, v120, v168);
											v345 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v341), splat(4u32 as u32))));
											v348 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v296, v345), 1);
											v350 = add_r(splat(5u32 as u32), and_r(v348, splat(7)));
											v354 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v350.0[r], v296.0[r]) }]);
											v355 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v296, v79, v354);
											v357 = lt64s(splat64((0i64 as i64) as u64), v258);
											v358 = and_r(v296, v357);
											v359 = any(&v358);
											if v359 {
												(v370, v371) = (v358, 0u32);
												'l43: loop {
													'b57: {
														v372 = any(&v370);
														if v372 {
															v389 = clt_r(splat(v371 as u32), v201);
															v390 = and_r(v370, v389);
															v391 = any(&v390);
															if v391 {
																v394 = i83199650982907a2(cx, fp.wrapping_add(33280), v390, v79, v134, v137, v140, v143, v211, v146, v120, v196, v371);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v390, v355, v289, splat(v371 as u32), v394);
																v396 = bic_r(v390, v295);
																v397 = any(&v396);
																if v397 {
																	v400 = v371.wrapping_add(1u32);
																	(v370, v371) = (v396, v400);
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
													v374 = bic_r(v358, v295);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v374, v355, v289, v201, v258);
													v377 = lda_u64(add64(v355, splat64(600u64 as u64)), v374);
													sta_u32_o(add64(v355, add64(v377, cat_w(mul_r(splat(4u32 as u32), v289), R([vdupq_n_u32(0); 1])))), v374, splat((-1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v374, v355, v289, splat((-1i64 as i32) as u32));
													v386 = bsl_r(v374, add_r(v289, splat(1u32 as u32)), v289);
													v364 = v386;
													break 'b44;
												}
											} else {
												v364 = v289;
												break 'b44;
											}
										}
										'b59: {
											v366 = lt64s(splat64((0i64 as i64) as u64), v267);
											v367 = and_r(v296, v366);
											v368 = any(&v367);
											if v368 {
												(v407, v408) = (v367, 0u32);
												'l58: loop {
													'b72: {
														v409 = any(&v407);
														if v409 {
															v424 = clt_r(splat(v408 as u32), v201);
															v425 = and_r(v407, v424);
															v426 = any(&v425);
															if v426 {
																v429 = i83199650982907a2(cx, fp.wrapping_add(33280), v425, v79, v134, v137, v140, v143, v211, v146, v120, v196, v408);
																ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v425, v355, v364, splat(v408 as u32), v429);
																v431 = bic_r(v425, v295);
																v432 = any(&v431);
																if v432 {
																	v435 = v408.wrapping_add(1u32);
																	(v407, v408) = (v431, v435);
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
													v411 = bic_r(v367, v295);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v411, v355, v364, v201, v267);
													v414 = lda_u64(add64(v355, splat64(600u64 as u64)), v411);
													sta_u32_o(add64(v355, add64(v414, cat_w(mul_r(splat(4u32 as u32), v364), R([vdupq_n_u32(0); 1])))), v411, splat((1i64 as i32) as u32));
													i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v411, v355, v364, splat((1i64 as i32) as u32));
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
										v405 = orr_r(v295, v296);
										v247 = v405;
										break 'b18;
									} else {
										v247 = v295;
										break 'b18;
									}
								} else {
									v247 = v242;
									break 'b18;
								}
							} else {
								v247 = v183;
								break 'b18;
							}
						}
						v248 = bic_r(v184, v247);
						v249 = any(&v248);
						if v249 {
							v439 = ceq_r(v197, splat(268435455u32 as u32));
							v440 = and_r(v248, v439);
							v441 = orr_r(v247, v440);
							v442 = bic_r(v248, v441);
							v443 = any(&v442);
							if v443 {
								'b38: {
									v446 = (((v150 as u64)) as *const u32).read_unaligned();
									v450 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v446 as u32), v120), splat(2u32 as u32))));
									v453 = ldg_u32_o((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v442, v450), 1);
									v455 = v453;
									v456 = id6376222f8be3444(cx, fp.wrapping_add(33280), v442, v134, v143, v146, v120, v168, v170);
									v457 = i778367b4a324495a(cx, fp.wrapping_add(33280), v442, v79, v134, v137, v140, v143, v211, v146, v149, v120, v196, v456, v168, v170);
									v459 = and_r(v230, splat(if ((v219 != 0u32)) { u32::MAX } else { 0 }));
									v460 = v459;
									v461 = and_r(v442, v460);
									v462 = any(&v461);
									if v462 {
										v465 = fla((fp as u64).wrapping_add(28160), 128);
										v466 = ide052739d2d5799a(cx, fp.wrapping_add(33280), v461, splat64(v79 as u64), splat64(v134 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v146 as u64), v120, v196, v465);
										break 'b38;
									} else {
										break 'b38;
									}
								}
								'b54: {
									v469 = v455;
									v471 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v469.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v472 = and_r(v442, v471);
									v473 = any(&v472);
									if v473 {
										'b60: {
											v475 = (((v202 as u64)) as *const u32).read_unaligned();
											v476 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v472, v79, v475);
											v477 = (fp as u64).wrapping_add(33280);
											core::ptr::copy((v79 as u64) as *const u8, (v477 as u64) as *mut u8, 176);
											v479 = mul_r(splat(8u32 as u32), v171);
											v482 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32))));
											v484 = add64(splat64(v143 as u64), cat_w(v482, R([vdupq_n_u32(0); 1])));
											v485 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v472, v482), 1);
											v486 = ic3400555c7563b12(cx, fp.wrapping_add(40960), v472, v477, v149, v457, v201, v485);
											v487 = mul_r(splat(8u32 as u32), v197);
											v490 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(0u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v490, 1, v472, v171);
											v496 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(1u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v496, 1, v472, v486);
											v502 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(2u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v502, 1, v472, splat(0u32 as u32));
											v508 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(3u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v508, 1, v472, splat(268435455u32 as u32));
											v514 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(4u32 as u32))));
											v516 = add64(splat64(v476 as u64), cat_w(v514, R([vdupq_n_u32(0); 1])));
											v517 = and_r(v472, v460);
											v518 = bic_r(v472, v460);
											v519 = any(&v517);
											if v519 {
												v526 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v517, v482), 1);
												v529 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32))));
												v532 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v517, v529), 1);
												v534 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(33280), v517, v79, v526, v486, sub_r(v532, splat(1u32 as u32)));
												v535 = lo::<1, 2>(v534);
												v538 = v535;
												break 'b60;
											} else {
												v538 = splat(v57 as u32);
												break 'b60;
											}
										}
										'b73: {
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v514, 1, v472, bsl_r(v518, splat(0u32 as u32), v538));
											v543 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(5u32 as u32))));
											v545 = add64(splat64(v476 as u64), cat_w(v543, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v543, 1, v472, bsl_r(v518, splat(0u32 as u32), splat(1u32 as u32)));
											v550 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(6u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v550, 1, v472, splat(0u32 as u32));
											v556 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v487, splat(7u32 as u32))));
											stg_u32_o((0u64.wrapping_add((v476 as u64))) as *mut u8, v556, 1, v472, splat(0u32 as u32));
											if v519 {
												v561 = (((v205 as u64)) as *const u32).read_unaligned();
												v562 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v517, v79, v561);
												v563 = fla((fp as u64).wrapping_add(28160), 128);
												v565 = orr_r(splat(2147483648u32 as u32), R([{ let r = 0usize; vshlq_u32(v172.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]));
												ie51a760773bc729f(cx, fp.wrapping_add(33280), v517, splat64(v79 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v562 as u64), v172, v563, v201, splat(if false { u32::MAX } else { 0 }), orr_r(v565, add_r(v197, splat(1u32 as u32))));
												break 'b73;
											} else {
												break 'b73;
											}
										}
										v571 = orr_r(v441, v472);
										v522 = v571;
										break 'b54;
									} else {
										v522 = v441;
										break 'b54;
									}
								}
								v523 = bic_r(v442, v522);
								v524 = any(&v523);
								if v524 {
									v573 = add_r(splat(5u32 as u32), v172);
									v577 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v573.0[r], v523.0[r]) }]);
									v578 = i67af165203c5a94a(cx, fp.wrapping_add(33280), v523, v79, v577);
									(v581, v582) = (v523, 0u32);
									'l69: loop {
										'b80: {
											v583 = any(&v581);
											if v583 {
												v590 = clt_r(splat(v582 as u32), v201);
												v591 = and_r(v581, v590);
												v592 = any(&v591);
												if v592 {
													v595 = i83199650982907a2(cx, fp.wrapping_add(33280), v591, v79, v134, v137, v140, v143, v211, v146, v120, v196, v582);
													ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v591, v578, v197, splat(v582 as u32), v595);
													v597 = bic_r(v591, v522);
													v598 = any(&v597);
													if v598 {
														v601 = v582.wrapping_add(1u32);
														(v581, v582) = (v597, v601);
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
											v585 = v230;
											v586 = and_r(v523, v585);
											v587 = any(&v586);
											if v587 {
												v607 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v457), splat(2u32 as u32))));
												v610 = ldg_u32_o((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v586, v607), 1);
												ic4f3c2be2243b9ca(cx, fp.wrapping_add(33280), v586, v578, v197, v201, cat_w(sub_r(splat(4294967295u32 as u32), v610), R([vdupq_n_u32(0); 1])));
												break 'b85;
											} else {
												break 'b85;
											}
										}
										'b88: {
											v617 = lda_u64_o(add64(v578, splat64(600u64 as u64)), v523);
											sta_u32_o(add64(v578, add64(v617, cat_w(mul_r(splat(4u32 as u32), v197), R([vdupq_n_u32(0); 1])))), v523, v469);
											i50e1d3edca99a4ea(cx, fp.wrapping_add(34816), v523, v578, v197, v469);
											v625 = and_r(v523, v460);
											v626 = any(&v625);
											if v626 {
												v628 = (((v205 as u64)) as *const u32).read_unaligned();
												v629 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v625, v79, v628);
												v630 = fla((fp as u64).wrapping_add(28160), 128);
												v631 = (fp as u64).wrapping_add(33280);
												core::ptr::copy((v79 as u64) as *const u8, (v631 as u64) as *mut u8, 176);
												v636 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v171), splat(2u32 as u32))));
												v639 = ldg_u32_o((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v625, v636), 1);
												v640 = ic3400555c7563b12(cx, fp.wrapping_add(40960), v625, v631, v149, v457, v201, v639);
												v641 = cne_r(v640, splat(4294967295u32 as u32));
												v642 = R([{ let r = 0usize; vshlq_u32(v172.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))) }]);
												ie51a760773bc729f(cx, fp.wrapping_add(33280), v625, splat64(v79 as u64), splat64(v143 as u64), splat64(v211 as u64), splat64(v629 as u64), v172, v630, v201, v641, orr_r(v642, add_r(v197, splat(1u32 as u32))));
												break 'b88;
											} else {
												break 'b88;
											}
										}
										v650 = and_r(v459, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v469.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]));
										v651 = and_r(v523, v650);
										v652 = any(&v651);
										if v652 {
											v654 = (((v205 as u64)) as *const u32).read_unaligned();
											v655 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v651, v79, v654);
											v656 = (((v202 as u64)) as *const u32).read_unaligned();
											v657 = icf4e1a1928d3c175(cx, fp.wrapping_add(33280), v651, v79, v656);
											v659 = (((v657.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
											i8426fd598ab6b13c(cx, fp.wrapping_add(33280), v651, splat64(v655 as u64), splat(v659 as u32), v172, v578, v197);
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

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67472dd250105d7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<2>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i36eb1334d1e3747b(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = i31ef6102826fb309(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R([{ let r = 0usize; vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)) }]);
								v58 = i76f3d0051a73f807(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = i31ef6102826fb309(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											i9b5d36af3f054f1d(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v108.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							i3c81e88fbc5eb5a4(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i674b0cbf98a31d8b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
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
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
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
						(v12, v13, v14) = (v36, v31, v32);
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

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6756ce1c0a1c57b0(cx: Cx) {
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
	i5cdcf7e540e4aebb(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67af165203c5a94a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v131: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<2>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<2>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<2>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<2>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<2>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<2>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<2>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<2>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<2>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v432: R<2>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<2>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<2>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<2>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<2>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<2>;
	let mut v574: u32;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<2>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<2>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = iaa80a696a61d2a3d(cx, fp.wrapping_add(6656), v21, v48, a1);
		v93 = lda_u64_o(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<1, 2>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<1, 2>(v93)), R([vdupq_n_u32(0); 1])));
}

/// `merge_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e21750ac98595b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i4d5034dab9246b1a(cx, fp.wrapping_add(26112), v2, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i46e847efe76c9464(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v24 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v16 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = v24;
			break 'b3;
		}
	}
	return v36;
}

