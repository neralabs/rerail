//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
pub(super) unsafe fn ibd493794951f7f4d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v13: R<2>;
	let mut v46: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v126: R<2>;
	let mut v123: u32;
	let mut v124: bool;
	let mut v117: u32;
	let mut v118: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: u32;
	let mut v139: R<2>;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u64;
	let mut v162: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: u64;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v213: R<4>;
	let mut v214: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v232: u64;
	let mut v236: u64;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v140: R<2>;
	let mut v257: bool;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v277: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<4>;
	let mut v284: R<4>;
	let mut v286: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v297: R<4>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: bool;
	let mut v321: R<4>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v338: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v358: R<2>;
	let mut v375: R<2>;
	let mut v378: R<4>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v395: R<2>;
	let mut v396: R<4>;
	let mut v398: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v414: R<4>;
	let mut v415: R<4>;
	let mut v417: R<4>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v487: bool;
	let mut v425: R<2>;
	let mut v426: R<4>;
	let mut v428: R<2>;
	let mut v429: R<4>;
	let mut v431: R<4>;
	let mut v434: R<4>;
	let mut v435: R<4>;
	let mut v440: R<4>;
	let mut v441: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v448: R<4>;
	let mut v449: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v411: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v489: R<2>;
	let mut v508: R<4>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<4>;
	let mut v535: R<4>;
	let mut v536: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v504: R<2>;
	let mut v490: R<2>;
	let mut v563: bool;
	let mut v547: R<2>;
	let mut v549: R<2>;
	let mut v550: u32;
	let mut v551: R<4>;
	let mut v553: R<2>;
	let mut v554: u32;
	let mut v557: R<2>;
	let mut v558: bool;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: bool;
	let mut v565: R<2>;
	let mut v676: u32;
	let mut v677: u32;
	let mut v678: u32;
	let mut v679: u32;
	let mut v680: R<2>;
	let mut v681: u32;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v566: u64;
	let mut v569: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v592: R<2>;
	let mut v594: R<4>;
	let mut v595: R<2>;
	let mut v600: u64;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v611: R<2>;
	let mut v612: R<4>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v633: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v652: bool;
	let mut v696: R<4>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v711: R<4>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v660: u64;
	let mut v662: R<2>;
	let mut v664: R<4>;
	let mut v665: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v734: R<2>;
	let mut v738: R<2>;
	let mut v740: R<2>;
	let mut v742: R<4>;
	let mut v743: R<2>;
	let mut v673: R<2>;
	v13 = k;
	v46 = 0u32;
	v68 = 0u64;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64).wrapping_add(8704);
	v75 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64).wrapping_add(62976);
	core::ptr::copy((v77 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	core::ptr::copy((v75 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v80 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, a29);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v100 = a29.wrapping_sub(v84);
			v102 = ceq_r(a30, splat(0u32 as u32));
			v103 = and_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v106 = a27.wrapping_add(0u64);
					v111 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v112 = (v100 >= v111);
					if v112 {
						v126 = splat(if v112 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v123 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v124 = (v123 != 0u32);
							if v124 {
								v139 = splat(if v124 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v135 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v137 = bsl_r(v103, splat(if ((v135 != 0u32)) { u32::MAX } else { 0 }), splat(if v124 { u32::MAX } else { 0 }));
								v139 = v137;
								break 'b13;
							}
						}
						v140 = bsl_r(v103, v139, splat(if v112 { u32::MAX } else { 0 }));
						v126 = v140;
						break 'b8;
					}
				}
				v127 = v126;
				v128 = bic_r(v103, v127);
				v130 = (words2(bsl_r(v128, splat(0u32 as u32), splat(1u32 as u32)))[first(&v103) & 7] as u32);
				(((v106 as u64)) as *mut u32).write_unaligned(v130);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v118 = (v117 != 0u32);
		if v118 {
			return ;
		} else {
			v143 = fla((cx.fp as u64).wrapping_add(20992), 168);
			v144 = fla((cx.fp as u64).wrapping_add(26368), 168);
			iaab83d3eb333f8c5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v88, v91);
			v146 = fla((cx.fp as u64).wrapping_add(58880), 168);
			cpyb((cx.fp as u64).wrapping_add(26368), (cx.fp as u64).wrapping_add(58880), &v13, 168);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(26368), &v13, 168);
			v149 = (cx.fp as u64).wrapping_add(31744);
			v151 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v151);
			v153 = (cx.fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v153 as u64) as *mut u8, 0, 16);
			(((v153 as u64)) as *mut u64).write_unaligned(v152);
			v156 = (cx.fp as u64).wrapping_add(46344);
			v158 = (((v152.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v156 as u64)) as *mut u32).write_unaligned(v158);
			v160 = (cx.fp as u64).wrapping_add(47104);
			core::ptr::copy((v153 as u64) as *const u8, (v160 as u64) as *mut u8, 16);
			v162 = (cx.fp as u64).wrapping_add(32256);
			core::ptr::copy((v160 as u64) as *const u8, (v162 as u64) as *mut u8, 16);
			core::ptr::copy((v162 as u64) as *const u8, (v149 as u64) as *mut u8, 16);
			v166 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v167 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v166);
			v169 = (((v88.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v169);
			v171 = fla((cx.fp as u64).wrapping_add(21016), 168);
			v172 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v174 = lda_u32(add64(v172, splat64(332u64 as u64)), v13);
			v177 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v178 = fla((cx.fp as u64).wrapping_add(33792), 24);
			v179 = ld_u64(((cx.fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v180 = sub_r(v174, splat(1u32 as u32));
			v181 = fla((cx.fp as u64).wrapping_add(34560), 24);
			v182 = (((cx.fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 168)) as *const u64).read_unaligned();
			i9cf0d7b4b7a4e42e(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v182, v180);
			v184 = fla((cx.fp as u64).wrapping_add(48640), 24);
			cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(48640), &v13, 24);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(34560), &v13, 24);
			v187 = i66d832fc927040ed(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v178);
			v188 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, splat64(v149 as u64), v178, v187);
			v190 = ceq_r(v188, splat(4294967295u32 as u32));
			v191 = bic_r(v13, v190);
			v192 = bsl_r(v191, splat(0u32 as u32), v174);
			v193 = add_r(v192, splat(2u32 as u32));
			v195 = add_r(v193, mul_r(splat(2u32 as u32), v177));
			v196 = fla((cx.fp as u64).wrapping_add(46080), 16);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v198 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v199 = fla((cx.fp as u64).wrapping_add(46088), 16);
			v200 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v204 = lda_u32(add64(v198, cat_w(add_r(v200, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v206 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v207 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v211 = lda_u32(add64(v206, cat_w(add_r(v207, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v213 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v214 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v218 = lda_u32(add64(v213, cat_w(add_r(v214, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v13, 16);
			v220 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
			v221 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
			v225 = lda_u32(add64(v220, cat_w(add_r(v221, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v13);
			v228 = mul_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v225, splat(1u32 as u32)).0[r], vdupq_n_s32(-2)))), splat(3u32 as u32));
			v232 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v236 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256) = (v13, splat(0u32 as u32), splat(v46 as u32), splat64(v68 as u64), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32), splat(v46 as u32));
			'l14: loop {
				'b19: {
					v257 = any(&v238);
					if v257 {
						v261 = clt_r(v239, v195);
						v262 = and_r(v238, v261);
						v263 = any(&v262);
						if v263 {
							'b24: {
								v266 = (words2(v239)[first(&v262) & 7] as u32);
								v267 = i9130c5b1e86d4d06(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v143, v167, v192, v195, v266, v236, a30, a31, a27);
								v270 = bsl_r(v262, splat(((v267.wrapping_shr(32u64 as u32) as u32)) as u32), v239);
								v273 = clt_r(a30, splat(((v267 as u32)) as u32));
								v274 = and_r(v262, v273);
								v275 = bic_r(v262, v273);
								v277 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v279 = ld_u32(base_on(&v274, 0u64.wrapping_add((v236 as u64))), ix_on(v274, a30), 4);
								v281 = bsl_r(v275, splat(4294967295u32 as u32), bsl_r(v274, v279, v240));
								v282 = fla((cx.fp as u64).wrapping_add(38168), 32);
								{ let i = words2(iota(0)); stj_u8(v262, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38168)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v284 = fla((cx.fp as u64).wrapping_add(38169), 32);
								{ let i = words2(iota(0)); stj_u8(v262, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38169)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v286 = fla((cx.fp as u64).wrapping_add(38172), 32);
								{ let i = words2(iota(0)); stj_u32(v262, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38172)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v289 = cne_r(v281, splat(4294967295u32 as u32));
								v290 = and_r(v262, v289);
								v291 = any(&v290);
								if v291 {
									v294 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v295 = fla((cx.fp as u64).wrapping_add(39168), 32);
									ic9711355b239c8fe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v290, v143, v167, v170, v192, v281);
									v297 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v290, 32);
									cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(39168), &v290, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v302 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v303 = v302;
								v304 = and_r(v262, v303);
								v305 = bic_r(v262, v303);
								v306 = any(&v304);
								if v306 {
									v308 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v309 = i66d832fc927040ed(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v304, v308);
									v310 = bsl_w(v304, v309, v241);
									v313 = v310;
									break 'b27;
								} else {
									v313 = v241;
									break 'b27;
								}
							}
							'b30: {
								v314 = bsl_w(v305, splat64(0u64 as u64), v313);
								v315 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v316 = v315;
								v317 = and_r(v262, v316);
								v318 = bic_r(v262, v316);
								v319 = any(&v317);
								if v319 {
									v321 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v322 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v317, splat64(v149 as u64), v321, v314);
									v323 = bsl_r(v317, v322, v242);
									v326 = v323;
									break 'b30;
								} else {
									v326 = v242;
									break 'b30;
								}
							}
							v327 = bsl_r(v318, splat(4294967295u32 as u32), v326);
							v328 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v329 = v328;
							v330 = and_r(v262, v329);
							v331 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v332 = and_r(v328, v331);
							v333 = ceq_r(v327, splat(4294967295u32 as u32));
							v334 = and_r(v332, v333);
							v335 = mul_r(splat(2u32 as u32), a30);
							v338 = add64(splat64(a28 as u64), mul64(cat_w(v335, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v339 = v334;
							v340 = and_r(v262, v339);
							v341 = bic_r(v262, v339);
							v343 = bsl_r(v341, splat(4294967295u32 as u32), bsl_r(v340, v281, v243));
							{ let i = words2(v335); stj_u32(v262, v343, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v345 = add_r(v335, splat(1u32 as u32));
							v348 = add64(splat64(a28 as u64), mul64(cat_w(v345, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v349 = lo::<2, 4>(v314);
							{ let i = words2(v345); stj_u32(v262, v349, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v353, v354, v355) = (v262, splat(0u32 as u32), splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v356 = any(&v353);
									if v356 {
										v367 = and_r(v334, clt_r(v354, a30));
										v370 = and_r(v367, ceq_r(v355, splat(4294967295u32 as u32)));
										v371 = and_r(v353, v370);
										v372 = any(&v371);
										if v372 {
											'b41: {
												v375 = mul_r(splat(2u32 as u32), v354);
												v378 = add64(splat64(a28 as u64), mul64(cat_w(v375, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v379 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v371, v375), 4);
												v380 = cne_r(v379, splat(4294967295u32 as u32));
												v381 = v380;
												v382 = and_r(v371, v381);
												v383 = add_r(v375, splat(1u32 as u32));
												v387 = ld_u32(base_on(&v382, 0u64.wrapping_add((a28 as u64))), ix_on(v382, v383), 4);
												v389 = and_r(v380, ceq_r(v387, v349));
												v390 = v389;
												v391 = and_r(v371, v390);
												v392 = any(&v391);
												if v392 {
													v395 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v391, v375), 4);
													v396 = fla((cx.fp as u64).wrapping_add(41472), 32);
													ic9711355b239c8fe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v391, v143, v167, v170, v192, v395);
													v398 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v391, 32);
													v400 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v401 = i42065c4288e36049(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v391, v396, v400);
													v402 = bsl_r(v391, v401, v389);
													v405 = v402;
													break 'b41;
												} else {
													v405 = v389;
													break 'b41;
												}
											}
											v406 = v405;
											v407 = and_r(v371, v406);
											v408 = bsl_r(v407, v354, v355);
											if v372 {
												v411 = bsl_r(v371, add_r(v354, splat(1u32 as u32)), v354);
												(v353, v354, v355) = (v371, v411, v408);
												continue 'l31;
											} else {
												v358 = v408;
												break 'b36;
											}
										} else {
											v358 = v355;
											break 'b36;
										}
									} else {
										v358 = v355;
										break 'b36;
									}
								}
								'b43: {
									v360 = and_r(v334, ceq_r(v358, splat(4294967295u32 as u32)));
									v361 = v360;
									v362 = and_r(v262, v361);
									v363 = bic_r(v262, v361);
									v364 = any(&v362);
									if v364 {
										v414 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v415 = fla((cx.fp as u64).wrapping_add(46080), 24);
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 24), at((cx.fp as u64).wrapping_add(38144), iota(0), 32), &v362, 24);
										v417 = fla((cx.fp as u64).wrapping_add(46848), 4);
										v418 = fla((cx.fp as u64).wrapping_add(46088), 24);
										v419 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 24);
										{ let i = words2(iota(0)); stj_u32(v362, v419, |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v484, v485, v486) = (v362, v244, splat(0u32 as u32));
										'l42: loop {
											'b52: {
												v487 = any(&v484);
												if v487 {
													v492 = fla((cx.fp as u64).wrapping_add(47104), 4);
													v493 = i5f0f5db04d6594a0(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v484, v415, v417, v492);
													v494 = bsl_r(v484, v493, v485);
													v495 = cne_r(v493, splat(0u32 as u32));
													v498 = and_r(v495, cne_r(v494, splat(4294967295u32 as u32)));
													v499 = and_r(v484, v498);
													v500 = any(&v499);
													if v500 {
														v504 = bsl_r(v499, add_r(v486, v494), v486);
														(v484, v485, v486) = (v499, v494, v504);
														continue 'l42;
													} else {
														v489 = v494;
														break 'b52;
													}
												} else {
													v489 = v485;
													break 'b52;
												}
											}
											v490 = bsl_r(v362, v486, v245);
											(v423, v424) = (v490, v489);
											break 'b43;
										}
									} else {
										(v423, v424) = (v245, v244);
										break 'b43;
									}
								}
								'b54: {
									v425 = bsl_r(v363, splat(0u32 as u32), v423);
									v426 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v428 = bsl_r(v363, splat(0u32 as u32), bsl_r(v362, splat(1u32 as u32), v246));
									v429 = fla((cx.fp as u64).wrapping_add(41984), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v428, a30, a31, a27);
									v431 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v262, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v262, 8);
									v434 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v435 = fla((cx.fp as u64).wrapping_add(42496), 8);
									i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v425, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v262, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v262, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v440 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v441 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v445 = lda_u32(add64(v440, cat_w(add_r(v441, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v262);
									v446 = bsl_r(v262, v445, v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v448 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v449 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v453 = lda_u32(add64(v448, cat_w(add_r(v449, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v262);
									v454 = bsl_r(v262, v453, v248);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v262, 16);
									v456 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v457 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v461 = lda_u32(add64(v456, cat_w(add_r(v457, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v262);
									v462 = bsl_r(v262, v461, v249);
									v463 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v466 = and_r(v360, clt_r(add_r(v446, v463), v211));
									v467 = v466;
									v468 = and_r(v262, v467);
									v469 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v473 = and_r(v466, cle_r(add_r(add_r(v454, v469), v425), v218));
									v474 = v473;
									v475 = and_r(v262, v474);
									v476 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v480 = and_r(v473, clt_r(add_r(v462, v476), v228));
									v481 = and_r(v262, v480);
									v482 = any(&v481);
									if v482 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
										v508 = fla((cx.fp as u64).wrapping_add(46848), 4);
										{ let i = words2(iota(0)); stj_u32(v481, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v510 = fla((cx.fp as u64).wrapping_add(47104), 4);
										v511 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										{ let i = words2(iota(0)); stj_u32(v481, add_r(v511, splat(88u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v514 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v515 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v519 = and_r(v514, mvn_r(sub_r(v515, splat(1u32 as u32))));
										v520 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v521 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v524 = lda_u32(add64(v520, cat_w(v521, R([vdupq_n_u32(0); 2]))), v481);
										v525 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v530 = bsl_r(v481, add_r(v519, mul_r(v524, v525)), v250);
										v531 = add_r(v530, v454);
										v532 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v533 = add_r(v531, v532);
										v534 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v535 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v536 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words2(iota(0)); stj_u32(v481, v536, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v560, v561, v562) = (v481, v251, v533);
										'l53: loop {
											'b61: {
												v563 = any(&v560);
												if v563 {
													v635 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v636 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v637 = i5f0f5db04d6594a0(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v560, v635, v534, v636);
													v638 = bsl_r(v560, v637, v561);
													v639 = cne_r(v637, splat(0u32 as u32));
													v642 = and_r(v639, cne_r(v638, splat(4294967295u32 as u32)));
													v643 = and_r(v560, v642);
													v644 = any(&v643);
													if v644 {
														(v649, v650, v651) = (v643, splat(0u32 as u32), v562);
														'l63: loop {
															v652 = any(&v649);
															if v652 {
																v655 = clt_r(v650, v638);
																v656 = and_r(v649, v655);
																v657 = any(&v656);
																if v657 {
																	v660 = (((v149 as u64)) as *const u64).read_unaligned();
																	v662 = bsl_r(v656, add_r(v651, splat(1u32 as u32)), v651);
																	v664 = add64(splat64(v660 as u64), cat_w(v651, R([vdupq_n_u32(0); 2])));
																	v665 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	{ let i = words2(v651); stj_u8(v656, and_r(R(core::array::from_fn(|r| vshlq_u32(v665.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v650).0[r], vdupq_n_u32(31))))))), splat(0xff)), |j| ((0u64.wrapping_add((v660 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v657 {
																		v673 = bsl_r(v656, add_r(v650, splat(1u32 as u32)), v650);
																		(v649, v650, v651) = (v656, v673, v662);
																		continue 'l63;
																	} else {
																		(v560, v561, v562) = (v643, v638, v662);
																		continue 'l53;
																	}
																} else {
																	(v560, v561, v562) = (v643, v638, v651);
																	continue 'l53;
																}
															} else {
																(v560, v561, v562) = (v643, v638, v651);
																continue 'l53;
															}
														}
													} else {
														v565 = v638;
														break 'b61;
													}
												} else {
													v565 = v561;
													break 'b61;
												}
											}
											v566 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
											{ let i = words2(iota(0)); stj_u32(v481, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v569 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v481, add_r(v569, splat(64u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v572 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v573 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v577 = and_r(v572, mvn_r(sub_r(v573, splat(1u32 as u32))));
											v578 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v579 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v582 = lda_u32(add64(v578, cat_w(v579, R([vdupq_n_u32(0); 2]))), v481);
											v583 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v588 = bsl_r(v481, add_r(v577, mul_r(v582, v583)), v252);
											v589 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v592 = add_r(v588, mul_r(splat(8u32 as u32), add_r(v446, v589)));
											v594 = add64(splat64(v566 as u64), cat_w(v592, R([vdupq_n_u32(0); 2])));
											v595 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v592); stj_u64(v481, cat_w(add_r(add_r(v454, v595), v425), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v566 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v600 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v481, 16);
											{ let i = words2(iota(0)); stj_u32(v481, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v603 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v481, add_r(v603, splat(72u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v606 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v607 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v611 = and_r(v606, mvn_r(sub_r(v607, splat(1u32 as u32))));
											v612 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v613 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v616 = lda_u32(add64(v612, cat_w(v613, R([vdupq_n_u32(0); 2]))), v481);
											v617 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v622 = bsl_r(v481, add_r(v611, mul_r(v616, v617)), v253);
											v623 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v626 = add_r(v622, mul_r(splat(8u32 as u32), add_r(v446, v623)));
											{ let i = words2(v626); stj_u64(v481, v314, |j| ((0u64.wrapping_add((v600 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v630 = add_r(v204, v446);
											v631 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v633 = bsl_r(v481, add_r(v630, v631), splat(4294967295u32 as u32));
											(v540, v541, v542, v543, v544) = (v633, v565, v530, v588, v622);
											break 'b54;
										}
									} else {
										(v540, v541, v542, v543, v544) = (splat(4294967295u32 as u32), v251, v250, v252, v253);
										break 'b54;
									}
								}
								'b62: {
									{ let i = words2(a30); stj_u32(v262, v540, |j| ((0u64.wrapping_add((v232 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v547 = bic_r(v262, v480);
									v549 = bsl_r(v547, splat(0u32 as u32), bsl_r(v481, splat(1u32 as u32), v254));
									v550 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v549, a30, a31, a27);
									v551 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v553 = bsl_r(v547, splat(0u32 as u32), bsl_r(v481, v425, v255));
									v554 = iffae92f742332523(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v262, v553, a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v262, splat(v554 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v557 = and_r(v262, v102);
									v558 = any(&v557);
									if v558 {
										v676 = (words2(v204)[first(&v557) & 7] as u32);
										v677 = (words2(v446)[first(&v557) & 7] as u32);
										v678 = (words2(v462)[first(&v557) & 7] as u32);
										v679 = (words2(v454)[first(&v557) & 7] as u32);
										v680 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v681 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v557) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v557, v149, v676, v677, v550, v678, v679, v681);
										break 'b62;
									} else {
										break 'b62;
									}
								}
								'b70: {
									v686 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v687 = v686;
									v688 = and_r(v262, v687);
									v689 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
									v692 = and_r(v686, cne_r(v689, splat(4294967295u32 as u32)));
									v693 = and_r(v262, v692);
									v694 = any(&v693);
									if v694 {
										'b73: {
											v696 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words2(iota(0)); stj_u32(v693, v327, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v698 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
											v701 = and_r(ceq_r(v698, R([vdupq_n_u32(0); 2])), v333);
											v702 = and_r(v693, v701);
											v703 = bic_r(v693, v701);
											v704 = any(&v702);
											if v704 {
												v711 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v712 = i18beaed0f1209355(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v702, splat64(v149 as u64), v711, v314);
												v713 = cne_r(v712, splat(4294967295u32 as u32));
												v714 = v713;
												v715 = and_r(v702, v714);
												v716 = add_r(v204, v446);
												v717 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v721 = and_r(v713, clt_r(v712, add_r(v716, v717)));
												v722 = and_r(v702, v721);
												v723 = bic_r(v702, v721);
												v725 = bsl_r(v723, splat(0u32 as u32), bsl_r(v722, v712, v256));
												{ let i = words2(iota(0)); stj_u32(v702, v725, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												(v729, v730) = (v712, v725);
												break 'b73;
											} else {
												(v729, v730) = (v541, v256);
												break 'b73;
											}
										}
										v731 = and_r(v703, v361);
										v732 = bic_r(v703, v361);
										{ let i = words2(iota(0)); stj_u32(v731, v540, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v734 = and_r(v732, v339);
										v738 = ld_u32(base_on(&v734, 0u64.wrapping_add((v232 as u64))), ix_on(v734, v358), 4);
										{ let i = words2(iota(0)); stj_u32(v734, v738, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v740 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
										v742 = add64(splat64(v167 as u64), cat_w(v740, R([vdupq_n_u32(0); 2])));
										v743 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v740); stj_u32(v693, v743, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v707, v708) = (v729, v730);
										break 'b70;
									} else {
										(v707, v708) = (v541, v256);
										break 'b70;
									}
								}
								(v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256) = (v262, v270, v281, v314, v327, v343, v424, v425, v428, v446, v454, v462, v542, v707, v543, v544, v549, v553, v708);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v104 {
					v746 = v99.wrapping_add(380u64);
					v747 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v103) as u64 * 168)) as *const u32).read_unaligned();
					(((v746 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v747)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `text_ascii`, called.
pub(super) unsafe fn ibd56e14355c61bad(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v47: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v47 = bsl_r(v42, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v42, v47, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `k0_start`, called.
pub(super) unsafe fn ibd61c29152bd4256(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
			v31 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `text_unicode`, called.
pub(super) unsafe fn ibd6e9049e475b137(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							} else {
								break 'b14;
							}
						}
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i563a8c3082c7adc0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i3f551b98b15802bc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 2]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 2]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i563a8c3082c7adc0(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i3f551b98b15802bc(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = iae23d0ef2ee058ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `clif_f16_side`, called.
pub(super) unsafe fn ibd7b9972560941d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v25: u32;
	let mut v31: u32;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v49: u32;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v101: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v106: u32;
	let mut v110: u32;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	let mut v180: R<2>;
	let mut v183: u64;
	let mut v190: u64;
	let mut v188: u64;
	'b3: {
		v5 = k;
		v13 = 0u32;
		v15 = 0u64;
		v25 = 4u32.wrapping_mul(a3);
		v31 = (((a1.wrapping_add((((44u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = (((a1.wrapping_add((((60u32.wrapping_add(v25).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v39 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v40 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, v39, 4u32);
		v41 = lo::<2, 4>(v40);
		v43 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v37, add_r(v39, splat(4u32 as u32)), 4u32);
		v44 = lo::<2, 4>(v43);
		v49 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v52 = sub_r(splat(v49.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v39);
		v54 = clt_r(splat(4u32 as u32), v52);
		v55 = bic_r(v5, v54);
		v56 = bsl_r(v55, v52, splat(4u32 as u32));
		v58 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v60 = ceq_r(v58, splat(0u32 as u32));
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v66 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v58, splat(1u32 as u32))));
			v68 = clt_r(v66, v44);
			v69 = bic_r(v61, v68);
			v71 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v61, a0, v31, bsl_r(v69, v44, v66), 2u32);
			v73 = bsl_r(v61, (lo::<2, 4>(v71)), splat(0u32 as u32));
			v76 = v73;
			break 'b3;
		} else {
			v76 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v78 = add_r(v41, mul_r(splat(2u32 as u32), v58));
	v80 = clt_r(v78, v44);
	v81 = bic_r(v5, v80);
	v83 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v81, v44, v78), 2u32);
	v84 = lo::<2, 4>(v83);
	v86 = add_r(v41, mul_r(splat(2u32 as u32), v56));
	v89 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v91, v92, v93, v94, v95, v96, v97, v98) = (v5, v76, splat(v13 as u32), splat(v13 as u32), splat64(v15 as u64), splat64(v15 as u64), splat(v13 as u32), v76);
	'l4: loop {
		'b9: {
			v99 = any(&v91);
			if v99 {
				v131 = clt_r(v92, v84);
				v132 = and_r(v91, v131);
				v133 = any(&v132);
				if v133 {
					v136 = add_r(v86, v92);
					v138 = clt_r(v136, v44);
					v139 = and_r(v132, v138);
					v140 = bic_r(v132, v138);
					v142 = bsl_r(v140, v44, bsl_r(v139, v136, v93));
					v143 = bsl_r(v132, v142, v94);
					v144 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v132, a0, v31, v143, 8u32);
					v145 = bsl_w(v132, v144, v95);
					v146 = orr_r(v145, splat64(9259542123273814144u64 as u64));
					v149 = sub64(v146, and_r(v89, splat64(((!9259542123273814144u64)) as u64)));
					v151 = and_r(mvn_r(v145), v89);
					v153 = mvn_r(eor_r(v145, v89));
					v157 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v151, and_r(v153, mvn_r(v149))));
					v158 = sub_r(v84, v92);
					v160 = cge_r(v158, splat(8u32 as u32));
					v161 = and_r(v132, v160);
					v162 = bic_r(v132, v160);
					v163 = bsl_w(v161, v157, v96);
					v169 = bsl_w(v162, and_r(v157, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v158), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v163);
					v171 = v169;
					v172 = { let w0 = l64(v171); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v174 = bsl_r(v132, (lo::<2, 4>(v172)), v97);
					v176 = bsl_r(v132, add_r(v98, v174), v98);
					if v133 {
						v180 = bsl_r(v132, add_r(v92, splat(8u32 as u32)), v92);
						(v91, v92, v93, v94, v95, v96, v97, v98) = (v132, v180, v142, v143, v145, v169, v174, v176);
						continue 'l4;
					} else {
						v101 = v176;
						break 'b9;
					}
				} else {
					v101 = v98;
					break 'b9;
				}
			} else {
				v101 = v98;
				break 'b9;
			}
		}
		'b14: {
			v106 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = (v106.wrapping_shr(((v25.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v113 = add_r(v41, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v115 = clt_r(v113, v44);
			v116 = bic_r(v5, v115);
			v118 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v116, v44, v113), 2u32);
			v120 = add_r(v86, (lo::<2, 4>(v118)));
			v122 = add_r(v120, mul_r(v101, splat(v110 as u32)));
			v124 = clt_r(v122, v44);
			v125 = bic_r(v5, v124);
			v127 = ib52e7911f7a7e42a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v31, bsl_r(v125, v44, v122), 8u32);
			if ((v110 >= 8u32)) {
				v183 = (!0u64);
				v190 = v183;
				break 'b14;
			} else {
				v188 = 1u64.wrapping_shl(((v110.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v190 = v188;
				break 'b14;
			}
		}
		return and_r(v127, splat64(v190 as u64));
	}
}

/// `wave_semi_write`'s chunk of every lane.
pub(super) unsafe fn ibe3b75f8a96d203d(cx: Cx) {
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
	i1ddfcdacaf948050(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_find`, called.
pub(super) unsafe fn ibe7e492cbd54537c(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v69: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = ib0eac98b12e0fc14(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i0a72cb8b1571c115(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v69 = bsl_r(v64, and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32)), v39);
					if v65 {
						(v38, v39, v40, v41) = (v64, v69, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `drop_parts_header_items`'s chunk of every lane.
pub(super) unsafe fn ibebd9df65db29434(cx: Cx) {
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
	ie34d624080832408(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_part`, called.
pub(super) unsafe fn ibee702af21e5a283(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v31: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	'b4: {
		v1 = k;
		v8 = 0i64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v19 = lda_u32(add64(v17, splat64(8u64 as u64)), v1);
			v20 = lda_u64(v16, v1);
			v21 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v20);
			(v27, v28, v29, v30) = (v1, v19, v21, splat64(v8 as u64));
			'l3: loop {
				'b9: {
					v31 = any(&v27);
					if v31 {
						v39 = clt_r(v28, v29);
						v40 = and_r(v27, v39);
						v41 = any(&v40);
						if v41 {
							v45 = R(core::array::from_fn(|r| vshlq_u32(add_r(v28, v29).0[r], vdupq_n_s32(-1))));
							v46 = lda_u64(v16, v40);
							v47 = idae6ae3260372046(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v40, v46, 0u32, v45, splat(0u32 as u32), 0u64);
							v49 = bsl_w(v40, v47, v30);
							v51 = lt64s(v49, a1);
							v52 = and_r(v40, v51);
							v53 = bic_r(v40, v51);
							v55 = bsl_r(v52, add_r(v45, splat(1u32 as u32)), v28);
							v56 = bsl_r(v53, v45, v29);
							(v27, v28, v29, v30) = (v40, v55, v56, v49);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v33 = clt_r(v28, v21);
					v34 = v33;
					v35 = and_r(v1, v34);
					v36 = any(&v35);
					if v36 {
						v59 = lda_u64(v16, v35);
						v60 = idae6ae3260372046(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v35, v59, 0u32, v28, splat(0u32 as u32), 0u64);
						v63 = bsl_r(v35, eq64(v60, a1), v33);
						v66 = v63;
						break 'b12;
					} else {
						v66 = v33;
						break 'b12;
					}
				}
				v67 = v66;
				v68 = bic_r(v1, v67);
				v69 = bsl_r(v68, splat(4294967295u32 as u32), v28);
				v25 = v69;
				break 'b4;
			}
		} else {
			v23 = ib849bd497736d90f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `shape_ix_key`, called.
pub(super) unsafe fn ibef3bcf4adabb2c5(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v29: u32;
	let mut v31: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<4>;
	let mut v50: R<2>;
	let mut v56: R<2>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0) & 7] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 2]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i0143bb682166a169(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `clif_f16_width`, called.
#[inline]
pub(super) unsafe fn ibf19862febecc379(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `clif_f17_start_stated`, called.
pub(super) unsafe fn ibf3aaa8a625aee36(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	v1 = k;
	v10 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<2, 4>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<2, 4>(v10);
	v14 = ibffddd52e206e1a2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<2, 4>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i8e0b99c79f823712(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, a0, a1, a2, v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `runs_claim`, called.
pub(super) unsafe fn ibf68183e601ebeb9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	'b3: {
		v3 = k;
		v6 = 0u32;
		v7 = R([vdupq_n_u32(0); 2]);
		v10 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v12 = { let b = bits(&v3); let x = (a1 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((a0.wrapping_add(336u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
		v13 = add_r(v12, splat(a1 as u32));
		v15 = cgt_r(v13, splat(v10 as u32));
		v16 = and_r(v3, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(340u64);
			v21 = cgt_r(v12, splat(v10 as u32));
			v22 = bic_r(v16, v21);
			{ let a = [(v19 as u64); 8]; let xs = words2(sub_r(v13, bsl_r(v22, splat(v10 as u32), v12))); let ys = [0; 8]; let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			(v28, v29) = (v16, 4294967295u32);
			break 'b3;
		} else {
			(v28, v29) = (v7, v6);
			break 'b3;
		}
	}
	v30 = bic_r(v3, v28);
	return bsl_r(v30, v12, splat(v29 as u32));
}

/// `member_kill`, called.
pub(super) unsafe fn ibf7e9649c6ebabcc(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v117: bool;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v119: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v19 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 2]));
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add64(a1, splat64(16u64 as u64));
			v26 = lda_u64(v25, v22);
			v27 = lda_u64(v25, v22);
			v29 = lda_u32(add64(v27, splat64(8u64 as u64)), v22);
			v31 = idae6ae3260372046(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v22, v26, 0u32, add_r(v29, a2), splat(1u32 as u32), 0u64);
			v33 = lo::<2, 4>(v31);
			(v36, v37) = (v22, v33);
			break 'b3;
		} else {
			(v36, v37) = (v8, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v3, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u64(a1, v38);
				v42 = i4aaca7a011ea7b06(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v38, v41, a2);
				v43 = ceq_r(v42, R([vdupq_n_u32(0); 2]));
				v44 = v43;
				v45 = bic_r(v38, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u64(a1, v45);
					v52 = ic8c40edbe40d4550(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v45, v51, a2);
					v54 = bsl_r(v45, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v43);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v43;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v38, v58);
			v60 = bsl_r(v59, splat(4294967295u32 as u32), v37);
			v61 = orr_r(v36, v59);
			v62 = bic_r(v38, v61);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = fla((cx.fp as u64).wrapping_add(8448), 352);
					v67 = lda_u32(add64(a1, splat64(52u64 as u64)), v62);
					v68 = lda_u64(a1, v62);
					v69 = add64(a1, splat64(56u64 as u64));
					v70 = lda_u32(v69, v62);
					v71 = fla((cx.fp as u64).wrapping_add(19712), 352);
					v72 = (l64(a0)[first(&v62) & 7] as u64);
					v74 = eq64(a0, splat64(v72 as u64));
					v75 = bic_r(v62, v74);
					v76 = (l64(v68)[first(&v62) & 7] as u64);
					v78 = eq64(v68, splat64(v76 as u64));
					v79 = bic_r(v62, v78);
					v80 = orr_r(v75, v79);
					v81 = any(&v80);
					if v81 {
						i4a393253b93d0fb8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, a0, v67, v68, a2, v70);
						v85 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					} else {
						i90a5735ba76d3605(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v72, v67, v76, a2, v70);
						v89 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v62, 352);
				v93 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v65);
				(v95, v96, v97, v98) = (v62, v93, v61, v60);
				'l15: loop {
					'b20: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								(v114, v115, v116) = (v108, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v117 = any(&v114);
										if v117 {
											v128 = lda_u32(v69, v114);
											v131 = and_r(clt_r(v115, v128), v116);
											v132 = and_r(v114, v131);
											v133 = any(&v132);
											if v133 {
												v137 = i5d3788c1a24e4bae(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, add64(v65, splat64(184u64 as u64)), v96, v115);
												v138 = lda_u64(a1, v132);
												v139 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, v138, a2, v115);
												v141 = bsl_r(v132, eq64(v137, v139), v116);
												v142 = bic_r(v132, v97);
												v143 = any(&v142);
												if v143 {
													v147 = bsl_r(v142, add_r(v115, splat(1u32 as u32)), v115);
													(v114, v115, v116) = (v142, v147, v141);
													continue 'l21;
												} else {
													v119 = v141;
													break 'b26;
												}
											} else {
												v119 = v116;
												break 'b26;
											}
										} else {
											v119 = v116;
											break 'b26;
										}
									}
									v120 = bic_r(v108, v97);
									v121 = v119;
									v122 = and_r(v120, v121);
									v123 = bsl_r(v122, v96, v98);
									v124 = orr_r(v97, v122);
									v125 = bic_r(v108, v124);
									v126 = any(&v125);
									if v126 {
										v150 = i6ed08076c63edbfe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v65);
										v151 = bsl_r(v125, v150, v96);
										(v95, v96, v97, v98) = (v125, v151, v124, v123);
										continue 'l15;
									} else {
										(v101, v102) = (v124, v123);
										break 'b20;
									}
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b20;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b20;
						}
					}
					v103 = bic_r(v62, v101);
					v104 = bsl_r(v103, splat(4294967295u32 as u32), v102);
					v49 = v104;
					break 'b8;
				}
			} else {
				v49 = v60;
				break 'b8;
			}
		} else {
			v49 = v37;
			break 'b8;
		}
	}
	return v49;
}

/// `drop_parts_clear`'s chunk of every lane.
pub(super) unsafe fn ibfd21c95f07071c3(cx: Cx) {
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
	if736169dea8a88a5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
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

/// `rr_leaf`, called.
pub(super) unsafe fn ic00e4a6c85e72384(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i1a3d3de76bc6e19e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v17 = ceq_r(cne_r(and_r(v14, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v18 = v17;
			v19 = and_r(v0, v18);
			v20 = any(&v19);
			if v20 {
				v26 = add64(a0, splat64(8u64 as u64));
				v27 = lda_u64(v26, v19);
				v28 = add64(a0, splat64(32u64 as u64));
				v29 = lda_u64(v26, v19);
				v30 = i76b644adc9187796(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v19, v27, v28, v29, a1);
				v32 = bsl_r(v19, ceq_r(v30, splat(4294967295u32 as u32)), v17);
				v24 = v32;
				break 'b5;
			} else {
				v24 = v17;
				break 'b5;
			}
		} else {
			v22 = ib4c55dd9212364b4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `k0_walk`, called.
pub(super) unsafe fn ic044aec88702b6db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v172: i64;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v277: i64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v288: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v316: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v376: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v350: i64;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v389: i64;
	let mut v390: R<4>;
	let mut v391: i64;
	let mut v393: i64;
	let mut v394: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v435: i64;
	let mut v436: R<4>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v453: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = i62817cf10fd003df(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = ie35d837f9a0594a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i67978d4a5b196dad(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								v111 = bsl_r(v106, v110, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v111, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v115 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v116 = orr_r(v54, v80);
						(v119, v120) = (v116, v115);
						break 'b17;
					} else {
						(v119, v120) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v121 = bic_r(v77, v119);
				v122 = any(&v121);
				if v122 {
					'b22: {
						v124 = iba3c6160e28f8b55(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v121, a0, v76, 29u32);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v121, v126);
						v128 = any(&v127);
						if v128 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(v76)[last(&v127)] as u32));
							v132 = bsl_r(v127, splat(6u32 as u32), v120);
							v133 = orr_r(v119, v127);
							(v136, v137) = (v133, v132);
							break 'b22;
						} else {
							(v136, v137) = (v119, v120);
							break 'b22;
						}
					}
					v138 = bic_r(v121, v136);
					v139 = any(&v138);
					if v139 {
						'b27: {
							v141 = iff7c1b70f643a0b1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v138, a0, a2, 28u32);
							v143 = cne_r(v141, splat(4294967295u32 as u32));
							v144 = and_r(v138, v143);
							v145 = any(&v144);
							if v145 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v149 = bsl_r(v144, splat(7u32 as u32), v137);
								v150 = orr_r(v136, v144);
								(v153, v154) = (v150, v149);
								break 'b27;
							} else {
								(v153, v154) = (v136, v137);
								break 'b27;
							}
						}
						v155 = bic_r(v138, v153);
						v156 = any(&v155);
						if v156 {
							v158 = (cx.fp as u64).wrapping_add(1792);
							v159 = ic19427c89b654619(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v155, a0, v76, v158, a3);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v155, v161);
							v163 = bsl_r(v162, v159, v154);
							v164 = orr_r(v153, v162);
							v165 = bic_r(v155, v164);
							v166 = any(&v165);
							if v166 {
								'b34: {
									v169 = a0.wrapping_add(168u64);
									v170 = (((v169 as u64)) as *const i64).read_unaligned();
									v171 = (a2 as i64);
									v172 = (((v158 as u64)) as *const i64).read_unaligned();
									i85dc4cf0dfd209ca(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a1, 0u32, splat64(v170 as u64), splat64(v171 as u64), splat64(v172 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v174 = iba3c6160e28f8b55(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a0, v76, 30u32);
									v176 = cne_r(v174, splat(4294967295u32 as u32));
									v177 = and_r(v165, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i1bd4ad0caddfe213(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v177, a0, a1, a2, (-1i64 as i32), v174, a3);
										v183 = cne_r(v181, splat(4294967295u32 as u32));
										v184 = and_r(v177, v183);
										v185 = bsl_r(v184, v181, v163);
										v186 = orr_r(v164, v184);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v164, v163);
										break 'b34;
									}
								}
								v191 = bic_r(v165, v189);
								v192 = any(&v191);
								if v192 {
									v194 = iff7c1b70f643a0b1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, a2, 27u32);
									v196 = ceq_r(v194, splat(4294967295u32 as u32));
									v197 = and_r(v191, v196);
									v198 = bsl_r(v197, splat(4294967295u32 as u32), v190);
									v199 = orr_r(v189, v197);
									v200 = bic_r(v191, v199);
									v201 = any(&v200);
									if v201 {
										'b41: {
											v204 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v194);
											v207 = cne_r(and_r(v204, splat(65535u32 as u32)), splat(23u32 as u32));
											v208 = and_r(v200, v207);
											v209 = any(&v208);
											if v209 {
												(((a3 as u64)) as *mut u32).write_unaligned((words2(v194)[last(&v208)] as u32));
												v213 = bsl_r(v208, splat(8u32 as u32), v198);
												v214 = orr_r(v199, v208);
												(v217, v218) = (v214, v213);
												break 'b41;
											} else {
												(v217, v218) = (v199, v198);
												break 'b41;
											}
										}
										v219 = bic_r(v200, v217);
										v220 = any(&v219);
										if v220 {
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = (((v58 as u64)) as *const u64).read_unaligned();
											v224 = ie35d837f9a0594a5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v219, v222, v60, v223, v194);
											(v227, v228, v229, v230, v231, v232, v233, v234) = (v219, v224, v217, splat(v8 as u32), splat((0i64 as i32) as u32), v218, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v235 = any(&v227);
													if v235 {
														v243 = cne_r(v228, splat(4294967295u32 as u32));
														v244 = and_r(v227, v243);
														v245 = any(&v244);
														if v245 {
															'b54: {
																v248 = i46a10c930b8b4caa(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v244, a0, v228);
																v250 = ceq_r(v248, R([vdupq_n_u32(0); 2]));
																v251 = and_r(v244, v250);
																v252 = bic_r(v244, v251);
																v253 = bic_r(v252, v229);
																v254 = any(&v253);
																if v254 {
																	'b55: {
																		v257 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v253, a0, v228);
																		v259 = bsl_r(v253, and_r(v257, splat(65535u32 as u32)), v230);
																		v261 = ceq_r(v259, splat(25u32 as u32));
																		v262 = and_r(v253, v261);
																		v263 = bic_r(v253, v261);
																		v264 = any(&v262);
																		if v264 {
																			v277 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v278 = i736ebc3fef22eb3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, a0, a1, a2, v231, v277, v228, a3);
																			v280 = cne_r(v278, splat(4294967295u32 as u32));
																			v281 = and_r(v262, v280);
																			v282 = bsl_r(v281, v278, v232);
																			v283 = orr_r(v229, v281);
																			(v286, v287) = (v282, v283);
																			break 'b55;
																		} else {
																			(v286, v287) = (v232, v229);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v288 = any(&v263);
																		if v288 {
																			'b65: {
																				v291 = ceq_r(v259, splat(26u32 as u32));
																				v292 = and_r(v263, v291);
																				v293 = bic_r(v263, v291);
																				v294 = any(&v292);
																				if v294 {
																					'b66: {
																						v306 = iba3c6160e28f8b55(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v292, a0, v228, 33u32);
																						v308 = ceq_r(v306, splat(4294967295u32 as u32));
																						v309 = and_r(v292, v308);
																						v310 = any(&v309);
																						if v310 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v309)] as u32));
																							v319 = bsl_r(v309, splat(9u32 as u32), v286);
																							v320 = orr_r(v287, v309);
																							(v323, v324) = (v320, v319);
																							break 'b66;
																						} else {
																							(v323, v324) = (v287, v286);
																							break 'b66;
																						}
																					}
																					v325 = bic_r(v292, v251);
																					v326 = bic_r(v325, v323);
																					v327 = any(&v326);
																					if v327 {
																						'b78: {
																							v329 = ie23783c6063d4e2a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v326, a0, v306);
																							v331 = bsl_r(v326, and_r(v329, splat(65535u32 as u32)), v233);
																							v333 = cne_r(v331, splat(25u32 as u32));
																							v334 = and_r(v326, v333);
																							v335 = any(&v334);
																							if v335 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v306)[last(&v334)] as u32));
																								v339 = bsl_r(v334, splat(10u32 as u32), v324);
																								v340 = orr_r(v323, v334);
																								(v343, v344) = (v340, v339);
																								break 'b78;
																							} else {
																								(v343, v344) = (v323, v324);
																								break 'b78;
																							}
																						}
																						v345 = bic_r(v326, v251);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							v350 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v351 = i736ebc3fef22eb3e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v346, a0, a1, a2, v231, v350, v306, a3);
																							v353 = cne_r(v351, splat(4294967295u32 as u32));
																							v354 = and_r(v346, v353);
																							v355 = bsl_r(v354, v351, v344);
																							v356 = orr_r(v343, v354);
																							(v313, v314, v315) = (v355, v356, v331);
																							break 'b65;
																						} else {
																							(v313, v314, v315) = (v344, v343, v331);
																							break 'b65;
																						}
																					} else {
																						(v313, v314, v315) = (v324, v323, v233);
																						break 'b65;
																					}
																				} else {
																					(v313, v314, v315) = (v286, v287, v233);
																					break 'b65;
																				}
																			}
																			v316 = any(&v293);
																			if v316 {
																				'b77: {
																					v360 = ceq_r(v259, splat(27u32 as u32));
																					v361 = and_r(v293, v360);
																					v362 = bic_r(v293, v360);
																					v363 = any(&v361);
																					if v363 {
																						'b79: {
																							v366 = iba3c6160e28f8b55(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v361, a0, v228, 35u32);
																							v368 = ceq_r(v366, splat(4294967295u32 as u32));
																							v369 = and_r(v361, v368);
																							v370 = any(&v369);
																							if v370 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v369)] as u32));
																								v379 = bsl_r(v369, splat(11u32 as u32), v313);
																								v380 = orr_r(v314, v369);
																								(v383, v384) = (v380, v379);
																								break 'b79;
																							} else {
																								(v383, v384) = (v314, v313);
																								break 'b79;
																							}
																						}
																						v385 = bic_r(v361, v251);
																						v386 = bic_r(v385, v383);
																						v387 = any(&v386);
																						if v387 {
																							v389 = (((v169 as u64)) as *const i64).read_unaligned();
																							v390 = sx64(v231);
																							v391 = ((-1i64 as i32) as i64);
																							v393 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v394 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a0, v366);
																							i0dd70d0af6e1922b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a1, 1u32, v389, v171, v390, v391, v393, v394);
																							(v398, v399, v400, v401, v402) = (v386, splat(0u32 as u32), v234, v384, v383);
																							'l86: loop {
																								v403 = any(&v398);
																								if v403 {
																									v406 = clt_r(v399, splat(2u32 as u32));
																									v407 = and_r(v398, v406);
																									v408 = any(&v407);
																									if v408 {
																										'b93: {
																											v412 = ceq_r(v399, splat(0u32 as u32));
																											v413 = and_r(v407, v412);
																											v414 = bic_r(v407, v412);
																											v416 = bsl_r(v414, splat(36u32 as u32), bsl_r(v413, splat(34u32 as u32), v400));
																											v417 = (words2(v416)[first(&v407) & 7] as u32);
																											v418 = iba3c6160e28f8b55(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v228, v417);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v407, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v421)] as u32));
																												v426 = bsl_r(v421, splat(12u32 as u32), v401);
																												v427 = orr_r(v402, v421);
																												(v430, v431) = (v427, v426);
																												break 'b93;
																											} else {
																												(v430, v431) = (v402, v401);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v432 = bic_r(v407, v430);
																											v433 = any(&v432);
																											if v433 {
																												v435 = (((v169 as u64)) as *const i64).read_unaligned();
																												v436 = cat_w(v399, R([vdupq_n_u32(0); 2]));
																												ia034a178f342e104(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a1, 2u32, v435, v171, v390, v391, v436, cat_w(v418, R([vdupq_n_u32(0); 2])));
																												v439 = i888b14247eddf2e7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a0, a1, v418, a3);
																												v441 = cne_r(v439, splat(4294967295u32 as u32));
																												v442 = and_r(v432, v441);
																												v443 = bsl_r(v442, v439, v431);
																												v444 = orr_r(v430, v442);
																												(v447, v448) = (v444, v443);
																												break 'b96;
																											} else {
																												(v447, v448) = (v430, v431);
																												break 'b96;
																											}
																										}
																										v449 = bic_r(v407, v447);
																										v450 = any(&v449);
																										if v450 {
																											v453 = bsl_r(v449, add_r(v399, splat(1u32 as u32)), v399);
																											(v398, v399, v400, v401, v402) = (v449, v453, v416, v448, v447);
																											continue 'l86;
																										} else {
																											(v373, v374, v375) = (v448, v447, v416);
																											break 'b77;
																										}
																									} else {
																										(v373, v374, v375) = (v401, v402, v400);
																										break 'b77;
																									}
																								} else {
																									(v373, v374, v375) = (v401, v402, v400);
																									break 'b77;
																								}
																							}
																						} else {
																							(v373, v374, v375) = (v384, v383, v234);
																							break 'b77;
																						}
																					} else {
																						(v373, v374, v375) = (v313, v314, v234);
																						break 'b77;
																					}
																				}
																				v376 = any(&v362);
																				if v376 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v362)] as u32));
																					v457 = bsl_r(v362, splat(13u32 as u32), v373);
																					v458 = orr_r(v374, v362);
																					(v297, v298, v299, v300) = (v458, v457, v315, v375);
																					break 'b62;
																				} else {
																					(v297, v298, v299, v300) = (v374, v373, v315, v375);
																					break 'b62;
																				}
																			} else {
																				(v297, v298, v299, v300) = (v314, v313, v315, v234);
																				break 'b62;
																			}
																		} else {
																			(v297, v298, v299, v300) = (v287, v286, v233, v234);
																			break 'b62;
																		}
																	}
																	v301 = bic_r(v253, v251);
																	v302 = bic_r(v301, v297);
																	v304 = bsl_r(v302, add_r(v231, splat((1i64 as i32) as u32)), v231);
																	(v267, v268, v269, v270, v271, v272) = (v297, v259, v304, v298, v299, v300);
																	break 'b54;
																} else {
																	(v267, v268, v269, v270, v271, v272) = (v229, v230, v231, v232, v233, v234);
																	break 'b54;
																}
															}
															v273 = bic_r(v244, v267);
															v274 = any(&v273);
															if v274 {
																v461 = ic836d9b9601ff74c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v194, v228);
																v462 = bsl_r(v273, v461, v228);
																(v227, v228, v229, v230, v231, v232, v233, v234) = (v273, v462, v267, v268, v269, v270, v271, v272);
																continue 'l44;
															} else {
																(v237, v238) = (v267, v270);
																break 'b49;
															}
														} else {
															(v237, v238) = (v229, v232);
															break 'b49;
														}
													} else {
														(v237, v238) = (v229, v232);
														break 'b49;
													}
												}
												v239 = bic_r(v219, v237);
												v240 = bsl_r(v239, splat(4294967295u32 as u32), v238);
												v65 = v240;
												break 'b7;
											}
										} else {
											v65 = v218;
											break 'b7;
										}
									} else {
										v65 = v198;
										break 'b7;
									}
								} else {
									v65 = v190;
									break 'b7;
								}
							} else {
								v65 = v163;
								break 'b7;
							}
						} else {
							v65 = v154;
							break 'b7;
						}
					} else {
						v65 = v137;
						break 'b7;
					}
				} else {
					v65 = v120;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

