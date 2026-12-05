//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
pub(super) unsafe fn i2b9b5e6bc7b9d462(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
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
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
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
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v241: u64;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v147: R<2>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: u64;
	let mut v279: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v692: u64;
	let mut v693: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v368: R<2>;
	let mut v385: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v397: u32;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v425: R<4>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v431: R<2>;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v437: R<4>;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v446: R<4>;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<4>;
	let mut v455: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<4>;
	let mut v463: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v407: u32;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v536: bool;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: u32;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: u32;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v422: u32;
	let mut v589: R<4>;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v538: R<2>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: u32;
	let mut v632: R<2>;
	let mut v633: u32;
	let mut v603: R<2>;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v544: R<2>;
	let mut v545: R<4>;
	let mut v548: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v558: R<4>;
	let mut v559: R<2>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v569: R<4>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v606: bool;
	let mut v644: R<4>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: bool;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v658: R<4>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v615: R<2>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v681: R<2>;
	let mut v685: R<2>;
	let mut v688: R<4>;
	let mut v689: R<2>;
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v84 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a5, a3, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, a5, a3, v87);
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
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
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
			iaab83d3eb333f8c5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v95, v98);
			v153 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v14, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v14, 168);
			v156 = (cx.fp as u64).wrapping_add(31744);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v158);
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
			v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v175);
			v178 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v81, v178);
			v180 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v181 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v183 = lda_u32(add64(v181, splat64(332u64 as u64)), v14);
			v186 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v187 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v188 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v189 = sub_r(v183, splat(1u32 as u32));
			v190 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v191 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 168)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v191, v189);
			v193 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v14, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v14, 24);
			v196 = ic01f45b52f91be8c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, v187);
			v197 = i11c3c473b682dcfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v14, splat64(v156 as u64), v187, v196);
			v199 = ceq_r(v197, splat(4294967295u32 as u32));
			v200 = bic_r(v14, v199);
			v201 = bsl_r(v200, splat(0u32 as u32), v183);
			v202 = add_r(v201, splat(2u32 as u32));
			v204 = add_r(v202, mul_r(splat(2u32 as u32), v186));
			v205 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v14, 16);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v208 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v209 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v213 = lda_u32(add64(v207, cat_w(add_r(v209, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v14, 16);
			v215 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v216 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v220 = lda_u32(add64(v215, cat_w(add_r(v216, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v14, 16);
			v222 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v223 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v227 = lda_u32(add64(v222, cat_w(add_r(v223, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v14, 16);
			v229 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v234 = lda_u32(add64(v229, cat_w(add_r(v230, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v14);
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
								v277 = iba74208267ef5049(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v150, v176, v201, v204, v248, v245, a30, a31, a27);
								v279 = (v277.wrapping_shr(32u64 as u32) as u32);
								v282 = clt_r(a30, splat(((v277 as u32)) as u32));
								v283 = and_r(v273, v282);
								v284 = bic_r(v273, v282);
								v286 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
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
									i797f4dce618123c0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v296, v150, v176, v179, v201, v290);
									v303 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v296, 32);
									v305 = add64(v300, splat64(0u64 as u64));
									cpy(at((cx.fp as u64).wrapping_add(38144).wrapping_add(0u64), iota(0), 32), at((cx.fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), &v296, 24);
									v309 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(39168).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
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
									v328 = ic01f45b52f91be8c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v323, v327);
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
									v336 = i11c3c473b682dcfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v323, splat64(v156 as u64), v335, v333);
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
							v348 = add64(splat64(a28 as u64), mul64(cat_w(v345, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v349 = v344;
							v350 = and_r(v273, v349);
							v351 = bic_r(v273, v349);
							v353 = bsl_r(v351, splat(4294967295u32 as u32), bsl_r(v350, v290, v255));
							{ let i = words2(v345); stj_u32(v273, v353, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v355 = add_r(v345, splat(1u32 as u32));
							v358 = add64(splat64(a28 as u64), mul64(cat_w(v355, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v359 = lo::<2, 4>(v333);
							{ let i = words2(v355); stj_u32(v273, v359, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
													i797f4dce618123c0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v404, v150, v176, v179, v201, splat(v407 as u32));
													v410 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v404, 32);
													v412 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v413 = i07f88c3b46a4c987(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v404, v408, v412);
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
										v426 = ib34101879fd5e077(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v372, v425);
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
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v434, a30, a31, a27);
									v437 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v273, 8);
									v440 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v441 = fla((cx.fp as u64).wrapping_add(42496), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v431, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v273, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v273, 16);
									v446 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v447 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v451 = lda_u32(add64(v446, cat_w(add_r(v447, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
									v452 = bsl_r(v273, v451, v258);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v273, 16);
									v454 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v455 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v459 = lda_u32(add64(v454, cat_w(add_r(v455, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
									v460 = bsl_r(v273, v459, v259);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v273, 16);
									v462 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v463 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v467 = lda_u32(add64(v462, cat_w(add_r(v463, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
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
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v487, 16);
										v491 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										v492 = add_r(v491, splat(88u32 as u32));
										v495 = and_r(v492, splat(((!0u32)) as u32));
										v496 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v499 = lda_u32(add64(v496, cat_w(v492, R([vdupq_n_u32(0); 2]))), v487);
										v503 = bsl_r(v487, add_r(v495, mul_r(v499, splat((1i64 as i32) as u32))), v261);
										v504 = add_r(v503, v460);
										v505 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v508 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v509 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words2(iota(0)); stj_u32(v487, v509, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v533, v534, v535) = (v487, v262, v506);
										'l48: loop {
											'b58: {
												v536 = any(&v533);
												if v536 {
													v589 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v590 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v591 = iaca829e68026185d(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v533, v589, v507, v590);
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
																	v617 = add64(splat64(v173 as u64), cat_w(v605, R([vdupq_n_u32(0); 2])));
																	v618 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	v619 = 8u32.wrapping_mul(v604);
																	{ let i = words2(v605); stj_u8(v610, and_r(R(core::array::from_fn(|r| vshlq_u32(v618.0[r], vdupq_n_s32(-(((v619 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v487, 16);
											v540 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v541 = add_r(v540, splat(64u32 as u32));
											v542 = (!7u32);
											v544 = and_r(v541, splat(v542 as u32));
											v545 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v548 = lda_u32(add64(v545, cat_w(v541, R([vdupq_n_u32(0); 2]))), v487);
											v552 = bsl_r(v487, add_r(v544, mul_r(v548, splat((8i64 as i32) as u32))), v263);
											v553 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v556 = add_r(v552, mul_r(splat(8u32 as u32), add_r(v452, v553)));
											v558 = add64(splat64(v173 as u64), cat_w(v556, R([vdupq_n_u32(0); 2])));
											v559 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v556); stj_u64(v487, cat_w(add_r(add_r(v460, v559), v431), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v156 as u64); 8], &v487, 16);
											v565 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											v566 = add_r(v565, splat(72u32 as u32));
											v568 = and_r(v566, splat(v542 as u32));
											v569 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v572 = lda_u32(add64(v569, cat_w(v566, R([vdupq_n_u32(0); 2]))), v487);
											v576 = bsl_r(v487, add_r(v568, mul_r(v572, splat((8i64 as i32) as u32))), v264);
											v577 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v580 = add_r(v576, mul_r(splat(8u32 as u32), add_r(v452, v577)));
											{ let i = words2(v580); stj_u64(v487, v333, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words2(a30); stj_u32(v273, v513, |j| ((0u64.wrapping_add((v241 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v520 = bic_r(v273, v486);
									v522 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, splat(1u32 as u32), v265));
									v523 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v522, a30, a31, a27);
									v524 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, v431, v266));
									v527 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v273, v526, a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v273, splat(v527 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v530 = and_r(v273, v109);
									v531 = any(&v530);
									if v531 {
										v628 = (words2(v213)[first(&v530) & 7] as u32);
										v629 = (words2(v452)[first(&v530) & 7] as u32);
										v630 = (words2(v468)[first(&v530) & 7] as u32);
										v631 = (words2(v460)[first(&v530) & 7] as u32);
										v632 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v633 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v530) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v530, v156, v628, v629, v523, v630, v631, v633);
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
											{ let i = words2(iota(0)); stj_u32(v641, v341, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v648 = and_r(ceq_r(v320, R([vdupq_n_u32(0); 2])), v343);
											v649 = and_r(v641, v648);
											v650 = bic_r(v641, v648);
											v651 = any(&v649);
											if v651 {
												v658 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v659 = i11c3c473b682dcfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v649, splat64(v156 as u64), v658, v333);
												v660 = cne_r(v659, splat(4294967295u32 as u32));
												v661 = v660;
												v662 = and_r(v649, v661);
												v663 = add_r(v213, v452);
												v664 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v668 = and_r(v660, clt_r(v659, add_r(v663, v664)));
												v669 = and_r(v649, v668);
												v670 = bic_r(v649, v668);
												v672 = bsl_r(v670, splat(0u32 as u32), bsl_r(v669, v659, v267));
												{ let i = words2(iota(0)); stj_u32(v649, v672, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v676, v677) = (v659, v672);
												break 'b70;
											} else {
												(v676, v677) = (v514, v267);
												break 'b70;
											}
										}
										v678 = and_r(v650, v371);
										v679 = bic_r(v650, v371);
										{ let i = words2(iota(0)); stj_u32(v678, v513, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v681 = and_r(v679, v349);
										v685 = ld_u32(base_on(&v681, 0u64.wrapping_add((v241 as u64))), ix_on(v681, v368), 4);
										{ let i = words2(iota(0)); stj_u32(v681, v685, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v688 = add64(splat64(v176 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
										v689 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v321); stj_u32(v641, v689, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `ukl_stc_u64`, called.
pub(super) unsafe fn i2bb844104b8b3e91(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v22: bool;
	'b3: {
		v1 = k;
		v12 = ceq_r((lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v15 = any(&v13);
		if v15 {
			sta_u64(add64(splat64(a0 as u64), a1), v13, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v14);
	if v22 {
		ic3092915afdacaf5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v14, a0, a1, a2, 64u32);
		return ;
	} else {
		return ;
	}
}

/// `layer_of`, called.
pub(super) unsafe fn i2be3223efecb339d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<4>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v38 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0, a1);
		v39 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i3e4176c2032c69e2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((cx.fp as u64).wrapping_add(8704), 80);
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v38, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, v76, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v62, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v71, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v61, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v73, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v44, v75, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u64(v44, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = ib3e696f69c74ffe2(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((cx.fp as u64).wrapping_add(8704), 80);
		{ let i = words2(iota(0)); stj_u64(v107, v113, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v117, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v121, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v155, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, v139, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v125, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v123, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v140, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v150, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v152, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u32(v107, v154, |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		{ let i = words2(iota(0)); stj_u64(v107, splat64(v39 as u64), |j| (((cx.fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn i2c5356ecdaec27c9(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<2>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i82ba41f0c34e239e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `consolidate_stats_items_inner`, called.
pub(super) unsafe fn i2c59a4c50d040b9b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v143 = i8b7a19a894160eb9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_rows_get`, called.
pub(super) unsafe fn i2c5c4aede00ce252(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, mul_r(a3, splat(776u32 as u32)));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = i7438aefdbd1dc525(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `cache_is_key`, called.
pub(super) unsafe fn i2c6689ffd4222938(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v41: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v70: u32;
	'b5: {
		v3 = k;
		v11 = 0u32;
		v16 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v18 = cne_r(v17, a2);
		v19 = v18;
		v20 = bic_r(v3, v19);
		v21 = add_r(a1, splat(4u32 as u32));
		v24 = ld_u32(base_on(&v20, 0u64.wrapping_add((a0 as u64))), ix_on(v20, v21), 1);
		v27 = orr_r(v18, cne_r(v24, splat(a3 as u32)));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			'b8: {
				if v30 {
					if ((0u32 < a3)) {
						(v36, v37, v38, v39, v40) = (v29, 0u32, splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v28);
						'l9: loop {
							v41 = add64(v16, splat64(8u64 as u64));
							v43 = (2u32.wrapping_mul(v37) as u64);
							v45 = ld_u16(base_on(&v36, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v43 as u64))), ix_on(v36, a1), 1);
							v47 = bsl_r(v36, v45, v38);
							v51 = (((base_on(&v36, (a4.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v53 = cne_r(v47, splat(v51 as u32));
							v54 = and_r(v36, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v39);
							v56 = orr_r(v40, v54);
							v57 = bic_r(v36, v56);
							v58 = any(&v57);
							if v58 {
								v70 = v37.wrapping_add(1u32);
								if v58 {
									if ((v70 < a3)) {
										(v36, v37, v38, v39, v40) = (v57, v70, v47, v55, v56);
										continue 'l9;
									} else {
										(v60, v61) = (v56, v55);
										break 'b8;
									}
								} else {
									(v60, v61) = (v56, v55);
									break 'b8;
								}
							} else {
								(v60, v61) = (v56, v55);
								break 'b8;
							}
						}
					} else {
						(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v60, v61) = (v28, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v62 = bic_r(v29, v60);
			v63 = bsl_r(v62, splat(if true { u32::MAX } else { 0 }), v61);
			v34 = v63;
			break 'b5;
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `phase_ixmarks`, called.
pub(super) unsafe fn i2c93647a45457888(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) {
	let mut v3: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v69: R<4>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: u64;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v159: R<2>;
	let mut v161: R<4>;
	let mut v164: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v179: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v180: R<2>;
	let mut v182: R<2>;
	v3 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 2]);
	v23 = (((a1 as u64)) as *const u64).read_unaligned();
	v25 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v26 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((a2 as u64) as *const u8, (v26 as u64) as *mut u8, 472);
	v28 = (cx.fp as u64).wrapping_add(3804);
	v29 = (((v28 as u64)) as *const u32).read_unaligned();
	v30 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(splat(v29 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v31 = (((v28 as u64)) as *const u32).read_unaligned();
	v32 = bsl_r(v3, { let w0 = words2(a4); let w1 = words2(splat(v31 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v33 = (((v26 as u64)) as *const u32).read_unaligned();
	v35 = cge_r(v30, splat(v33 as u32));
	v36 = and_r(v3, v35);
	v37 = bic_r(v3, v36);
	v38 = any(&v37);
	if v38 {
		v40 = iefa9d542df137fc0(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v37, a0, v26, v30);
		v41 = (cx.fp as u64).wrapping_add(22272);
		core::ptr::copy((v26 as u64) as *const u8, (v41 as u64) as *mut u8, 472);
		v43 = iefa9d542df137fc0(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v37, a0, v41, v30);
		v44 = add_r(v43, splat(4u32 as u32));
		v47 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v44), 1);
		v49 = cne_r(v47, splat(0u32 as u32));
		v50 = and_r(v37, v49);
		v51 = orr_r(v36, v50);
		v52 = bic_r(v37, v51);
		v53 = any(&v52);
		if v53 {
			v57 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), a4));
			v60 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v52, v57), 1);
			v62 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), v60));
			v65 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v52, v62), 1);
			v66 = add_r(v40, splat(32u32 as u32));
			v67 = (!3u32);
			v69 = cat_w(and_r(v66, splat(v67 as u32)), R([vdupq_n_u32(0); 2]));
			v72 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v66), 1);
			v76 = lo::<2, 4>(add64(v69, mul64(sx64(v72), splat64((4i64 as i64) as u64))));
			v77 = lo::<2, 4>(v65);
			v78 = (cx.fp as u64).wrapping_add(3812);
			v79 = (((v78 as u64)) as *const u32).read_unaligned();
			v83 = add_r(v76, mul_r(splat(4u32 as u32), and_r(v77, splat(v79.wrapping_sub(1u32) as u32))));
			v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v83), 1);
			v88 = lo::<2, 4>(shr64(v65, (32u64 as u32) % 64));
			v89 = (!1u32);
			v90 = and_r(v88, splat(v89 as u32));
			(v93, v94, v95, v96) = (v52, v32, v10, splat(v9 as u32));
			'l5: loop {
				v97 = any(&v93);
				if v97 {
					v99 = cgt_r(v94, v86);
					v103 = and_r(v99, cgt_r(add_r(v94, splat(8u32 as u32)), v32));
					v104 = and_r(v93, v103);
					v105 = any(&v104);
					if v105 {
						'b14: {
							v108 = (((v28 as u64)) as *const u32).read_unaligned();
							v113 = add_r(splat(a3 as u32), mul_r(splat(4u32 as u32), sub_r(add_r(mul_r(v30, splat(v108 as u32)), v94), splat(1u32 as u32))));
							v116 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v104, v113), 1);
							v118 = add_r(splat(v25 as u32), mul_r(splat(8u32 as u32), v116));
							v121 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v104, v118), 1);
							v126 = cne_r(and_r((lo::<2, 4>(shr64(v121, (32u64 as u32) % 64))), splat(v89 as u32)), v90);
							v127 = and_r(v104, v126);
							v128 = bic_r(v104, v95);
							v129 = bic_r(v128, v127);
							v130 = bic_r(v129, v51);
							v131 = any(&v130);
							if v131 {
								'b15: {
									v134 = v26.wrapping_add(232u64);
									v135 = (((v28 as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v130, { let w0 = words2(v116); let w1 = words2(splat(v135 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v137 = (((v28 as u64)) as *const u32).read_unaligned();
									v138 = bsl_r(v130, { let w0 = words2(v60); let w1 = words2(splat(v137 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
									v139 = v26.wrapping_add(56u64);
									v140 = cat_w(v30, R([vdupq_n_u32(0); 2]));
									v142 = add64(splat64(v139 as u64), mul64(v140, splat64(32u64 as u64)));
									v143 = v26.wrapping_add(16u64);
									v146 = ld_u32((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v130, v30), 4);
									v147 = ic55f80f5d9cb7236(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, splat64(v134 as u64), v136, v138, v142, v146);
									v148 = v147;
									v149 = and_r(v130, v148);
									v150 = any(&v149);
									if v150 {
										v159 = add_r(v40, splat(48u32 as u32));
										v161 = cat_w(and_r(v159, splat(v67 as u32)), R([vdupq_n_u32(0); 2]));
										v164 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v169 = bsl_r(v149, (lo::<2, 4>(add64(v161, mul64(sx64(v164), splat64((4i64 as i64) as u64))))), v96);
										v171 = add_r(v169, mul_r(splat(4u32 as u32), v32));
										v173 = add64(splat64(a0 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
										v174 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v171), 1);
										{ let i = words2(v171); stj_u32(v149, orr_r(v174, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v179 = v169;
										break 'b15;
									} else {
										v179 = v96;
										break 'b15;
									}
								}
								v180 = orr_r(v95, v130);
								(v153, v154) = (v180, v179);
								break 'b14;
							} else {
								(v153, v154) = (v95, v96);
								break 'b14;
							}
						}
						v155 = bic_r(v104, v153);
						v156 = bic_r(v155, v51);
						v157 = any(&v156);
						if v157 {
							v182 = sub_r(v94, splat(1u32 as u32));
							(v93, v94, v95, v96) = (v156, v182, v153, v154);
							continue 'l5;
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
}

/// `consolidate_open_items_inner`, called.
pub(super) unsafe fn i2c940a151f892933(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `desc_row`, called.
pub(super) unsafe fn i2ca2093c1347537d(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
				v33 = lda_u32(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `phase_encruns`, called.
pub(super) unsafe fn i2cc7cf728d29645e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v19: i64;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v117: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v163: R<2>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v21 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(292u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v30 = a0.wrapping_add(240u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		if ((v21 > 1u32)) {
			v36 = v21;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		v37 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(splat(v36 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v38 = bsl_r(v1, { let w0 = words2(a1); let w1 = words2(splat(v36 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v39 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v40 = add_r(splat(v23 as u32), v37);
		v41 = fla((cx.fp as u64).wrapping_add(13312), 32);
		i9e993d66ccee747d(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v1, v30, v40, 0u32, 0u32);
		v43 = fla((cx.fp as u64).wrapping_add(22016), 32);
		cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(22016), &v1, 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v1, 32);
		v46 = mul_r(splat(4u32 as u32), v37);
		v49 = add_r(splat(v25 as u32), mul_r(v46, splat(v27.wrapping_add(1u32) as u32)));
		v52 = add_r(splat(v29 as u32), mul_r(mul_r(splat(8u32 as u32), v37), splat(v27 as u32)));
		v54 = ceq_r(v38, splat(0u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			v58 = fla((cx.fp as u64).wrapping_add(16896), 104);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 104), [(v30 as u64); 8], &v55, 104);
			v60 = fla((cx.fp as u64).wrapping_add(16936), 104);
			v61 = ld_u32(((cx.fp as u64).wrapping_add(16936)) as *const u8, iota(0), 104);
			v62 = fla((cx.fp as u64).wrapping_add(16992), 104);
			v63 = ld_u32(((cx.fp as u64).wrapping_add(16992)) as *const u8, iota(0), 104);
			v70 = add_r(add_r(v61, mul_r(add_r(mul_r(add_r(mul_r(v40, v63), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
			v73 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v55, v70), 1);
			v75 = add_r(v49, mul_r(splat(4u32 as u32), v73));
			{ let i = words2(v75); stj_u32(v55, splat(v27 as u32), |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v81 = mul_r(v38, splat(128u32 as u32));
	v82 = add_r(v81, splat(128u32 as u32));
	v84 = clt_r(splat(v27 as u32), v82);
	v85 = bic_r(v1, v84);
	v86 = bsl_r(v85, v82, splat(v27 as u32));
	v88 = cge_r(v81, v86);
	v89 = and_r(v1, v88);
	v90 = bic_r(v1, v89);
	v91 = any(&v90);
	if v91 {
		'b11: {
			v93 = fla((cx.fp as u64).wrapping_add(16896), 104);
			cpy(at((cx.fp as u64).wrapping_add(16896), iota(0), 104), [(v30 as u64); 8], &v90, 104);
			v95 = fla((cx.fp as u64).wrapping_add(16932), 104);
			v96 = ld_u32(((cx.fp as u64).wrapping_add(16932)) as *const u8, iota(0), 104);
			v97 = fla((cx.fp as u64).wrapping_add(16984), 104);
			v98 = ld_u32(((cx.fp as u64).wrapping_add(16984)) as *const u8, iota(0), 104);
			v105 = add_r(add_r(v96, mul_r(add_r(mul_r(add_r(mul_r(v40, v98), v38), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32));
			v108 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v90, v105), 1);
			v110 = cgt_r(v81, splat(0u32 as u32));
			v111 = and_r(v90, v110);
			v112 = bic_r(v90, v110);
			v113 = any(&v111);
			if v113 {
				v117 = i52ee758bb62280e2(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v111, splat64(a0 as u64), v39, sub_r(v81, splat(1u32 as u32)));
				v120 = v117;
				break 'b11;
			} else {
				v120 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v121 = bsl_w(v112, splat64((0i64 as i64) as u64), v120);
		(v123, v124, v125, v126) = (v90, v81, v121, v108);
		'l12: loop {
			v127 = any(&v123);
			if v127 {
				v130 = clt_r(v124, v86);
				v131 = and_r(v123, v130);
				v132 = any(&v131);
				if v132 {
					'b19: {
						v135 = ifac3cf27460df797(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v131, a0, v39, v124);
						v136 = ceq_r(v124, splat(0u32 as u32));
						v139 = orr_r(v136, ne64(v135, v125));
						v140 = and_r(v131, v139);
						v141 = any(&v140);
						if v141 {
							v145 = add_r(v49, mul_r(splat(4u32 as u32), v126));
							{ let i = words2(v145); stj_u32(v140, v124, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v150 = add_r(v52, mul_r(splat(8u32 as u32), v126));
							{ let i = words2(v150); stj_u64(v140, v135, |j| ((0u64.wrapping_add((v31 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v155 = bsl_r(v140, add_r(v126, splat(1u32 as u32)), v126);
							v158 = v155;
							break 'b19;
						} else {
							v158 = v126;
							break 'b19;
						}
					}
					v159 = bsl_w(v131, v135, v125);
					v160 = bic_r(v131, v89);
					v161 = any(&v160);
					if v161 {
						v163 = add_r(v124, splat(1u32 as u32));
						(v123, v124, v125, v126) = (v160, v163, v159, v158);
						continue 'l12;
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

/// `wave_head_clear_items_n`, called.
pub(super) unsafe fn i2ce0278233f26fd5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `merge_ranks_inner`, called.
pub(super) unsafe fn i2ce872ce7bcefa70(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v179: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v216: u64;
	let mut v218: R<4>;
	let mut v220: R<4>;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u32;
	let mut v231: u32;
	let mut v233: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				'b12: {
					v105 = (cx.fp as u64).wrapping_add(19968);
					v106 = (cx.fp as u64).wrapping_add(26624);
					i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v67, v70, false);
					v108 = (cx.fp as u64).wrapping_add(116736);
					core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 208);
					core::ptr::copy((v106 as u64) as *const u8, (v105 as u64) as *mut u8, 208);
					v112 = (((v106.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
					v113 = (cx.fp as u64).wrapping_add(33280);
					v114 = v67.wrapping_add(4u64);
					v115 = (((v114 as u64)) as *const u32).read_unaligned();
					v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v115);
					v117 = (cx.fp as u64).wrapping_add(35328);
					i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v116, v112);
					v119 = (cx.fp as u64).wrapping_add(100352);
					core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					core::ptr::copy((v117 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
					v123 = (((v117.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v125 = (((v117.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v126 = (((v114 as u64)) as *const u32).read_unaligned();
					v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v126);
					v128 = fla((cx.fp as u64).wrapping_add(37632), 104);
					v130 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v53, v130);
					v132 = fla((cx.fp as u64).wrapping_add(97280), 64);
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v102, 64);
					v134 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v136 = lda_u32(add64(v134, splat64(4u64 as u64)), v102);
					v137 = fla((cx.fp as u64).wrapping_add(40960), 104);
					ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v131, splat64(v105 as u64), v136);
					v139 = fla((cx.fp as u64).wrapping_add(122880), 104);
					cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v102, 104);
					cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v102, 104);
					v143 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v145 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v147 = (((v123.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v149 = clt_r(v93, splat(v147 as u32));
					v150 = and_r(v102, v149);
					v151 = any(&v150);
					if v151 {
						iaa6a3058dca2de4f(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v150, splat64(v105 as u64), splat64(v113 as u64), v128, v127, v93);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v102, 64);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v160 = lda_u32(add64(v158, splat64(0u64 as u64)), v102);
					v162 = clt_r(v93, v160);
					v163 = and_r(v102, v162);
					v164 = any(&v163);
					if v164 {
						cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v163, 64);
						v167 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
						v168 = fla((cx.fp as u64).wrapping_add(97304), 64);
						v169 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
						v170 = fla((cx.fp as u64).wrapping_add(97324), 64);
						v171 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
						v172 = fla((cx.fp as u64).wrapping_add(99840), 16);
						{ let i = words2(iota(0)); stj_u64(v163, v167, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v163, v169, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v163, v171, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v179 = fla((cx.fp as u64).wrapping_add(44288), 16);
						cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v163, 16);
						cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v163, 64);
						v182 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
						v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v163);
						v185 = i5268f09ca2b738a4(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v163, v179, v184, v93);
						v187 = add_r(splat(v125 as u32), mul_r(splat(4u32 as u32), v185));
						{ let i = words2(v187); stj_u32(v163, v93, |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v193 = (cx.fp as u64).wrapping_add(44800);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				v195 = (cx.fp as u64).wrapping_add(112640);
				core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 216);
				v197 = (((v193 as u64)) as *const u32).read_unaligned();
				v198 = (cx.fp as u64).wrapping_add(51712);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v102, v105);
				core::ptr::copy((v195 as u64) as *const u8, (v198 as u64) as *mut u8, 216);
				v202 = (((v198.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v203 = v197.wrapping_add(v202);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v102, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v102);
				v210 = clt_r(v93, mul_r(splat(v203 as u32), v207));
				v211 = and_r(v102, v210);
				v212 = any(&v211);
				if v212 {
					v214 = (cx.fp as u64).wrapping_add(67584);
					i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105, v127);
					v216 = (cx.fp as u64).wrapping_add(134144);
					core::ptr::copy((v216 as u64) as *const u8, (v214 as u64) as *mut u8, 472);
					v218 = fla((cx.fp as u64).wrapping_add(58624), 280);
					i45db29a17947f994(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v128, splat64(v214 as u64), v127);
					v220 = fla((cx.fp as u64).wrapping_add(124928), 280);
					cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v211, 280);
					v222 = (cx.fp as u64).wrapping_add(82688);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v222 as u64) as *mut u8, 216);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = (cx.fp as u64).wrapping_add(89600);
					i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v105);
					core::ptr::copy((v195 as u64) as *const u8, (v226 as u64) as *mut u8, 216);
					v230 = (((v226.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v231 = v225.wrapping_add(v230);
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v113 as u64); 8], &v211, 64);
					v233 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v235 = lda_u32(add64(v233, splat64(4u64 as u64)), v211);
					v237 = ied0f3171dd67def8(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v211, v218, mul_r(splat(v231 as u32), v235), v93);
					sta_u32(add64(v143, cat_w(add_r(v145, mul_r(splat(4u32 as u32), v237)), R([vdupq_n_u32(0); 2]))), v211, v93);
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

/// `intern_place`, called.
pub(super) unsafe fn i2cf10de048dd8b84(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<2>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					i74ce8092a08f4584(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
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
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `merge_stats_items_n`, called.
pub(super) unsafe fn i2d0957e36079bb7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v60: u32;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b3: {
		v2 = k;
		v9 = (cx.fp as u64).wrapping_add(7424);
		v10 = (cx.fp as u64).wrapping_add(14080);
		i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v12 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		core::ptr::copy((v10 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		v16 = (((v10.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(22784);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v20, v16);
		v23 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		core::ptr::copy((v21 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v26 = (((v18 as u64)) as *const u32).read_unaligned();
		v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v26);
		v28 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v17 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v60 = 0u32;
			break 'b3;
		} else {
			v36 = (cx.fp as u64).wrapping_add(25088);
			i70255fc8397d1b28(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v9, v27);
			v38 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 280);
			v40 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v36 as u64) as *const u8, (v40 as u64) as *mut u8, 280);
			v42 = (cx.fp as u64).wrapping_add(34828);
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			v44 = (cx.fp as u64).wrapping_add(34840);
			v45 = (((v44 as u64)) as *const u32).read_unaligned();
			v46 = v43.wrapping_mul(v45);
			v47 = (cx.fp as u64).wrapping_add(34832);
			v48 = (((v47 as u64)) as *const u32).read_unaligned();
			v49 = (cx.fp as u64).wrapping_add(34844);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v52 = v46.wrapping_add(v48.wrapping_mul(v50));
			v53 = (cx.fp as u64).wrapping_add(34836);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = (cx.fp as u64).wrapping_add(34848);
			v56 = (((v55 as u64)) as *const u32).read_unaligned();
			v58 = v52.wrapping_add(v54.wrapping_mul(v56));
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `choice_const`, called.
pub(super) unsafe fn i2d157e796636d34a(cx: Cx, k: R<2>, a0: u32, a1: i64) {
	let mut v3: R<2>;
	let mut v17: u64;
	v3 = k;
	v17 = (cx.fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `ch_arity`, called.
pub(super) unsafe fn i2d18e2e761fb15a8(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: i64;
	let mut v14: u32;
	let mut v26: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	'b3: {
		v0 = k;
		v12 = 0i64;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v19 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i34559f6e67c6d4d0(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v14, 0u32, a1, 1u32, a2);
			v21 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v24 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v18);
			(v28, v29, v30, v31, v32) = (v0, v24, splat64(v12 as u64), splat64(v12 as u64), splat(0u32 as u32));
			'l4: loop {
				v33 = any(&v28);
				if v33 {
					v36 = cne_r(v29, splat(4294967295u32 as u32));
					v37 = and_r(v28, v36);
					v38 = any(&v37);
					if v38 {
						'b11: {
							v41 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), splat(v14 as u32), v29);
							v42 = fla((cx.fp as u64).wrapping_add(37632), 80);
							ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, splat64(a0 as u64), v41);
							v44 = fla((cx.fp as u64).wrapping_add(49664), 80);
							cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v37, 80);
							v46 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v37, v42, v29, splat(2u32 as u32));
							v47 = bsl_w(v37, v46, v30);
							v48 = eq64(v47, a3);
							v49 = v48;
							v50 = and_r(v37, v49);
							v51 = any(&v50);
							if v51 {
								v54 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), splat(v14 as u32), v29);
								ia3f784d4dff5afbf(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, splat64(a0 as u64), v54);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v57 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v42, v29, splat(3u32 as u32));
								v58 = bsl_w(v50, v57, v31);
								v60 = bsl_r(v50, eq64(v58, a4), v48);
								(v63, v64) = (v60, v58);
								break 'b11;
							} else {
								(v63, v64) = (v48, v31);
								break 'b11;
							}
						}
						v65 = v63;
						v66 = and_r(v37, v65);
						v68 = bsl_r(v66, add_r(v32, splat(1u32 as u32)), v32);
						if v38 {
							v70 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v37, v18);
							(v28, v29, v30, v31, v32) = (v37, v70, v47, v64, v68);
							continue 'l4;
						} else {
							v26 = v68;
							break 'b3;
						}
					} else {
						v26 = v32;
						break 'b3;
					}
				} else {
					v26 = v32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `fx_rounds_own`, called.
pub(super) unsafe fn i2d296af0529f36e3(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: u32;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b3: {
		v1 = k;
		v11 = ic424ff3744e0ca2f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v31 = add_r(add_r(splat(v28 as u32), mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32));
			v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v31), 1);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `wave_source_count_items`'s chunk of every lane.
pub(super) unsafe fn i2d54a9a724f42379(cx: Cx) {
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
	ie4f2b60ac09ca0a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_cmp_at`, called.
pub(super) unsafe fn i2d7e0a36ce51fb93(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v7 = add64(a0, splat64(184u64 as u64));
	v8 = lda_u64(v7, v0);
	v10 = lda_u32(add64(a0, splat64(336u64 as u64)), v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v0);
	v16 = i717d00d65118a691(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe fn i2d9f23d9decfe8ea(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `rr_entry`, called.
pub(super) unsafe fn i2da5e2e57d710262(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i49212045a6877b52(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i37817e6abac0f5a9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

