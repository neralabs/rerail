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
pub(super) unsafe fn i2f807048c8697e68(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v313: bool;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v460: u32;
	let mut v464: R<1>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v473: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v362: R<1>;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v372: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v334: R<1>;
	let mut v337: R<2>;
	let mut v380: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v497: R<1>;
	let mut v503: R<1>;
	let mut v509: R<1>;
	let mut v515: R<1>;
	let mut v521: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v529: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v539: R<1>;
	let mut v542: R<1>;
	let mut v545: R<1>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v551: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v382: R<1>;
	let mut v384: u32;
	let mut v386: R<2>;
	let mut v391: R<2>;
	let mut v392: i32;
	let mut v396: R<1>;
	let mut v421: bool;
	let mut v417: R<1>;
	let mut v556: R<1>;
	let mut v558: R<2>;
	let mut v563: R<1>;
	let mut v569: R<1>;
	let mut v586: R<1>;
	let mut v590: R<1>;
	let mut v591: R<2>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v412: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: bool;
	let mut v574: u32;
	let mut v575: u64;
	let mut v576: R<2>;
	let mut v578: R<1>;
	let mut v596: bool;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v423: R<1>;
	let mut v426: R<2>;
	let mut v584: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v449: R<1>;
	let mut v608: u32;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v600: bool;
	let mut v616: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v629: R<1>;
	let mut v632: R<1>;
	let mut v638: R<1>;
	let mut v640: R<2>;
	let mut v645: R<2>;
	let mut v646: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v652: u32;
	let mut v653: u64;
	let mut v654: R<2>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v669: u32;
	let mut v670: u64;
	let mut v671: u32;
	let mut v672: u64;
	let mut v674: u32;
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
				v175 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
				v176 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v168, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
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
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, splat64(v209 as u64), splat64(v212 as u64), 5u32, v174, 2u32);
							v225 = fla(cx.fp as u64 + 35840, 48);
							cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 35840), &v188, 48);
							break 'b17;
						} else {
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, v91, v209, v212, 5u32, v174, 2u32);
							v229 = (cx.fp as u64 + 35840);
							cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v229 as u64); 16], &v188, 48);
							break 'b17;
						}
					}
					'b22: {
						cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 25088), &v188, 48);
						v234 = add_r(splat(v174.wrapping_mul(8u32) as u32), v176);
						v236 = (((v147.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v239 = add_r(add_r(splat(v236 as u32), mul_r(splat(128u32 as u32), v234)), splat(8u32 as u32));
						v242 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v188, v239), 1);
						v243 = cne_r(v242, splat(0u32 as u32));
						v244 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v188, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
						v246 = cne_r(v244, splat(4294967295u32 as u32));
						v247 = and_r(v188, v246);
						v248 = any(&v247);
						if v248 {
							v250 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v247, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v172, v174);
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
														v327 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v322, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v326);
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
													v337 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v317, splat64(v77 as u64), splat64(v138 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105);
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
											ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v315, v293, v201, v353);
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
										v357 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172);
										v358 = add_r(splat(5u32 as u32), v357);
										v362 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v308, v358), 4);
										v363 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v308, v77, v362);
										v365 = lt64s(splat64((0i64 as i64) as u64), v270);
										v366 = and_r(v308, v365);
										v367 = any(&v366);
										if v367 {
											(v378, v379) = (v366, splat(0u32 as u32));
											'l47: loop {
												'b61: {
													v380 = any(&v378);
													if v380 {
														v399 = clt_r(v379, v205);
														v400 = and_r(v378, v399);
														v401 = any(&v400);
														if v401 {
															v404 = (words1(v379)[first(&v400)] as u32);
															v405 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v404);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v400, v363, v301, v379, v405);
															v407 = bic_r(v400, v307);
															v408 = any(&v407);
															if v408 {
																v412 = bsl_r(v407, add_r(v379, splat(1u32 as u32)), v379);
																(v378, v379) = (v407, v412);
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
												v382 = bic_r(v366, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v382, v363, v301, v205, v270);
												v384 = ((-1i64 as i32) as u32);
												v386 = lda_u64(add64(v363, splat64(600u64 as u64)), v382);
												v391 = add64(v363, add64(v386, cat_w(mul_r(splat(4u32 as u32), v301), R([vdupq_n_u32(0); 1]))));
												v392 = (v384 as i32);
												sta_u32(v391, v382, splat(v392 as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v382, v363, v301, splat(v392 as u32));
												v396 = bsl_r(v382, add_r(v301, splat(1u32 as u32)), v301);
												v372 = v396;
												break 'b48;
											}
										} else {
											v372 = v301;
											break 'b48;
										}
									}
									'b63: {
										v374 = lt64s(splat64((0i64 as i64) as u64), v279);
										v375 = and_r(v308, v374);
										v376 = any(&v375);
										if v376 {
											(v419, v420) = (v375, splat(0u32 as u32));
											'l62: loop {
												'b76: {
													v421 = any(&v419);
													if v421 {
														v436 = clt_r(v420, v205);
														v437 = and_r(v419, v436);
														v438 = any(&v437);
														if v438 {
															v441 = (words1(v420)[first(&v437)] as u32);
															v442 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v437, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v441);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v437, v363, v372, v420, v442);
															v444 = bic_r(v437, v307);
															v445 = any(&v444);
															if v445 {
																v449 = bsl_r(v444, add_r(v420, splat(1u32 as u32)), v420);
																(v419, v420) = (v444, v449);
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
												v423 = bic_r(v375, v307);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v423, v363, v372, v205, v279);
												v426 = lda_u64(add64(v363, splat64(600u64 as u64)), v423);
												sta_u32(add64(v363, add64(v426, cat_w(mul_r(splat(4u32 as u32), v372), R([vdupq_n_u32(0); 1])))), v423, splat((1i64 as i32) as u32));
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v423, v363, v372, splat((1i64 as i32) as u32));
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v417 = orr_r(v307, v308);
									v259 = v417;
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
						v453 = ceq_r(v201, splat(268435455u32 as u32));
						v454 = and_r(v260, v453);
						v455 = orr_r(v259, v454);
						v456 = bic_r(v260, v455);
						v457 = any(&v456);
						if v457 {
							'b42: {
								v460 = (((v154 as u64)) as *const u32).read_unaligned();
								v464 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v460 as u32), v105), splat(2u32 as u32))));
								v467 = ld_u32((0u64.wrapping_add((v150 as u64))) as *const u8, ix_on(v456, v464), 1);
								v469 = v467;
								v470 = v243;
								v471 = and_r(v456, v470);
								v472 = fla(cx.fp as u64 + 23584, 48);
								v473 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
								v475 = and_r(v243, cne_r(v473, splat(0u32 as u32)));
								v476 = v475;
								v477 = and_r(v456, v476);
								v478 = any(&v477);
								if v478 {
									v481 = fla(cx.fp as u64 + 27392, 128);
									v482 = ib6f24230e7253e04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v477, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v481);
									break 'b42;
								} else {
									break 'b42;
								}
							}
							'b58: {
								v485 = v469;
								v487 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v485.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v488 = and_r(v456, v487);
								v489 = any(&v488);
								if v489 {
									'b64: {
										v491 = (((v207 as u64)) as *const u32).read_unaligned();
										v492 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v488, v77, v491);
										v493 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v488, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v175);
										v494 = mul_r(splat(8u32 as u32), v201);
										v497 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(0u32 as u32))));
										{ let i = words1(v497); stj_u32(v488, v175, |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v503 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(1u32 as u32))));
										{ let i = words1(v503); stj_u32(v488, v493, |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v509 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(2u32 as u32))));
										{ let i = words1(v509); stj_u32(v488, splat(0u32 as u32), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v515 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(3u32 as u32))));
										{ let i = words1(v515); stj_u32(v488, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v521 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(4u32 as u32))));
										v523 = add64(splat64(v492 as u64), cat_w(v521, R([vdupq_n_u32(0); 1])));
										v524 = and_r(v488, v476);
										v525 = bic_r(v488, v476);
										v526 = any(&v524);
										if v526 {
											v533 = mul_r(splat(8u32 as u32), v175);
											v536 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v533, splat(2u32 as u32))));
											v539 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v524, v536), 1);
											v542 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v533, splat(1u32 as u32))));
											v545 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v524, v542), 1);
											v547 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v524, v77, v539, v493, sub_r(v545, splat(1u32 as u32)));
											v548 = lo::<1, 2>(v547);
											v551 = v548;
											break 'b64;
										} else {
											v551 = splat(v43 as u32);
											break 'b64;
										}
									}
									'b77: {
										{ let i = words1(v521); stj_u32(v488, bsl_r(v525, splat(0u32 as u32), v551), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v556 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(5u32 as u32))));
										v558 = add64(splat64(v492 as u64), cat_w(v556, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v556); stj_u32(v488, bsl_r(v525, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v563 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(6u32 as u32))));
										{ let i = words1(v563); stj_u32(v488, splat(0u32 as u32), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v569 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v494, splat(7u32 as u32))));
										{ let i = words1(v569); stj_u32(v488, splat(0u32 as u32), |j| ((0u64.wrapping_add((v492 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v526 {
											v574 = (((v210 as u64)) as *const u32).read_unaligned();
											v575 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v524, v77, v574);
											v576 = fla(cx.fp as u64 + 27392, 128);
											v578 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v524, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v575 as u64), v176, v576, v205, splat(if false { u32::MAX } else { 0 }), orr_r(v578, add_r(v201, splat(1u32 as u32))));
											break 'b77;
										} else {
											break 'b77;
										}
									}
									v584 = orr_r(v455, v488);
									v529 = v584;
									break 'b58;
								} else {
									v529 = v455;
									break 'b58;
								}
							}
							v530 = bic_r(v456, v529);
							v531 = any(&v530);
							if v531 {
								v586 = add_r(splat(5u32 as u32), v176);
								v590 = ld_u32((0u64.wrapping_add((v91 as u64))) as *const u8, ix_on(v530, v586), 4);
								v591 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v530, v77, v590);
								(v594, v595) = (v530, splat(0u32 as u32));
								'l73: loop {
									'b84: {
										v596 = any(&v594);
										if v596 {
											v603 = clt_r(v595, v205);
											v604 = and_r(v594, v603);
											v605 = any(&v604);
											if v605 {
												v608 = (words1(v595)[first(&v604)] as u32);
												v609 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v604, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v608);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v604, v591, v201, v595, v609);
												v611 = bic_r(v604, v529);
												v612 = any(&v611);
												if v612 {
													v616 = bsl_r(v611, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595) = (v611, v616);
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
										v598 = and_r(v530, v470);
										v599 = bic_r(v530, v470);
										v600 = any(&v598);
										if v600 {
											v619 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v598, splat64(v138 as u64), splat64(v147 as u64), splat64(v150 as u64), v105, v172, v174);
											v620 = i884ed138d57c8f01(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v598, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), splat64(v153 as u64), v105, v200, v619, v172, v174);
											v623 = v620;
											break 'b89;
										} else {
											v623 = splat(v43 as u32);
											break 'b89;
										}
									}
									'b92: {
										v624 = bsl_r(v599, splat(4294967295u32 as u32), v623);
										if v600 {
											v629 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v624), splat(2u32 as u32))));
											v632 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v598, v629), 1);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v598, v591, v201, v205, cat_w(sub_r(splat(4294967295u32 as u32), v632), R([vdupq_n_u32(0); 1])));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									'b95: {
										v638 = v485;
										v640 = lda_u64(add64(v591, splat64(600u64 as u64)), v530);
										v645 = add64(v591, add64(v640, cat_w(mul_r(splat(4u32 as u32), v201), R([vdupq_n_u32(0); 1]))));
										v646 = v638;
										sta_u32(v645, v530, v646);
										ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v530, v591, v201, v646);
										v649 = and_r(v530, v476);
										v650 = any(&v649);
										if v650 {
											v652 = (((v210 as u64)) as *const u32).read_unaligned();
											v653 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v649, v77, v652);
											v654 = fla(cx.fp as u64 + 27392, 128);
											v655 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v649, splat64(v77 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), splat64(v147 as u64), v206, splat64(v150 as u64), v105, v200, v175);
											v656 = cne_r(v655, splat(4294967295u32 as u32));
											v657 = R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v649, splat64(v77 as u64), splat64(v147 as u64), v206, splat64(v653 as u64), v176, v654, v205, v656, orr_r(v657, add_r(v201, splat(1u32 as u32))));
											break 'b95;
										} else {
											break 'b95;
										}
									}
									v665 = and_r(v475, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v485.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v666 = and_r(v530, v665);
									v667 = any(&v666);
									if v667 {
										v669 = (((v210 as u64)) as *const u32).read_unaligned();
										v670 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v666, v77, v669);
										v671 = (((v207 as u64)) as *const u32).read_unaligned();
										v672 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v666, v77, v671);
										v674 = (((v672.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v666, splat64(v670 as u64), splat(v674 as u32), v176, v591, v201);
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2f9f1186d54c007d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25188, 104);
				v104 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
				v106 = cne_r(v104, splat(0u32 as u32));
				v107 = and_r(v100, v106);
				v108 = bic_r(v100, v106);
				v109 = ld_u64(((cx.fp as u64 + 25088)) as *const u8, iota(0), 104);
				v110 = fla(cx.fp as u64 + 25148, 104);
				v111 = ld_u32(((cx.fp as u64 + 25148)) as *const u8, iota(0), 104);
				v115 = lda_u32(add64(v109, cat_w(add_r(v111, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v107);
				v117 = bsl_r(v100, bsl_r(v108, splat(0u32 as u32), v115), splat(0u32 as u32));
				v29 = v117;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = if40cf0bf0f9c70c1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa30ab67d3014e6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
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
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v130: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v132: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v431: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v399: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpyb((cx.fp as u64 + 44032), (cx.fp as u64 + 35840), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpyb((cx.fp as u64 + 16896), (cx.fp as u64 + 44032), &v5, 256);
			cpyb((cx.fp as u64 + 8704), (cx.fp as u64 + 16896), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 1])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 1])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 1]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
													v344 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v361);
															v386 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 1]))), v362);
														v416 = i985c5da37faf2a20(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = icc7b674142592192(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2fa6dcc9a8281d10(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u32;
	let mut v37: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v18 = (l64(a0)[first(&v8)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v8, v20);
		v22 = (l64(a1)[first(&v8)] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v8, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i78054d33ea983d7a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
				v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
				v32 = and_r(v8, v31);
				v33 = any(&v32);
				if v33 {
					(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
					(v43, v44) = (v32, 0u32);
					break 'b6;
				} else {
					(v43, v44) = (v12, v15);
					break 'b6;
				}
			}
			v45 = bic_r(v8, v43);
			v46 = any(&v45);
			if v46 {
				v48 = lda_u64(a1, v45);
				sta_u32(add64(v48, splat64(8u64 as u64)), v45, splat(0u32 as u32));
				v51 = lda_u64(a1, v45);
				sta_u32(add64(v51, splat64(12u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v51, splat64(16u64 as u64)), v45, splat(0u32 as u32));
				v56 = lda_u64(a1, v45);
				sta_u32(add64(v56, splat64(24u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v56, splat64(28u64 as u64)), v45, splat(0u32 as u32));
				v61 = lda_u64(a1, v45);
				sta_u32(add64(v61, splat64(32u64 as u64)), v45, splat(64u32 as u32));
				sta_u32(add64(v61, splat64(36u64 as u64)), v45, splat(0u32 as u32));
				v67 = lda_u32(add64(a0, splat64(204u64 as u64)), v45);
				v68 = bsl_r(v45, v67, splat(v44 as u32));
				v37 = v68;
				break 'b5;
			} else {
				v37 = splat(v44 as u32);
				break 'b5;
			}
		} else {
			v35 = i8001fc7989b94c01(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v18, v22, a2);
			v37 = splat(v35 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i300307f5d034b2ba(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v16: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<1>;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = splat(0u32 as u32);
			break 'b3;
		} else {
			v9 = fla(cx.fp as u64 + 5888, 80);
			i2cc79c3f942f47ef(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = fla(cx.fp as u64 + 17920, 80);
			cpyb((cx.fp as u64 + 5888), (cx.fp as u64 + 17920), &v0, 80);
			v14 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3061d01c521ef5ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v210: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: u64;
	let mut v245: u32;
	let mut v247: R<2>;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u64;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v275: u32;
	let mut v276: u32;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v290: R<1>;
	let mut v296: R<1>;
	let mut v297: R<2>;
	let mut v303: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v340: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v488: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<2>;
	let mut v501: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v509: R<2>;
	let mut v510: R<1>;
	let mut v353: u32;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v400: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: bool;
	let mut v361: R<1>;
	let mut v364: R<2>;
	let mut v408: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v519: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v561: R<1>;
	let mut v567: R<1>;
	let mut v573: R<1>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v579: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v432: u32;
	let mut v433: R<2>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v414: R<2>;
	let mut v419: R<2>;
	let mut v420: i32;
	let mut v424: R<1>;
	let mut v449: bool;
	let mut v445: R<1>;
	let mut v586: R<2>;
	let mut v618: R<1>;
	let mut v619: R<2>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v440: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v602: R<1>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v606: R<1>;
	let mut v624: bool;
	let mut v469: u32;
	let mut v470: R<2>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v451: R<1>;
	let mut v454: R<2>;
	let mut v612: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v477: R<1>;
	let mut v636: u32;
	let mut v637: R<2>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v644: R<1>;
	let mut v647: u32;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v662: R<1>;
	let mut v668: R<1>;
	let mut v670: R<2>;
	let mut v675: R<2>;
	let mut v676: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v682: R<1>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v699: R<1>;
	let mut v700: R<2>;
	let mut v701: R<1>;
	let mut v702: R<2>;
	let mut v704: R<1>;
	v13 = k;
	v43 = 0u32;
	v72 = (l64(a3)[first(&v13)] as u64);
	v74 = eq64(a3, splat64(v72 as u64));
	v75 = bic_r(v13, v74);
	v76 = any(&v75);
	if v76 {
		v78 = (cx.fp as u64 + 7936);
		v79 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v81 = (cx.fp as u64 + 49664);
		{ let f = [(v81 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v79 as u64) as *mut u8, 176); }
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v78 as u64) as *mut u8, 176); }
		v84 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
		v86 = ceq_r(v84, splat(4294967295u32 as u32));
		v87 = and_r(v13, v86);
		v88 = bic_r(v13, v87);
		v89 = any(&v88);
		if v89 {
			'b7: {
				v93 = (words1(v84)[first(&v88)] as u32);
				v94 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v88, a5, a3, v93);
				v96 = lda_u32(add64(a3, splat64(12u64 as u64)), v88);
				v101 = bsl_w(v88, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v84, v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v103 = lda_u32(add64(a3, splat64(16u64 as u64)), v88);
				v107 = bsl_w(v88, add64(splat64(a2 as u64), cat_w(mul_r(v84, v103), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v113 = mul64(cat_w(mul_r(v84, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v115 = bsl_w(v88, add64(splat64(a4 as u64), v113), splat64(a4 as u64));
				v117 = bsl_w(v88, add64(splat64(a5 as u64), v113), splat64(a5 as u64));
				v120 = add_r(mul_r(sub_r(splat(a27 as u32), v94), splat(16u32 as u32)), a28);
				v121 = lda_u32(a3, v88);
				v126 = lda_u32(add64(v115, mul64(cat_w(add_r(splat(0u32 as u32), v121), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v88);
				v127 = cge_r(v120, v126);
				v128 = v127;
				v129 = bic_r(v88, v128);
				v130 = any(&v129);
				if v130 {
					v134 = lda_u32(add64(v117, splat64(360u64 as u64)), v129);
					v135 = cne_r(v134, splat(0u32 as u32));
					v136 = v135;
					v137 = bic_r(v129, v136);
					v139 = lda_u32(add64(v117, splat64(364u64 as u64)), v137);
					v142 = bsl_r(v129, orr_r(v135, cne_r(v139, splat(0u32 as u32))), v127);
					v145 = v142;
					break 'b7;
				} else {
					v145 = v127;
					break 'b7;
				}
			}
			v146 = v145;
			v147 = and_r(v88, v146);
			v148 = orr_r(v87, v147);
			v149 = bic_r(v88, v148);
			v150 = any(&v149);
			if v150 {
				v153 = lda_u32(add64(v101, splat64(0u64 as u64)), v149);
				v154 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v153);
				v156 = lda_u32(add64(v101, splat64(8u64 as u64)), v149);
				v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v156);
				v159 = lda_u32(add64(v101, splat64(12u64 as u64)), v149);
				v160 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v159);
				v162 = lda_u32(add64(v101, splat64(52u64 as u64)), v149);
				v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v162);
				v165 = lda_u32(add64(v101, splat64(4u64 as u64)), v149);
				v166 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v165);
				v168 = lda_u32(add64(v101, splat64(16u64 as u64)), v149);
				v169 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v149, v78, v168);
				v170 = add64(v166, splat64(324u64 as u64));
				v171 = lda_u32(v170, v149);
				v178 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v171, v120), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v149);
				v181 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v178.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v182 = and_r(v149, v181);
				v183 = orr_r(v148, v182);
				v184 = bic_r(v149, v183);
				v185 = any(&v184);
				if v185 {
					v188 = lda_u32(v107, v184);
					v190 = lda_u32(add64(v107, splat64(12u64 as u64)), v184);
					v191 = (words1(v188)[first(&v184)] as u32);
					v192 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191);
					v193 = (words1(v190)[first(&v184)] as u32);
					v194 = ie094f5493c6b5387(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v184, v154, v163, v166, v120, v191, v193);
					v195 = cne_r(v194, splat(4294967295u32 as u32));
					v197 = and_r(v195, cne_r(v194, splat(4294967294u32 as u32)));
					v199 = and_r(v197, cne_r(v194, splat(4294967293u32 as u32)));
					v203 = ceq_r(and_r(v199, cne_r(v194, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
					v204 = and_r(v184, v203);
					v205 = orr_r(v183, v204);
					v206 = bic_r(v184, v205);
					v207 = any(&v206);
					if v207 {
						'b16: {
							v210 = lda_u32(v170, v206);
							v217 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v210, v120), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v206);
							v218 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v217, v188);
							v219 = and_r(v178, splat(268435455u32 as u32));
							v223 = lda_u32(add64(v154, cat_w(add_r(v218, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v224 = fla(cx.fp as u64 + 23552, 48);
							v225 = add64(v101, splat64(56u64 as u64));
							v226 = lda_u32(v225, v206);
							v227 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v226);
							v228 = add64(v101, splat64(60u64 as u64));
							v229 = lda_u32(v228, v206);
							v230 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v78, v229);
							v231 = fla(cx.fp as u64 + 25088, 48);
							v232 = (l64(v227)[first(&v206)] as u64);
							v234 = eq64(v227, splat64(v232 as u64));
							v235 = bic_r(v206, v234);
							v236 = (l64(v230)[first(&v206)] as u64);
							v238 = eq64(v230, splat64(v236 as u64));
							v239 = bic_r(v206, v238);
							v240 = orr_r(v235, v239);
							v241 = any(&v240);
							if v241 {
								v244 = (l64(v101)[first(&v206)] as u64);
								v245 = (words1(v190)[first(&v206)] as u32);
								ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v244, v227, v230, 5u32, v245, 2u32);
								v247 = fla(cx.fp as u64 + 35840, 48);
								cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 35840), &v206, 48);
								break 'b16;
							} else {
								v250 = (l64(v101)[first(&v206)] as u64);
								v251 = (words1(v190)[first(&v206)] as u32);
								i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v250, v232, v236, 5u32, v251, 2u32);
								v253 = (cx.fp as u64 + 35840);
								cpy(at((cx.fp as u64 + 25088), iota(0), 48), [(v253 as u64); 16], &v206, 48);
								break 'b16;
							}
						}
						'b21: {
							cpyb((cx.fp as u64 + 23552), (cx.fp as u64 + 25088), &v206, 48);
							v258 = add_r(mul_r(v190, splat(8u32 as u32)), v194);
							v260 = lda_u32(add64(v163, splat64(324u64 as u64)), v206);
							v266 = lda_u32(add64(v163, cat_w(add_r(add_r(v260, mul_r(splat(128u32 as u32), v258)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v206);
							v267 = cne_r(v266, splat(0u32 as u32));
							v268 = (words1(v188)[first(&v206)] as u32);
							v269 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v206, v154, v163, v166, v120, v268);
							v271 = cne_r(v269, splat(4294967295u32 as u32));
							v272 = and_r(v206, v271);
							v273 = any(&v272);
							if v273 {
								v275 = (words1(v188)[first(&v272)] as u32);
								v276 = (words1(v190)[first(&v272)] as u32);
								v277 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v272, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v275, v276);
								v279 = ceq_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v272, v279);
								v281 = orr_r(v205, v280);
								v282 = bic_r(v272, v281);
								v283 = any(&v282);
								if v283 {
									'b27: {
										v290 = mul_r(splat(4u32 as u32), v277);
										v296 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v297 = cat_w(v296, R([vdupq_n_u32(0); 1]));
										v303 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
										v306 = add64(v297, sx64(v303));
										v307 = cne_r(v219, splat(268435455u32 as u32));
										v310 = and_r(v307, cne_r(v219, splat(268435454u32 as u32)));
										v311 = and_r(v282, v310);
										v312 = any(&v311);
										if v312 {
											v319 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v311);
											v320 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v311, v78, v319);
											(v338, v339) = (v311, splat(0u32 as u32));
											'l26: loop {
												'b38: {
													v340 = any(&v338);
													if v340 {
														v348 = clt_r(v339, v223);
														v349 = and_r(v338, v348);
														v350 = any(&v349);
														if v350 {
															v353 = (words1(v339)[first(&v349)] as u32);
															v354 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v353);
															i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v349, v320, v219, v339, v354);
															v356 = bic_r(v349, v281);
															v357 = any(&v356);
															if v357 {
																v361 = bsl_r(v356, add_r(v339, splat(1u32 as u32)), v339);
																(v338, v339) = (v356, v361);
																continue 'l26;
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
												'b50: {
													v342 = bic_r(v311, v281);
													v343 = v267;
													v344 = and_r(v342, v343);
													v345 = any(&v344);
													if v345 {
														v364 = i2fa30ab67d3014e6(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, splat64(v78 as u64), v154, v163, v224, v166, v120);
														i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v344, v320, v219, v223, v364);
														break 'b50;
													} else {
														break 'b50;
													}
												}
												v369 = eq64(v297, splat64((0i64 as i64) as u64));
												v370 = bic_r(v342, v369);
												v372 = bsl_r(v370, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
												v374 = lda_u64(add64(v320, splat64(600u64 as u64)), v342);
												v379 = add64(v320, add64(v374, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
												v380 = v372;
												sta_u32(v379, v342, v380);
												ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v342, v320, v219, v380);
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
									v328 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v290, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v282);
									v329 = eq64(v297, v306);
									v332 = orr_r(v329, ceq_r(v328, splat(268435455u32 as u32)));
									v333 = and_r(v282, v332);
									v334 = orr_r(v281, v333);
									v335 = bic_r(v282, v334);
									v336 = any(&v335);
									if v336 {
										'b47: {
											v384 = (words1(v188)[first(&v335)] as u32);
											v385 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v154, v163, v166, v120, v384);
											v390 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v385), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v335);
											v391 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v335, v78, v390);
											v393 = lt64s(splat64((0i64 as i64) as u64), v297);
											v394 = and_r(v335, v393);
											v395 = any(&v394);
											if v395 {
												(v406, v407) = (v394, splat(0u32 as u32));
												'l46: loop {
													'b60: {
														v408 = any(&v406);
														if v408 {
															v427 = clt_r(v407, v223);
															v428 = and_r(v406, v427);
															v429 = any(&v428);
															if v429 {
																v432 = (words1(v407)[first(&v428)] as u32);
																v433 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v432);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v428, v391, v328, v407, v433);
																v435 = bic_r(v428, v334);
																v436 = any(&v435);
																if v436 {
																	v440 = bsl_r(v435, add_r(v407, splat(1u32 as u32)), v407);
																	(v406, v407) = (v435, v440);
																	continue 'l46;
																} else {
																	break 'b60;
																}
															} else {
																break 'b60;
															}
														} else {
															break 'b60;
														}
													}
													v410 = bic_r(v394, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v410, v391, v328, v223, v297);
													v412 = ((-1i64 as i32) as u32);
													v414 = lda_u64(add64(v391, splat64(600u64 as u64)), v410);
													v419 = add64(v391, add64(v414, cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 1]))));
													v420 = (v412 as i32);
													sta_u32(v419, v410, splat(v420 as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v410, v391, v328, splat(v420 as u32));
													v424 = bsl_r(v410, add_r(v328, splat(1u32 as u32)), v328);
													v400 = v424;
													break 'b47;
												}
											} else {
												v400 = v328;
												break 'b47;
											}
										}
										'b62: {
											v402 = lt64s(splat64((0i64 as i64) as u64), v306);
											v403 = and_r(v335, v402);
											v404 = any(&v403);
											if v404 {
												(v447, v448) = (v403, splat(0u32 as u32));
												'l61: loop {
													'b75: {
														v449 = any(&v447);
														if v449 {
															v464 = clt_r(v448, v223);
															v465 = and_r(v447, v464);
															v466 = any(&v465);
															if v466 {
																v469 = (words1(v448)[first(&v465)] as u32);
																v470 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v469);
																i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v465, v391, v400, v448, v470);
																v472 = bic_r(v465, v334);
																v473 = any(&v472);
																if v473 {
																	v477 = bsl_r(v472, add_r(v448, splat(1u32 as u32)), v448);
																	(v447, v448) = (v472, v477);
																	continue 'l61;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v451 = bic_r(v403, v334);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v451, v391, v400, v223, v306);
													v454 = lda_u64(add64(v391, splat64(600u64 as u64)), v451);
													sta_u32(add64(v391, add64(v454, cat_w(mul_r(splat(4u32 as u32), v400), R([vdupq_n_u32(0); 1])))), v451, splat((1i64 as i32) as u32));
													ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v451, v391, v400, splat((1i64 as i32) as u32));
													break 'b62;
												}
											} else {
												break 'b62;
											}
										}
										v445 = orr_r(v334, v335);
										v286 = v445;
										break 'b21;
									} else {
										v286 = v334;
										break 'b21;
									}
								} else {
									v286 = v281;
									break 'b21;
								}
							} else {
								v286 = v205;
								break 'b21;
							}
						}
						v287 = bic_r(v206, v286);
						v288 = any(&v287);
						if v288 {
							v481 = ceq_r(v219, splat(268435455u32 as u32));
							v482 = and_r(v287, v481);
							v483 = orr_r(v286, v482);
							v484 = bic_r(v287, v483);
							v485 = any(&v484);
							if v485 {
								'b41: {
									v488 = lda_u32(v170, v484);
									v495 = lda_u32(add64(v166, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v488, v120), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v484);
									v497 = v495;
									v498 = v267;
									v499 = and_r(v484, v498);
									v500 = fla(cx.fp as u64 + 23584, 48);
									v501 = ld_u32(((cx.fp as u64 + 23584)) as *const u8, iota(0), 48);
									v503 = and_r(v267, cne_r(v501, splat(0u32 as u32)));
									v504 = v503;
									v505 = and_r(v484, v504);
									v506 = any(&v505);
									if v506 {
										v509 = fla(cx.fp as u64 + 27392, 128);
										v510 = ib6f24230e7253e04(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v505, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v509);
										break 'b41;
									} else {
										break 'b41;
									}
								}
								'b57: {
									v513 = v497;
									v515 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v516 = and_r(v484, v515);
									v517 = any(&v516);
									if v517 {
										'b63: {
											v519 = lda_u32(v225, v516);
											v520 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, v78, v519);
											v521 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v516, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
											v522 = mul_r(splat(8u32 as u32), v219);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v192);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, v521);
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(268435455u32 as u32));
											v551 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
											v552 = and_r(v516, v504);
											v553 = bic_r(v516, v504);
											v554 = any(&v552);
											if v554 {
												v561 = mul_r(splat(8u32 as u32), v192);
												v567 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v573 = lda_u32(add64(v163, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v561, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v552);
												v575 = ia036021d7ec5c288(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v567, v521, sub_r(v573, splat(1u32 as u32)));
												v576 = lo::<1, 2>(v575);
												v579 = v576;
												break 'b63;
											} else {
												v579 = splat(v43 as u32);
												break 'b63;
											}
										}
										'b76: {
											sta_u32(v551, v516, bsl_r(v553, splat(0u32 as u32), v579));
											v586 = add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
											sta_u32(v586, v516, bsl_r(v553, splat(0u32 as u32), splat(1u32 as u32)));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											sta_u32(add64(v520, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v522, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v516, splat(0u32 as u32));
											if v554 {
												v602 = lda_u32(v228, v552);
												v603 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, v78, v602);
												v604 = fla(cx.fp as u64 + 27392, 128);
												v606 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
												i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v552, splat64(v78 as u64), v163, v224, v603, v194, v604, v223, splat(if false { u32::MAX } else { 0 }), orr_r(v606, add_r(v219, splat(1u32 as u32))));
												break 'b76;
											} else {
												break 'b76;
											}
										}
										v612 = orr_r(v483, v516);
										v557 = v612;
										break 'b57;
									} else {
										v557 = v483;
										break 'b57;
									}
								}
								v558 = bic_r(v484, v557);
								v559 = any(&v558);
								if v559 {
									v618 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(5u32 as u32), v194), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v558);
									v619 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v558, v78, v618);
									(v622, v623) = (v558, splat(0u32 as u32));
									'l72: loop {
										'b83: {
											v624 = any(&v622);
											if v624 {
												v631 = clt_r(v623, v223);
												v632 = and_r(v622, v631);
												v633 = any(&v632);
												if v633 {
													v636 = (words1(v623)[first(&v632)] as u32);
													v637 = i9b064ec1156aaa11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v636);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v632, v619, v219, v623, v637);
													v639 = bic_r(v632, v557);
													v640 = any(&v639);
													if v640 {
														v644 = bsl_r(v639, add_r(v623, splat(1u32 as u32)), v623);
														(v622, v623) = (v639, v644);
														continue 'l72;
													} else {
														break 'b83;
													}
												} else {
													break 'b83;
												}
											} else {
												break 'b83;
											}
										}
										'b88: {
											v626 = and_r(v558, v498);
											v627 = bic_r(v558, v498);
											v628 = any(&v626);
											if v628 {
												v647 = (words1(v188)[first(&v626)] as u32);
												v648 = (words1(v190)[first(&v626)] as u32);
												v649 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v154, v163, v166, v120, v647, v648);
												v650 = i884ed138d57c8f01(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v169, v120, v218, v649, v647, v648);
												v653 = v650;
												break 'b88;
											} else {
												v653 = splat(v43 as u32);
												break 'b88;
											}
										}
										'b91: {
											v654 = bsl_r(v627, splat(4294967295u32 as u32), v653);
											if v628 {
												v662 = lda_u32(add64(v169, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v654), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v626);
												i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v626, v619, v219, v223, cat_w(sub_r(splat(4294967295u32 as u32), v662), R([vdupq_n_u32(0); 1])));
												break 'b91;
											} else {
												break 'b91;
											}
										}
										'b94: {
											v668 = v513;
											v670 = lda_u64(add64(v619, splat64(600u64 as u64)), v558);
											v675 = add64(v619, add64(v670, cat_w(mul_r(splat(4u32 as u32), v219), R([vdupq_n_u32(0); 1]))));
											v676 = v668;
											sta_u32(v675, v558, v676);
											ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v558, v619, v219, v676);
											v679 = and_r(v558, v504);
											v680 = any(&v679);
											if v680 {
												v682 = lda_u32(v228, v679);
												v683 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, v78, v682);
												v684 = fla(cx.fp as u64 + 27392, 128);
												v685 = i8077e3c64521d566(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v154, v157, v160, v163, v224, v166, v120, v218, v192);
												v686 = cne_r(v685, splat(4294967295u32 as u32));
												v687 = R(core::array::from_fn(|r| vshlq_u32(v194.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
												i4877eccb6480ccb5(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v679, splat64(v78 as u64), v163, v224, v683, v194, v684, v223, v686, orr_r(v687, add_r(v219, splat(1u32 as u32))));
												break 'b94;
											} else {
												break 'b94;
											}
										}
										v695 = and_r(v503, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v513.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
										v696 = and_r(v558, v695);
										v697 = any(&v696);
										if v697 {
											v699 = lda_u32(v228, v696);
											v700 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v699);
											v701 = lda_u32(v225, v696);
											v702 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v78, v701);
											v704 = lda_u32(add64(v702, splat64(360u64 as u64)), v696);
											ib5bd39bcad519a13(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v696, v700, v704, v194, v619, v219);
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
		} else {
			return ;
		}
	} else {
		i2f807048c8697e68(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v72, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

