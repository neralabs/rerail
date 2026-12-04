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
pub(super) unsafe fn i73fb8e4744b4469e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v56: u32;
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
	let mut v206: R<2>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v229: u64;
	let mut v234: R<1>;
	let mut v236: u32;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: bool;
	let mut v313: bool;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v468: u32;
	let mut v472: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v357: R<1>;
	let mut v361: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v380: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v388: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v501: u32;
	let mut v502: u64;
	let mut v503: R<2>;
	let mut v505: R<1>;
	let mut v508: R<1>;
	let mut v510: R<2>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v516: R<1>;
	let mut v522: R<1>;
	let mut v528: R<1>;
	let mut v534: R<1>;
	let mut v540: R<1>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v548: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v558: R<1>;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v564: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v412: u32;
	let mut v413: R<2>;
	let mut v415: R<1>;
	let mut v416: bool;
	let mut v390: R<1>;
	let mut v392: u32;
	let mut v394: R<2>;
	let mut v399: R<2>;
	let mut v400: i32;
	let mut v404: R<1>;
	let mut v429: bool;
	let mut v425: R<1>;
	let mut v569: R<1>;
	let mut v571: R<2>;
	let mut v576: R<1>;
	let mut v582: R<1>;
	let mut v599: R<1>;
	let mut v603: R<1>;
	let mut v604: R<2>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v420: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v587: u32;
	let mut v588: u64;
	let mut v589: R<2>;
	let mut v591: R<1>;
	let mut v609: bool;
	let mut v449: u32;
	let mut v450: R<2>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v431: R<1>;
	let mut v434: R<2>;
	let mut v597: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v457: R<1>;
	let mut v620: u32;
	let mut v621: R<2>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v628: R<1>;
	let mut v634: R<1>;
	let mut v637: R<1>;
	let mut v643: R<1>;
	let mut v645: R<2>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v657: u32;
	let mut v658: u64;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v665: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v683: u32;
	let mut v684: u64;
	let mut v685: u32;
	let mut v686: u64;
	let mut v688: u32;
	v13 = k;
	v56 = 0u32;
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
				v175 = i348bbf6b7dbc10ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
				v176 = i094848b9521fafa1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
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
						v192 = (((v154 as u64)) as *const u32).read_unaligned();
						v196 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v192 as u32), v105), splat(0u32 as u32))));
						v199 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v188, v196), 1);
						v200 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), v199, splat(v172 as u32));
						v201 = and_r(v162, splat(268435455u32 as u32));
						v202 = add_r(v200, splat(8u32 as u32));
						v205 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v202), 1);
						v206 = fla(cx.fp as u64 + 23552, 48);
						v207 = v91.wrapping_add(56u64);
						v208 = (((v207 as u64)) as *const u32).read_unaligned();
						v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v208);
						v210 = v91.wrapping_add(60u64);
						v211 = (((v210 as u64)) as *const u32).read_unaligned();
						v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v77, v211);
						v213 = fla(cx.fp as u64 + 25088, 48);
						v215 = splat(if ((v209 == v209)) { u32::MAX } else { 0 });
						v216 = bic_r(v188, v215);
						v218 = splat(if ((v212 == v212)) { u32::MAX } else { 0 });
						v219 = bic_r(v188, v218);
						v220 = orr_r(v216, v219);
						v221 = any(&v220);
						if v221 {
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, splat64(v209 as u64), splat64(v212 as u64), 5u32, v174, 2u32);
							v225 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), at((cx.fp as u64 + 35840), iota(0), 48), &v188, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
							v229 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v229 as u64); 16], &v188, 48);
							break 'b17;
						}
					}
					'b22: {
						cpy(at((cx.fp as u64 + 23552), iota(0), 48), at((cx.fp as u64 + 25088), iota(0), 48), &v188, 48);
						v234 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v236 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v239 = add_r(add_r(splat(v236 as u32), mul_r(splat(128u32 as u32), v234)), splat(8u32 as u32));
						v242 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v239), 1);
						v243 = cne_r(v242, splat(0u32 as u32));
						v244 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
						v246 = cne_r(v244, splat(4294967295u32 as u32));
						v247 = and_r(v188, v246);
						v248 = any(&v247);
						if v248 {
							v250 = i9d8b3b106474cf98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v247, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v172, v174);
							v252 = ceq_r(v250, splat(4294967295u32 as u32));
							v253 = and_r(v247, v252);
							v254 = orr_r(v187, v253);
							v255 = bic_r(v247, v254);
							v256 = any(&v255);
							if v256 {
								'b28: {
									v263 = mul_r(splat(4u32 as u32), v250);
									v266 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(2u32 as u32))));
									v269 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v266), 1);
									v270 = cat_w(v269, R([vdupq_n_u32(0); 1]));
									v273 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(1u32 as u32))));
									v276 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v273), 1);
									v279 = add64(v270, sx64(v276));
									v280 = cne_r(v201, splat(268435455u32 as u32));
									v283 = and_r(v280, cne_r(v201, splat(268435454u32 as u32)));
									v284 = and_r(v255, v283);
									v285 = any(&v284);
									if v285 {
										v288 = add_r(splat(5u32 as u32), v176);
										v292 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v284, v288), 4);
										v293 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v284, v77, v292);
										(v311, v312) = (v284, splat(0u32 as u32));
										'l27: loop {
											'b39: {
												v313 = any(&v311);
												if v313 {
													v321 = clt_r(v312, v205);
													v322 = and_r(v311, v321);
													v323 = any(&v322);
													if v323 {
														v326 = (words1(v312)[first(&v322)] as u32);
														v327 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v322, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v326);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v322, v293, v201, v312, v327);
														v329 = bic_r(v322, v254);
														v330 = any(&v329);
														if v330 {
															v334 = bsl_r(v329, add_r(v312, splat(1u32 as u32)), v312);
															(v311, v312) = (v329, v334);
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
												v315 = bic_r(v284, v254);
												v316 = v243;
												v317 = and_r(v315, v316);
												v318 = any(&v317);
												if v318 {
													v337 = idc6904ece714d72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v317, splat64(v77 as u64), splat64(v138 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v317, v293, v201, v205, v337);
													break 'b51;
												} else {
													break 'b51;
												}
											}
											v342 = eq64(v270, splat64((0i64 as i64) as u64));
											v343 = bic_r(v315, v342);
											v345 = bsl_r(v343, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v347 = lda_u64(add64(v293, splat64(600u64 as u64)), v315);
											v352 = add64(v293, add64(v347, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
											v353 = v345;
											sta_u32(v352, v315, v353);
											i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v315, v293, v201, v353);
											break 'b28;
										}
									} else {
										break 'b28;
									}
								}
								v298 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v263, splat(3u32 as u32))));
								v301 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v255, v298), 1);
								v302 = eq64(v270, v279);
								v305 = orr_r(v302, ceq_r(v301, splat(268435455u32 as u32)));
								v306 = and_r(v255, v305);
								v307 = orr_r(v254, v306);
								v308 = bic_r(v255, v307);
								v309 = any(&v308);
								if v309 {
									'b48: {
										v357 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v308, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
										v361 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v357), splat(4u32 as u32))));
										v364 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v308, v361), 1);
										v366 = add_r(splat(5u32 as u32), and_r(v364, splat(7)));
										v370 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v308, v366), 4);
										v371 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v77, v370);
										v373 = lt64s(splat64((0i64 as i64) as u64), v270);
										v374 = and_r(v308, v373);
										v375 = any(&v374);
										if v375 {
											(v386, v387) = (v374, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v388 = any(&v386);
													if v388 {
														v407 = clt_r(v387, v205);
														v408 = and_r(v386, v407);
														v409 = any(&v408);
														if v409 {
															v412 = (words1(v387)[first(&v408)] as u32);
															v413 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v412);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v408, v371, v301, v387, v413);
															v415 = bic_r(v408, v307);
															v416 = any(&v415);
															if v416 {
																v420 = bsl_r(v415, add_r(v387, splat(1u32 as u32)), v387);
																(v386, v387) = (v415, v420);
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
												v390 = bic_r(v374, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v390, v371, v301, v205, v270);
												v392 = ((-1i64 as i32) as u32);
												v394 = lda_u64(add64(v371, splat64(600u64 as u64)), v390);
												v399 = add64(v371, add64(v394, cat_w(mul_r(splat(4u32 as u32), v301), R([vdupq_n_u32(0); 1]))));
												v400 = (v392 as i32);
												sta_u32(v399, v390, splat(v400 as u32));
												i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v390, v371, v301, splat(v400 as u32));
												v404 = bsl_r(v390, add_r(v301, splat(1u32 as u32)), v301);
												v380 = v404;
												break 'b48;
											}
										} else {
											v380 = v301;
											break 'b48;
										}
									}
									'b63: {
										v382 = lt64s(splat64((0i64 as i64) as u64), v279);
										v383 = and_r(v308, v382);
										v384 = any(&v383);
										if v384 {
											(v427, v428) = (v383, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v429 = any(&v427);
													if v429 {
														v444 = clt_r(v428, v205);
														v445 = and_r(v427, v444);
														v446 = any(&v445);
														if v446 {
															v449 = (words1(v428)[first(&v445)] as u32);
															v450 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v445, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v449);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v445, v371, v380, v428, v450);
															v452 = bic_r(v445, v307);
															v453 = any(&v452);
															if v453 {
																v457 = bsl_r(v452, add_r(v428, splat(1u32 as u32)), v428);
																(v427, v428) = (v452, v457);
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
												v431 = bic_r(v383, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v431, v371, v380, v205, v279);
												v434 = lda_u64(add64(v371, splat64(600u64 as u64)), v431);
												sta_u32(add64(v371, add64(v434, cat_w(mul_r(splat(4u32 as u32), v380), R([vdupq_n_u32(0); 1])))), v431, splat((1i64 as i32) as u32));
												i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v431, v371, v380, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v425 = orr_r(v307, v308);
									v259 = v425;
									break 'b22;
								} else {
									v259 = v307;
									break 'b22;
								}
							} else {
								v259 = v254;
								break 'b22;
							}
						} else {
							v259 = v187;
							break 'b22;
						}
					}
					v260 = bic_r(v188, v259);
					v261 = any(&v260);
					if v261 {
						v461 = ceq_r(v201, splat(268435455u32 as u32));
						v462 = and_r(v260, v461);
						v463 = orr_r(v259, v462);
						v464 = bic_r(v260, v463);
						v465 = any(&v464);
						if v465 {
							'b42: {
								v468 = (((v154 as u64)) as *const u32).read_unaligned();
								v472 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v468 as u32), v105), splat(2u32 as u32))));
								v475 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v464, v472), 1);
								v477 = v475;
								v478 = ie1311c0603058baf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
								v479 = ia26dbc0acc7a063e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v464, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v200, v478, v172, v174);
								v480 = v243;
								v481 = and_r(v464, v480);
								v482 = fla(cx.fp as u64 + 23584, 48);
								v483 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v485 = and_r(v243, cne_r(v483, splat(0u32 as u32)));
								v486 = v485;
								v487 = and_r(v464, v486);
								v488 = any(&v487);
								if v488 {
									v491 = fla(cx.fp as u64 + 27648, 128);
									v492 = ifd06e5efc5d116e3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v487, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v491);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v495 = v477;
								v497 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v495.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v498 = and_r(v464, v497);
								v499 = any(&v498);
								if v499 {
									'b64: {
										v501 = (((v207 as u64)) as *const u32).read_unaligned();
										v502 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v498, v77, v501);
										v503 = fla(cx.fp as u64 + 32768, 176);
										cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v77 as u64); 16], &v498, 176);
										v505 = mul_r(splat(8u32 as u32), v175);
										v508 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(2u32 as u32))));
										v510 = add64(splat64(v147 as u64), cat_w(v508, R([vdupq_n_u32(0); 1])));
										v511 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v498, v508), 1);
										v512 = iea19cbff11a7a983(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v498, v503, splat64(v153 as u64), v479, v205, v511);
										v513 = mul_r(splat(8u32 as u32), v201);
										v516 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(0u32 as u32))));
										{ let i = words1(v516); stj_u32(v498, v175, |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v522 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(1u32 as u32))));
										{ let i = words1(v522); stj_u32(v498, v512, |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v528 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(2u32 as u32))));
										{ let i = words1(v528); stj_u32(v498, splat(0u32 as u32), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v534 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(3u32 as u32))));
										{ let i = words1(v534); stj_u32(v498, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v540 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(4u32 as u32))));
										v542 = add64(splat64(v502 as u64), cat_w(v540, R([vdupq_n_u32(0); 1])));
										v543 = and_r(v498, v486);
										v544 = bic_r(v498, v486);
										v545 = any(&v543);
										if v545 {
											v552 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v543, v508), 1);
											v555 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v505, splat(1u32 as u32))));
											v558 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v543, v555), 1);
											v560 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v543, v77, v552, v512, sub_r(v558, splat(1u32 as u32)));
											v561 = lo::<1, 2>(v560);
											v564 = v561;
											break 'b64;
										} else {
											v564 = splat(v56 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words1(v540); stj_u32(v498, bsl_r(v544, splat(0u32 as u32), v564), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v569 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(5u32 as u32))));
										v571 = add64(splat64(v502 as u64), cat_w(v569, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v569); stj_u32(v498, bsl_r(v544, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v576 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(6u32 as u32))));
										{ let i = words1(v576); stj_u32(v498, splat(0u32 as u32), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v582 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v513, splat(7u32 as u32))));
										{ let i = words1(v582); stj_u32(v498, splat(0u32 as u32), |j| ((0u64.wrapping_add((v502 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v545 {
											v587 = (((v210 as u64)) as *const u32).read_unaligned();
											v588 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v543, v77, v587);
											v589 = fla(cx.fp as u64 + 27648, 128);
											v591 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i55318c8f8e76dce1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v543, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v588 as u64), v176, v589, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v591, add_r(v201, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v597 = orr_r(v463, v498);
									v548 = v597;
									break 'b58;
								} else {
									v548 = v463;
									break 'b58;
								}
							}
							v549 = bic_r(v464, v548);
							v550 = any(&v549);
							if v550 {
								v599 = add_r(splat(5u32 as u32), v176);
								v603 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v549, v599), 4);
								v604 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v549, v77, v603);
								(v607, v608) = (v549, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v609 = any(&v607);
										if v609 {
											v615 = clt_r(v608, v205);
											v616 = and_r(v607, v615);
											v617 = any(&v616);
											if v617 {
												v620 = (words1(v608)[first(&v616)] as u32);
												v621 = i5e8073826e03baee(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v616, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v620);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v616, v604, v201, v608, v621);
												v623 = bic_r(v616, v548);
												v624 = any(&v623);
												if v624 {
													v628 = bsl_r(v623, add_r(v608, splat(1u32 as u32)), v608);
													(v607, v608) = (v623, v628);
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
										v611 = and_r(v549, v480);
										v612 = any(&v611);
										if v612 {
											v634 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v479), splat(2u32 as u32))));
											v637 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v611, v634), 1);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v611, v604, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v637), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v643 = v495;
										v645 = lda_u64(add64(v604, splat64(600u64 as u64)), v549);
										v650 = add64(v604, add64(v645, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v651 = v643;
										sta_u32(v650, v549, v651);
										i35ea26f7c2ef3a52(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v549, v604, v201, v651);
										v654 = and_r(v549, v486);
										v655 = any(&v654);
										if v655 {
											v657 = (((v210 as u64)) as *const u32).read_unaligned();
											v658 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v654, v77, v657);
											v659 = fla(cx.fp as u64 + 27648, 128);
											v660 = fla(cx.fp as u64 + 32768, 176);
											cpy(at((cx.fp as u64 + 32768), iota(0), 176), [(v77 as u64); 16], &v654, 176);
											v665 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v175), splat(2u32 as u32))));
											v668 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v654, v665), 1);
											v669 = iea19cbff11a7a983(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v654, v660, splat64(v153 as u64), v479, v205, v668);
											v670 = cne_r(v669, splat(4294967295u32 as u32));
											v671 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i55318c8f8e76dce1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v654, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v658 as u64), v176, v659, v205, v670, orr_r(v671, add_r(v201, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v679 = and_r(v485, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v495.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v680 = and_r(v549, v679);
									v681 = any(&v680);
									if v681 {
										v683 = (((v210 as u64)) as *const u32).read_unaligned();
										v684 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v680, v77, v683);
										v685 = (((v207 as u64)) as *const u32).read_unaligned();
										v686 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v680, v77, v685);
										v688 = (((v686.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i747190a06b878bfe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v680, splat64(v684 as u64), splat(v688 as u32), v176, v604, v201);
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

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7422fe0d37729b53(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 216);
		v11 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v3, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v3, 216);
		v16 = fla(cx.fp as u64 + 21248, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v18);
		v20 = fla(cx.fp as u64 + 7636, 216);
		v21 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v22 = fla(cx.fp as u64 + 23296, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v3, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v19, v21);
			v33 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v3, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v37);
		v39 = fla(cx.fp as u64 + 25600, 104);
		v41 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v42 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, a0, v41);
		v43 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v45 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v3);
		v48 = fla(cx.fp as u64 + 28928, 104);
		v50 = splat(if ((v42 == v42)) { u32::MAX } else { 0 });
		v51 = bic_r(v3, v50);
		v52 = (l64(v10)[first(&v3)] as u64);
		v54 = eq64(v10, splat64(v52 as u64));
		v55 = bic_r(v3, v54);
		v56 = orr_r(v51, v55);
		v57 = any(&v56);
		if v57 {
			ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, splat64(v42 as u64), v10, v47);
			v60 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v42, v52, v47);
			v64 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v3, 104);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v3, 64);
		v69 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v71 = lda_u32(add64(v69, splat64(8u64 as u64)), v3);
		v73 = cne_r(v71, splat(0u32 as u32));
		v74 = bic_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			v77 = fla(cx.fp as u64 + 25700, 104);
			v78 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
			v80 = cne_r(v78, splat(0u32 as u32));
			v81 = and_r(v74, v80);
			v82 = bic_r(v74, v80);
			v83 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 104);
			v84 = fla(cx.fp as u64 + 25660, 104);
			v85 = ld_u32(((cx.fp as u64 + 25660)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v83, cat_w(add_r(v85, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v81);
			v91 = bsl_r(v74, bsl_r(v82, splat(0u32 as u32), v89), splat(0u32 as u32));
			v94 = v91;
			break 'b9;
		} else {
			v94 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v94;
}

/// `phase_segments`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i743cc572d1aed951(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v89: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v116: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v133: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v164: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v150: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v16 = (l64(a0)[first(&v1)] as u64);
	v18 = eq64(a0, splat64(v16 as u64));
	v19 = bic_r(v1, v18);
	v20 = (l64(a1)[first(&v1)] as u64);
	v22 = eq64(a1, splat64(v20 as u64));
	v23 = bic_r(v1, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		'b5: {
			v27 = lda_u64(a1, v1);
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
			v31 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
			v33 = lda_u32(add64(v27, splat64(16u64 as u64)), v1);
			v35 = cne_r(v33, splat(0u32 as u32));
			v36 = bic_r(v1, v35);
			v37 = bsl_r(v36, v29, v31);
			v38 = cgt_r(a2, splat(0u32 as u32));
			v39 = v38;
			v40 = and_r(v1, v39);
			v41 = any(&v40);
			if v41 {
				v45 = lda_u64(a1, v40);
				v51 = lda_u32(add64(v45, cat_w(add_r(v37, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v40);
				v52 = lda_u64(a1, v40);
				v57 = lda_u32(add64(v52, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v40);
				v58 = ib9e8ec50457d10c2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, a0, v51, v57);
				v60 = bsl_r(v40, ceq_r(v58, splat((0i64 as i32) as u32)), v38);
				v63 = v60;
				break 'b5;
			} else {
				v63 = v38;
				break 'b5;
			}
		}
		'b8: {
			v64 = v63;
			v65 = and_r(v1, v64);
			v66 = any(&v65);
			if v66 {
				v68 = lda_u64(a1, v65);
				v70 = lda_u32(add64(a1, splat64(24u64 as u64)), v65);
				sta_u32(add64(v68, cat_w(add_r(v70, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v65, splat((0i64 as i32) as u32));
				v78 = v65;
				break 'b8;
			} else {
				v78 = v5;
				break 'b8;
			}
		}
		v79 = bic_r(v1, v78);
		v80 = any(&v79);
		if v80 {
			(v84, v85, v86) = (v79, a2, splat((0i64 as i32) as u32));
			'l11: loop {
				'b16: {
					v87 = any(&v84);
					if v87 {
						'b19: {
							v98 = lda_u32(add64(a0, splat64(212u64 as u64)), v84);
							v99 = clt_r(v85, v98);
							v100 = v99;
							v101 = and_r(v84, v100);
							v102 = any(&v101);
							if v102 {
								'b22: {
									v105 = ceq_r(v85, a2);
									v106 = v105;
									v107 = bic_r(v101, v106);
									v108 = any(&v107);
									if v108 {
										v116 = lda_u64(a1, v107);
										v121 = lda_u32(add64(v116, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v85)), R([vdupq_n_u32(0); 1]))), v107);
										v122 = lda_u64(a1, v107);
										v127 = lda_u32(add64(v122, cat_w(add_r(v37, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v107);
										v128 = ib9e8ec50457d10c2(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v107, a0, v121, v127);
										v130 = bsl_r(v107, ceq_r(v128, splat((0i64 as i32) as u32)), v105);
										v133 = v130;
										break 'b22;
									} else {
										v133 = v105;
										break 'b22;
									}
								}
								v134 = bsl_r(v101, v133, v99);
								v111 = v134;
								break 'b19;
							} else {
								v111 = v99;
								break 'b19;
							}
						}
						v112 = v111;
						v113 = and_r(v84, v112);
						v114 = any(&v113);
						if v114 {
							v136 = lda_u64(a1, v113);
							v141 = lda_u32(add64(v136, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v85)), R([vdupq_n_u32(0); 1]))), v113);
							v142 = i5b98ccaa76f9c430(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v113, a0, v141);
							v144 = bsl_r(v113, add_r(v86, v142), v86);
							v145 = bic_r(v113, v78);
							v146 = any(&v145);
							if v146 {
								v150 = bsl_r(v145, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86) = (v145, v150, v144);
								continue 'l11;
							} else {
								v89 = v144;
								break 'b16;
							}
						} else {
							v89 = v86;
							break 'b16;
						}
					} else {
						v89 = v86;
						break 'b16;
					}
				}
				'b25: {
					v90 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v89.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
					v91 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v89.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
					v93 = orr_r(v90, v91);
					v94 = and_r(v79, v93);
					v95 = any(&v94);
					if v95 {
						v153 = lda_u64(a1, v94);
						{ let a = l64(add64(v153, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v94); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						break 'b25;
					} else {
						break 'b25;
					}
				}
				v158 = lda_u64(a1, v79);
				v160 = lda_u32(add64(a1, splat64(24u64 as u64)), v79);
				v164 = add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
				v165 = v90;
				v166 = bic_r(v79, v165);
				v167 = v91;
				v168 = bic_r(v166, v167);
				sta_u32(v164, v79, bsl_r(v166, bsl_r(v168, v89, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
				return ;
			}
		} else {
			return ;
		}
	} else {
		i8dd20e9c31c71edc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, v20, a2);
		return ;
	}
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7457ff97cb2ce25b(cx: Cx) {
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
	i2660a0452d7c9ba2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i747190a06b878bfe(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v91: R<1>;
	let mut v101: R<1>;
	v0 = k;
	v14 = (l64(a0)[first(&v0)] as u64);
	v16 = eq64(a0, splat64(v14 as u64));
	v17 = bic_r(v0, v16);
	v18 = (l64(a3)[first(&v0)] as u64);
	v20 = eq64(a3, splat64(v18 as u64));
	v21 = bic_r(v0, v20);
	v22 = orr_r(v17, v21);
	v23 = any(&v22);
	if v23 {
		v26 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v29 = lda_u32(add64(a0, cat_w(v26, R([vdupq_n_u32(0); 1]))), v0);
		(v33, v34) = (v0, splat(0u32 as u32));
		'l3: loop {
			v35 = any(&v33);
			if v35 {
				v38 = clt_r(v34, v29);
				v39 = and_r(v33, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v43 = add_r(v26, splat(4u32 as u32));
						v44 = mul_r(splat(5u32 as u32), v34);
						v50 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v39);
						v52 = cne_r(v50, a2);
						v53 = and_r(v39, v52);
						v54 = bic_r(v39, v53);
						v55 = any(&v54);
						if v55 {
							v63 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v69 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v75 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							v76 = i8e364a0a524962eb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v54, a3, a4, a2, v63);
							v83 = add64(a0, cat_w(add_r(v75, mul_r(splat(4u32 as u32), and_r(and_r(v76, sub_r(v69, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v85 = { let a = l64(v83); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v54); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v91 = lda_u32(add64(a0, cat_w(add_r(v43, mul_r(splat(4u32 as u32), add_r(v44, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v54);
							sta_u32(add64(a0, cat_w(add_r(v91, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v54, v85);
							break 'b10;
						} else {
							break 'b10;
						}
					}
					if v40 {
						v101 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v39, v101);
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
		i586eeec62f298379(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, a1, a2, v18, a4);
		return ;
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i74a805bde1a97b90(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla(cx.fp as u64 + 6216, 80);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words1(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla(cx.fp as u64 + 6208, 80);
			{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 6144, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 6152, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 6160, 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 6196, 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words1(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla(cx.fp as u64 + 6188, 80);
			v141 = ld_u32(((cx.fp as u64 + 6196)) as *const u8, iota(0), 80);
			v142 = i1cf1b1b55dd30a60(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words1(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla(cx.fp as u64 + 6192, 80);
			v145 = ld_u32(((cx.fp as u64 + 6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words1(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla(cx.fp as u64 + 6200, 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla(cx.fp as u64 + 6204, 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla(cx.fp as u64 + 6176, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla(cx.fp as u64 + 6184, 80);
		{ let i = words1(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	} else {
		v50 = fla(cx.fp as u64 + 6208, 80);
		{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla(cx.fp as u64 + 6144, 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64 + 6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla(cx.fp as u64 + 6152, 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 6160, 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla(cx.fp as u64 + 6188, 80);
		v71 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words1(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 6184, 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla(cx.fp as u64 + 6176, 80);
		v80 = ld_u32(((cx.fp as u64 + 6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla(cx.fp as u64 + 6192, 80);
		v97 = ic9bdc4d26e75bedf(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, splat64(v29 as u64));
		{ let i = words1(iota(0)); stj_u32(v21, v97, |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 6196, 80);
		v100 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64 + 6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words1(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 6200, 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 6204, 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla(cx.fp as u64 + 6168, 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla(cx.fp as u64 + 8704, 80);
		cpy(at((cx.fp as u64 + 8704), iota(0), 80), at((cx.fp as u64 + 6144), iota(0), 80), &v21, 80);
		return ;
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7502d48da6130fd6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u64, a5: u64) -> R<1> {
	let mut v11: R<1>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v45: u64;
	let mut v46: u32;
	let mut v49: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v85: u64;
	let mut v86: u32;
	let mut v93: u64;
	let mut v96: u64;
	let mut v98: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v106: u64;
	let mut v108: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: R<1>;
	let mut v143: R<1>;
	'b3: {
		v11 = k;
		v36 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v36);
		v38 = (((a2 as u64)) as *const u64).read_unaligned();
		v40 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v11, a0, ((v38 as u32)));
		v42 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v43 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v42);
		v45 = (((v40.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v46 = (v45 as u32);
		v49 = 420u32.wrapping_add(4u32.wrapping_mul(v46.wrapping_add(1u32)));
		v53 = v37.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v46)) as u64)));
		v54 = (((v53 as u64)) as *const u32).read_unaligned();
		v56 = v49.wrapping_add(36u32.wrapping_mul(v54));
		v57 = mul_r(splat(2u32 as u32), a3);
		v60 = add_r(splat(v56 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32))));
		v63 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v60), 1);
		(((a5 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v11)] as u32));
		v65 = (((a5 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 7936, 168);
		v68 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v69 = bic_r(v11, v68);
		v71 = splat(if ((v43 == v43)) { u32::MAX } else { 0 });
		v72 = bic_r(v11, v71);
		v73 = orr_r(v69, v72);
		v74 = any(&v73);
		if v74 {
			i0be4fa81bd5ef1a9(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, splat64(a0 as u64), splat64(v40 as u64), splat64(v43 as u64), splat(v65 as u32));
			v77 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		} else {
			i712642a72949ab41(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v11, a0, v40, v43, v65);
			v81 = fla(cx.fp as u64 + 25600, 168);
			cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v11, 168);
			break 'b3;
		}
	}
	{ let f = at((cx.fp as u64 + 7936), iota(0), 168); core::ptr::copy(f[first(&v11)] as *const u8, (a4 as u64) as *mut u8, 168); }
	v85 = a4.wrapping_add(168u64);
	v86 = (((a5 as u64)) as *const u32).read_unaligned();
	v93 = (((v40.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v86).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v85 as u64)) as *mut i64).write_unaligned(((v93 as i64)));
	v96 = a4.wrapping_add(176u64);
	v98 = (((v37.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v96 as u64)) as *mut i64).write_unaligned(((v98 as i64)));
	v101 = a4.wrapping_add(184u64);
	v103 = (((v37.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v101 as u64)) as *mut i64).write_unaligned(((v103 as i64)));
	v106 = a4.wrapping_add(192u64);
	v108 = (((v37.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v106 as u64)) as *mut i64).write_unaligned(((v108 as i64)));
	v111 = a4.wrapping_add(200u64);
	v113 = (((v37.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v111 as u64)) as *mut i64).write_unaligned(((v113 as i64)));
	v116 = a4.wrapping_add(208u64);
	v118 = (((v37.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v116 as u64)) as *mut i64).write_unaligned(((v118 as i64)));
	v121 = a4.wrapping_add(216u64);
	v123 = (((v37.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v121 as u64)) as *mut i64).write_unaligned(((v123 as i64)));
	(((a4.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v37);
	(((a4.wrapping_add(232u64) as u64)) as *mut u32).write_unaligned(v46);
	(((a4.wrapping_add(236u64) as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v11)] as u32));
	v132 = a4.wrapping_add(240u64);
	v133 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut u32).write_unaligned(v133);
	v135 = (((v53 as u64)) as *const u32).read_unaligned();
	v137 = v49.wrapping_add(36u32.wrapping_mul(v135));
	v140 = add_r(splat(v137 as u32), mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32))));
	v143 = ld_u32((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v11, v140), 1);
	return v143;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75118e1656d7b57d(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, splat(0u32 as u32), splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v36 = clt_r(v24, splat(64u32 as u32));
						v37 = and_r(v23, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v37, a0);
							v42 = v41;
							v44 = cat_w(and_r(v42, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
							v48 = bsl_w(v37, orr_r(v25, shlv64(v44, and_r(lo::<1, 2>(cat_w(v24, R([vdupq_n_u32(0); 1]))), splat(63)))), v25);
							v51 = ceq_r(and_r(v42, splat(128u32 as u32)), splat(0u32 as u32));
							v52 = and_r(v37, v51);
							v53 = bsl_w(v52, v48, v26);
							v54 = orr_r(v27, v52);
							v55 = bic_r(v37, v54);
							v56 = any(&v55);
							if v56 {
								v60 = bsl_r(v55, add_r(v24, splat(7u32 as u32)), v24);
								(v23, v24, v25, v26, v27) = (v55, v60, v48, v53, v54);
								continue 'l3;
							} else {
								(v30, v31) = (v54, v53);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v2, v30);
				v33 = any(&v32);
				if v33 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v32, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v65 = bsl_w(v32, splat64(0u64 as u64), v31);
					v21 = v65;
					break 'b4;
				} else {
					v21 = v31;
					break 'b4;
				}
			}
		} else {
			v19 = ifd52df6fc8faa082(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7536bea392e20426(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109)] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118)] as u64);
									v129 = (l64(v127)[first(&v118)] as u64);
									v130 = (l64(v82)[first(&v118)] as u64);
									v131 = (l64(v83)[first(&v118)] as u64);
									v132 = i3bdba4e63ef18c1b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137)] as u64);
										v155 = (l64(v127)[first(&v137)] as u64);
										v156 = (l64(v82)[first(&v137)] as u64);
										v157 = (l64(v83)[first(&v137)] as u64);
										v158 = iccb25b78200ec62d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118)] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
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
			if v61 {
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75845d5f5b37d815(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = icc37fb616786cbbc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_rowsout`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75b4aa2373a139f3(cx: Cx) {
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
	i403e81c8859a0948(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75ce0f07874b1241(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i28196ab82a2ed30b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(0u64), 30u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i75f90791eaf56114(cx: Cx) {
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
	ie679a7e1c3b229fe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7646dbfb8287f918(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (((a0 as u64)) as *const u64).read_unaligned();
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((v12.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v21 = ceq_r(a2, splat(v19 as u32));
		v22 = and_r(v1, v21);
		v23 = any(&v22);
		if v23 {
			v32 = (((v13.wrapping_add(((v15.wrapping_add(8u32.wrapping_mul(v19.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0))) as u64))) as u64)) as *const u64).read_unaligned();
			(v35, v36) = (v22, v32);
			break 'b3;
		} else {
			(v35, v36) = (v5, v10);
			break 'b3;
		}
	}
	'b6: {
		v37 = bic_r(v1, v35);
		v38 = any(&v37);
		if v38 {
			v42 = add_r(splat(v15 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6))))));
			v45 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v42), 1);
			v47 = add_r(splat(v17 as u32), mul_r(splat(8u32 as u32), a2));
			v50 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v37, v47), 1);
			v52 = bsl_w(v37, add64(v45, v50), splat64(v36 as u64));
			v55 = v52;
			break 'b6;
		} else {
			v55 = splat64(v36 as u64);
			break 'b6;
		}
	}
	return v55;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i768f369907f22de4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v140: i64;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	v4 = k;
	v25 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v29 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v31 = add64(splat64(a1 as u64), cat_w(v29, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v29); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v33 = add_r(v29, splat(4u32 as u32));
	v35 = add64(splat64(a1 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v33); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v37 = add_r(v29, splat(8u32 as u32));
	v39 = add64(splat64(a1 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v37); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v41 = add_r(v29, splat(12u32 as u32));
	v43 = add64(splat64(a1 as u64), cat_w(v41, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v41); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v45 = iccc00835479054f4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v47 = ceq_r(v45, splat(4294967295u32 as u32));
	v48 = and_r(v4, v47);
	v49 = bic_r(v4, v48);
	v50 = any(&v49);
	if v50 {
		v52 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v25, a2, 0u32);
		v53 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v25, a2, 1u32);
		v54 = ia36f0dd466864b9c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, a1, v52, v53);
		v55 = if308e6282d16aead(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v52, v53, true, (0i64 as i64), (0i64 as i64));
		(v58, v59, v60, v61, v62, v63, v64, v65, v66, v67) = (v49, v55, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v68 = any(&v58);
				if v68 {
					v77 = cne_r(v59, splat(4294967295u32 as u32));
					v78 = and_r(v58, v77);
					v79 = any(&v78);
					if v79 {
						'b13: {
							v82 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v78, a0, v27, v59, 2u32);
							v83 = bsl_w(v78, v82, v60);
							v84 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v78, a0, v27, v59, 3u32);
							v85 = bsl_w(v78, v84, v61);
							v86 = bsl_r(v78, splat(if false { u32::MAX } else { 0 }), v62);
							v87 = i253d0639bc91fe91(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, v52, v53, v83, v85);
							v89 = bsl_r(v78, add_r(v63, splat(1u32 as u32)), v63);
							v91 = bsl_r(v78, add_r(v64, v87), v64);
							v92 = cgt_r(v87, splat(16u32 as u32));
							v95 = and_r(v92, ceq_r(v65, splat(0u32 as u32)));
							v96 = and_r(v78, v95);
							v97 = bsl_r(v96, splat(2u32 as u32), v65);
							v98 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v78, a0, v27, v59, 4u32);
							v100 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
							v103 = eq64(v98, splat64(((v100 as i64)) as u64));
							v104 = and_r(v78, v103);
							v105 = bic_r(v78, v104);
							v106 = bic_r(v105, v48);
							v107 = any(&v106);
							if v107 {
								v111 = bsl_r(v106, add_r(v66, splat(1u32 as u32)), v66);
								v112 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, v27, v59, 5u32);
								v113 = if8e659a83e534253(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, splat64(a1 as u64), v112, v87);
								v115 = ceq_r(v113, splat(4294967295u32 as u32));
								v116 = and_r(v106, v115);
								v117 = bic_r(v106, v115);
								v119 = bsl_r(v116, add_r(v67, splat(1u32 as u32)), v67);
								v120 = ceq_r(v54, R([vdupq_n_u32(0); 1]));
								v122 = and_r(v120, cne_r(v113, splat(6u32 as u32)));
								v125 = and_r(v122, ceq_r(v97, splat(0u32 as u32)));
								v126 = and_r(v117, v125);
								v127 = bsl_r(v126, splat(3u32 as u32), v97);
								(v130, v131, v132) = (v127, v111, v119);
								break 'b13;
							} else {
								(v130, v131, v132) = (v97, v66, v67);
								break 'b13;
							}
						}
						v133 = bic_r(v78, v48);
						v134 = any(&v133);
						if v134 {
							v136 = i97e950eb01a85238(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v133, a0, v52, v53, v86, v83, v85);
							v137 = bsl_r(v133, v136, v59);
							(v58, v59, v60, v61, v62, v63, v64, v65, v66, v67) = (v133, v137, v83, v85, v86, v89, v91, v130, v131, v132);
							continue 'l3;
						} else {
							(v70, v71, v72, v73, v74) = (v89, v130, v91, v131, v132);
							break 'b8;
						}
					} else {
						(v70, v71, v72, v73, v74) = (v63, v65, v64, v66, v67);
						break 'b8;
					}
				} else {
					(v70, v71, v72, v73, v74) = (v63, v65, v64, v66, v67);
					break 'b8;
				}
			}
			if v50 {
				'b18: {
					v140 = ((-1i64 as i32) as i64);
					v141 = ia998306ce44e2ced(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v49, a0, v52, v53, v140, v140);
					v143 = cgt_r(v70, splat(64u32 as u32));
					v144 = and_r(v49, v143);
					v145 = bic_r(v49, v143);
					v146 = bsl_r(v144, splat(1u32 as u32), v71);
					v147 = cgt_r(v141, splat(16u32 as u32));
					v150 = and_r(v147, ceq_r(v146, splat(0u32 as u32)));
					v151 = and_r(v145, v150);
					v152 = bsl_r(v151, splat(2u32 as u32), v146);
					v154 = cne_r(v152, splat(0u32 as u32));
					v155 = and_r(v49, v154);
					v156 = any(&v155);
					if v156 {
						{ let i = words1(v41); stj_u32(v155, v152, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v160 = orr_r(v48, v155);
						v163 = v160;
						break 'b18;
					} else {
						v163 = v48;
						break 'b18;
					}
				}
				v164 = bic_r(v49, v163);
				v165 = any(&v164);
				if v165 {
					v167 = v54;
					v168 = bic_r(v164, v167);
					v170 = add_r(v70, bsl_r(v168, splat(1u32 as u32), splat(0u32 as u32)));
					v173 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v170, splat(1u32 as u32))));
					{ let i = words1(v29); stj_u32(v164, add_r(v173, mul_r(splat(4u32 as u32), add_r(v72, v141))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v33); stj_u32(v164, bsl_r(v168, add_r(splat(2u32 as u32), v73), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v37); stj_u32(v164, orr_r(v170, R(core::array::from_fn(|r| vshlq_u32(v74.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7694a6538bc99593(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i771d656e3133c83c(cx: Cx) {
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
	i7bd8b45245353f67(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i773595aec278ce05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: u32;
	let mut v109: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v108 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v109 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v48, v108);
			i28196ab82a2ed30b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v95, v109, v65.wrapping_add(8u64), 1u32);
			return ;
		} else {
			return ;
		}
	}
}

