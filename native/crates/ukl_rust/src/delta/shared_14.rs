//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
pub(super) unsafe fn i3ab79b5a4a88d84f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v13: R<2>;
	let mut v57: u32;
	let mut v63: u64;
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
	let mut v239: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v140: R<2>;
	let mut v242: bool;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v251: u64;
	let mut v253: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v268: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v279: R<4>;
	let mut v705: u64;
	let mut v706: u32;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v290: R<4>;
	let mut v291: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v331: R<2>;
	let mut v332: u32;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v336: R<2>;
	let mut v353: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v365: u32;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v462: bool;
	let mut v404: R<2>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v407: R<4>;
	let mut v409: R<4>;
	let mut v412: R<4>;
	let mut v413: R<4>;
	let mut v418: R<4>;
	let mut v419: R<2>;
	let mut v423: R<2>;
	let mut v425: R<4>;
	let mut v426: R<2>;
	let mut v430: R<2>;
	let mut v432: R<4>;
	let mut v433: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v375: u32;
	let mut v376: R<4>;
	let mut v378: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v464: R<4>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v480: R<4>;
	let mut v482: R<4>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v493: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<4>;
	let mut v507: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v476: R<2>;
	let mut v529: bool;
	let mut v515: R<2>;
	let mut v517: u32;
	let mut v518: R<4>;
	let mut v520: u32;
	let mut v523: R<2>;
	let mut v524: bool;
	let mut v390: u32;
	let mut v599: R<4>;
	let mut v600: R<4>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: bool;
	let mut v531: R<2>;
	let mut v639: u32;
	let mut v640: u32;
	let mut v641: u32;
	let mut v642: u32;
	let mut v643: R<2>;
	let mut v644: u32;
	let mut v613: R<2>;
	let mut v614: u32;
	let mut v615: R<2>;
	let mut v532: u64;
	let mut v535: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v544: R<4>;
	let mut v545: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v559: R<4>;
	let mut v560: R<2>;
	let mut v565: u64;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v576: R<2>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v616: bool;
	let mut v659: R<4>;
	let mut v661: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v670: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v673: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v689: R<2>;
	let mut v624: u64;
	let mut v626: R<2>;
	let mut v628: R<4>;
	let mut v629: R<2>;
	let mut v630: u32;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v693: R<2>;
	let mut v697: R<2>;
	let mut v699: R<2>;
	let mut v701: R<4>;
	let mut v702: R<2>;
	let mut v636: u32;
	v13 = k;
	v57 = 0u32;
	v63 = 0u64;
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
			ie5d7fef1c05422f7(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v74, v88, v91);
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
			v187 = idd2f8be3a4c1d931(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, v178);
			v188 = i44e511ae3188ed1a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v13, splat64(v149 as u64), v178, v187);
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
			(v238, v239, v240, v241) = (v13, 0u32, splat(v57 as u32), splat(v57 as u32));
			'l14: loop {
				'b19: {
					v242 = any(&v238);
					if v242 {
						v246 = clt_r(splat(v239 as u32), v195);
						v247 = and_r(v238, v246);
						v248 = any(&v247);
						if v248 {
							'b24: {
								v251 = i9cc15ecc6b90dfb2(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v143, v167, v192, v195, v239, v236, a30, a31, a27);
								v253 = (v251.wrapping_shr(32u64 as u32) as u32);
								v256 = clt_r(a30, splat(((v251 as u32)) as u32));
								v257 = and_r(v247, v256);
								v258 = bic_r(v247, v256);
								v260 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v262 = ld_u32(base_on(&v257, 0u64.wrapping_add((v236 as u64))), ix_on(v257, a30), 4);
								v263 = bsl_r(v258, splat(4294967295u32 as u32), v262);
								v264 = fla((cx.fp as u64).wrapping_add(38168), 32);
								{ let i = words2(iota(0)); stj_u8(v247, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38168)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v266 = fla((cx.fp as u64).wrapping_add(38169), 32);
								{ let i = words2(iota(0)); stj_u8(v247, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(38169)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v268 = fla((cx.fp as u64).wrapping_add(38172), 32);
								{ let i = words2(iota(0)); stj_u32(v247, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(38172)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
								v271 = cne_r(v263, splat(4294967295u32 as u32));
								v272 = and_r(v247, v271);
								v273 = any(&v272);
								if v273 {
									v276 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v277 = fla((cx.fp as u64).wrapping_add(39168), 32);
									icd313921cd9a1e87(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v272, v143, v167, v170, v192, v263);
									v279 = fla((cx.fp as u64).wrapping_add(53760), 32);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(53760), &v272, 32);
									cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(39168), &v272, 32);
									break 'b24;
								} else {
									break 'b24;
								}
							}
							'b27: {
								v284 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v285 = v284;
								v286 = and_r(v247, v285);
								v287 = bic_r(v247, v285);
								v288 = any(&v286);
								if v288 {
									v290 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v291 = idd2f8be3a4c1d931(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v286, v290);
									v294 = v291;
									break 'b27;
								} else {
									v294 = splat64(v63 as u64);
									break 'b27;
								}
							}
							'b30: {
								v295 = bsl_w(v287, splat64(0u64 as u64), v294);
								v296 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
								v297 = v296;
								v298 = and_r(v247, v297);
								v299 = bic_r(v247, v297);
								v300 = any(&v298);
								if v300 {
									v302 = fla((cx.fp as u64).wrapping_add(38144), 32);
									v303 = i44e511ae3188ed1a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v298, splat64(v149 as u64), v302, v295);
									v306 = v303;
									break 'b30;
								} else {
									v306 = splat(v57 as u32);
									break 'b30;
								}
							}
							v307 = bsl_r(v299, splat(4294967295u32 as u32), v306);
							v308 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v309 = v308;
							v310 = and_r(v247, v309);
							v311 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
							v312 = and_r(v308, v311);
							v313 = ceq_r(v307, splat(4294967295u32 as u32));
							v314 = and_r(v312, v313);
							v315 = mul_r(splat(2u32 as u32), a30);
							v318 = add64(splat64(a28 as u64), mul64(cat_w(v315, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v319 = v314;
							v320 = bic_r(v247, v319);
							{ let i = words2(v315); stj_u32(v247, bsl_r(v320, splat(4294967295u32 as u32), v263), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v323 = add_r(v315, splat(1u32 as u32));
							v326 = add64(splat64(a28 as u64), mul64(cat_w(v323, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v327 = lo::<2, 4>(v295);
							{ let i = words2(v323); stj_u32(v247, v327, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v331, v332, v333) = (v247, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v334 = any(&v331);
									if v334 {
										v345 = and_r(v314, clt_r(splat(v332 as u32), a30));
										v348 = and_r(v345, ceq_r(v333, splat(4294967295u32 as u32)));
										v349 = and_r(v331, v348);
										v350 = any(&v349);
										if v350 {
											'b41: {
												v353 = 2u32.wrapping_mul(v332);
												v356 = a28.wrapping_add((((v353 as u64)).wrapping_mul(4u64)));
												v357 = (((v356 as u64)) as *const u32).read_unaligned();
												v358 = (v357 != 4294967295u32);
												if v358 {
													v365 = (((a28.wrapping_add((((v353.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v367 = bsl_r(v349, ceq_r(splat(v365 as u32), v327), splat(if v358 { u32::MAX } else { 0 }));
													v370 = v367;
													break 'b41;
												} else {
													v370 = splat(if v358 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b50: {
												v371 = v370;
												v372 = and_r(v349, v371);
												v373 = any(&v372);
												if v373 {
													v375 = (((v356 as u64)) as *const u32).read_unaligned();
													v376 = fla((cx.fp as u64).wrapping_add(41472), 32);
													icd313921cd9a1e87(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v372, v143, v167, v170, v192, splat(v375 as u32));
													v378 = fla((cx.fp as u64).wrapping_add(53760), 32);
													cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(53760), &v372, 32);
													v380 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v381 = if8dd6339a5d1a6b5(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v372, v376, v380);
													v382 = bsl_r(v372, v381, v370);
													v385 = v382;
													break 'b50;
												} else {
													v385 = v370;
													break 'b50;
												}
											}
											v386 = v385;
											v387 = and_r(v349, v386);
											v388 = bsl_r(v387, splat(v332 as u32), v333);
											if v350 {
												v390 = v332.wrapping_add(1u32);
												(v331, v332, v333) = (v349, v390, v388);
												continue 'l31;
											} else {
												v336 = v388;
												break 'b36;
											}
										} else {
											v336 = v333;
											break 'b36;
										}
									} else {
										v336 = v333;
										break 'b36;
									}
								}
								'b43: {
									v338 = and_r(v314, ceq_r(v336, splat(4294967295u32 as u32)));
									v339 = v338;
									v340 = and_r(v247, v339);
									v341 = bic_r(v247, v339);
									v342 = any(&v340);
									if v342 {
										v393 = fla((cx.fp as u64).wrapping_add(38144), 32);
										v394 = fla((cx.fp as u64).wrapping_add(46080), 24);
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 24), at((cx.fp as u64).wrapping_add(38144), iota(0), 32), &v340, 24);
										v396 = fla((cx.fp as u64).wrapping_add(46848), 4);
										v397 = fla((cx.fp as u64).wrapping_add(46088), 24);
										v398 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 24);
										{ let i = words2(iota(0)); stj_u32(v340, v398, |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v459, v460, v461) = (v340, v240, splat(0u32 as u32));
										'l42: loop {
											v462 = any(&v459);
											if v462 {
												v464 = fla((cx.fp as u64).wrapping_add(47104), 4);
												v465 = ib9ef3be3f03b100c(Cx { fp: cx.fp.wrapping_add(48640), ..cx }, v459, v394, v396, v464);
												v466 = bsl_r(v459, v465, v460);
												v467 = cne_r(v465, splat(0u32 as u32));
												v470 = and_r(v467, cne_r(v466, splat(4294967295u32 as u32)));
												v471 = and_r(v459, v470);
												v472 = any(&v471);
												if v472 {
													v476 = bsl_r(v471, add_r(v461, v466), v461);
													(v459, v460, v461) = (v471, v466, v476);
													continue 'l42;
												} else {
													(v402, v403) = (v461, v466);
													break 'b43;
												}
											} else {
												(v402, v403) = (v461, v460);
												break 'b43;
											}
										}
									} else {
										(v402, v403) = (splat(v57 as u32), v240);
										break 'b43;
									}
								}
								'b54: {
									v404 = bsl_r(v341, splat(0u32 as u32), v402);
									v405 = fla((cx.fp as u64).wrapping_add(41728), 8);
									v406 = bsl_r(v341, splat(0u32 as u32), splat(1u32 as u32));
									v407 = fla((cx.fp as u64).wrapping_add(41984), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v406, a30, a31, a27);
									v409 = fla((cx.fp as u64).wrapping_add(49152), 8);
									cpyb((cx.fp as u64).wrapping_add(41984), (cx.fp as u64).wrapping_add(49152), &v247, 8);
									cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(41984), &v247, 8);
									v412 = fla((cx.fp as u64).wrapping_add(42240), 8);
									v413 = fla((cx.fp as u64).wrapping_add(42496), 8);
									ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, v404, a30, a31, a27);
									cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(49152), &v247, 8);
									cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(42496), &v247, 8);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v418 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v419 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v423 = lda_u32(add64(v418, cat_w(add_r(v419, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v425 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v426 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v430 = lda_u32(add64(v425, cat_w(add_r(v426, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v247, 16);
									v432 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
									v433 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
									v437 = lda_u32(add64(v432, cat_w(add_r(v433, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v247);
									v438 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v441 = and_r(v338, clt_r(add_r(v423, v438), v211));
									v442 = v441;
									v443 = and_r(v247, v442);
									v444 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v448 = and_r(v441, cle_r(add_r(add_r(v430, v444), v404), v218));
									v449 = v448;
									v450 = and_r(v247, v449);
									v451 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(v437, v451), v228));
									v456 = and_r(v247, v455);
									v457 = any(&v456);
									if v457 {
										cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v456, 16);
										v480 = fla((cx.fp as u64).wrapping_add(46848), 4);
										{ let i = words2(iota(0)); stj_u32(v456, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v482 = fla((cx.fp as u64).wrapping_add(47104), 4);
										v483 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
										{ let i = words2(iota(0)); stj_u32(v456, add_r(v483, splat(88u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v486 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v487 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v491 = and_r(v486, mvn_r(sub_r(v487, splat(1u32 as u32))));
										v492 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
										v493 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
										v496 = lda_u32(add64(v492, cat_w(v493, R([vdupq_n_u32(0); 2]))), v456);
										v497 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
										v502 = add_r(add_r(v491, mul_r(v496, v497)), v430);
										v503 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v504 = add_r(v502, v503);
										v505 = fla((cx.fp as u64).wrapping_add(44288), 4);
										v506 = fla((cx.fp as u64).wrapping_add(38152), 32);
										v507 = ld_u32(((cx.fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										{ let i = words2(iota(0)); stj_u32(v456, v507, |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										(v526, v527, v528) = (v456, v241, v504);
										'l53: loop {
											'b63: {
												v529 = any(&v526);
												if v529 {
													v599 = fla((cx.fp as u64).wrapping_add(38144), 32);
													v600 = fla((cx.fp as u64).wrapping_add(44544), 4);
													v601 = ib9ef3be3f03b100c(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v526, v599, v505, v600);
													v602 = bsl_r(v526, v601, v527);
													v603 = cne_r(v601, splat(0u32 as u32));
													v606 = and_r(v603, cne_r(v602, splat(4294967295u32 as u32)));
													v607 = and_r(v526, v606);
													v608 = any(&v607);
													if v608 {
														(v613, v614, v615) = (v607, 0u32, v528);
														'l65: loop {
															v616 = any(&v613);
															if v616 {
																v619 = clt_r(splat(v614 as u32), v602);
																v620 = and_r(v613, v619);
																v621 = any(&v620);
																if v621 {
																	v624 = (((v149 as u64)) as *const u64).read_unaligned();
																	v626 = bsl_r(v620, add_r(v615, splat(1u32 as u32)), v615);
																	v628 = add64(splat64(v624 as u64), cat_w(v615, R([vdupq_n_u32(0); 2])));
																	v629 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	v630 = 8u32.wrapping_mul(v614);
																	{ let i = words2(v615); stj_u8(v620, and_r(R(core::array::from_fn(|r| vshlq_u32(v629.0[r], vdupq_n_s32(-(((v630 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v624 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v621 {
																		v636 = v614.wrapping_add(1u32);
																		(v613, v614, v615) = (v620, v636, v626);
																		continue 'l65;
																	} else {
																		(v526, v527, v528) = (v607, v602, v626);
																		continue 'l53;
																	}
																} else {
																	(v526, v527, v528) = (v607, v602, v615);
																	continue 'l53;
																}
															} else {
																(v526, v527, v528) = (v607, v602, v615);
																continue 'l53;
															}
														}
													} else {
														v531 = v602;
														break 'b63;
													}
												} else {
													v531 = v527;
													break 'b63;
												}
											}
											v532 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v456, 16);
											{ let i = words2(iota(0)); stj_u32(v456, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v535 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v456, add_r(v535, splat(64u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v538 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v539 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v543 = and_r(v538, mvn_r(sub_r(v539, splat(1u32 as u32))));
											v544 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v545 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v548 = lda_u32(add64(v544, cat_w(v545, R([vdupq_n_u32(0); 2]))), v456);
											v549 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v553 = add_r(v543, mul_r(v548, v549));
											v554 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v557 = add_r(v553, mul_r(splat(8u32 as u32), add_r(v423, v554)));
											v559 = add64(splat64(v532 as u64), cat_w(v557, R([vdupq_n_u32(0); 2])));
											v560 = ld_u32(((cx.fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v557); stj_u64(v456, cat_w(add_r(add_r(v430, v560), v404), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v532 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v565 = (((v149 as u64)) as *const u64).read_unaligned();
											cpy(at((cx.fp as u64).wrapping_add(46080), iota(0), 16), [(v149 as u64); 8], &v456, 16);
											{ let i = words2(iota(0)); stj_u32(v456, splat(8u32 as u32), |j| (((cx.fp as u64).wrapping_add(46848)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v568 = ld_u32(((cx.fp as u64).wrapping_add(46088)) as *const u8, iota(0), 16);
											{ let i = words2(iota(0)); stj_u32(v456, add_r(v568, splat(72u32 as u32)), |j| (((cx.fp as u64).wrapping_add(47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v571 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v572 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v576 = and_r(v571, mvn_r(sub_r(v572, splat(1u32 as u32))));
											v577 = ld_u64(((cx.fp as u64).wrapping_add(46080)) as *const u8, iota(0), 16);
											v578 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(47104)) as *const u32).add(4 * r))));
											v581 = lda_u32(add64(v577, cat_w(v578, R([vdupq_n_u32(0); 2]))), v456);
											v582 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(46848)) as *const u32).add(4 * r))));
											v586 = add_r(v576, mul_r(v581, v582));
											v587 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v590 = add_r(v586, mul_r(splat(8u32 as u32), add_r(v423, v587)));
											{ let i = words2(v590); stj_u64(v456, v295, |j| ((0u64.wrapping_add((v565 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v594 = add_r(v204, v423);
											v595 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v597 = bsl_r(v456, add_r(v594, v595), splat(4294967295u32 as u32));
											(v511, v512) = (v597, v531);
											break 'b54;
										}
									} else {
										(v511, v512) = (splat(4294967295u32 as u32), v241);
										break 'b54;
									}
								}
								'b64: {
									{ let i = words2(a30); stj_u32(v247, v511, |j| ((0u64.wrapping_add((v232 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v515 = bic_r(v247, v455);
									v517 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, bsl_r(v515, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v518 = fla((cx.fp as u64).wrapping_add(44288), 4);
									v520 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v247, bsl_r(v515, splat(0u32 as u32), v404), a30, a31, a27);
									{ let i = words2(iota(0)); stj_u32(v247, splat(v520 as u32), |j| (((cx.fp as u64).wrapping_add(44288)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v523 = and_r(v247, v102);
									v524 = any(&v523);
									if v524 {
										v639 = (words2(v204)[first(&v523) & 7] as u32);
										v640 = (words2(v423)[first(&v523) & 7] as u32);
										v641 = (words2(v437)[first(&v523) & 7] as u32);
										v642 = (words2(v430)[first(&v523) & 7] as u32);
										v643 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v644 = (((cx.fp as u64).wrapping_add(44288).wrapping_add(first(&v523) as u64 * 4)) as *const u32).read_unaligned();
										i2cf10de048dd8b84(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v523, v149, v639, v640, v517, v641, v642, v644);
										break 'b64;
									} else {
										break 'b64;
									}
								}
								'b72: {
									v649 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v650 = v649;
									v651 = and_r(v247, v650);
									v652 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
									v655 = and_r(v649, cne_r(v652, splat(4294967295u32 as u32)));
									v656 = and_r(v247, v655);
									v657 = any(&v656);
									if v657 {
										'b75: {
											v659 = fla((cx.fp as u64).wrapping_add(44544), 4);
											{ let i = words2(iota(0)); stj_u32(v656, v307, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v661 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(38169)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
											v664 = and_r(ceq_r(v661, R([vdupq_n_u32(0); 2])), v313);
											v665 = and_r(v656, v664);
											v666 = bic_r(v656, v664);
											v667 = any(&v665);
											if v667 {
												v673 = fla((cx.fp as u64).wrapping_add(38144), 32);
												v674 = i44e511ae3188ed1a(Cx { fp: cx.fp.wrapping_add(46080), ..cx }, v665, splat64(v149 as u64), v673, v295);
												v675 = cne_r(v674, splat(4294967295u32 as u32));
												v676 = v675;
												v677 = and_r(v665, v676);
												v678 = add_r(v204, v423);
												v679 = ld_u32(((cx.fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v683 = and_r(v675, clt_r(v674, add_r(v678, v679)));
												v684 = bic_r(v665, v683);
												{ let i = words2(iota(0)); stj_u32(v665, bsl_r(v684, splat(0u32 as u32), v674), |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v689 = v674;
												break 'b75;
											} else {
												v689 = v512;
												break 'b75;
											}
										}
										v690 = and_r(v666, v339);
										v691 = bic_r(v666, v339);
										{ let i = words2(iota(0)); stj_u32(v690, v511, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v693 = and_r(v691, v319);
										v697 = ld_u32(base_on(&v693, 0u64.wrapping_add((v232 as u64))), ix_on(v693, v336), 4);
										{ let i = words2(iota(0)); stj_u32(v693, v697, |j| (((cx.fp as u64).wrapping_add(44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v699 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 32);
										v701 = add64(splat64(v167 as u64), cat_w(v699, R([vdupq_n_u32(0); 2])));
										v702 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v699); stj_u32(v656, v702, |j| ((0u64.wrapping_add((v167 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v670 = v689;
										break 'b72;
									} else {
										v670 = v512;
										break 'b72;
									}
								}
								(v238, v239, v240, v241) = (v247, v253, v403, v670);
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
					v705 = v99.wrapping_add(380u64);
					v706 = (((cx.fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v103) as u64 * 168)) as *const u32).read_unaligned();
					(((v705 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v706)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_passes_more`, called.
pub(super) unsafe fn i3ac201adc0587031(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v44: bool;
	let mut v36: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v42: bool;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		ideedcaf93ef28f91(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (((v16 as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = v29.wrapping_add(12u64);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		if ((v32 >= v30)) {
			v44 = false;
			break 'b3;
		} else {
			v36 = 16u32.wrapping_mul(v32);
			(((v31 as u64)) as *mut u32).write_unaligned(v36);
			v38 = v29.wrapping_add(16u64);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v39 ^ 1u32)));
			v42 = (v36 < v30);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `sk_group_remove`, called.
pub(super) unsafe fn i3b0ab965c02f01e2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<2>, a7: u32, a8: u64) {
	let mut v8: R<2>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v90: u64;
	let mut v92: R<4>;
	let mut v95: R<2>;
	let mut v98: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v117: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<4>;
	let mut v142: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v145: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v185: R<2>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					i3d00da4e7c9a74ea(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i4c6977d6e4436d05(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v73, a3, v30, v62, 1u32);
							v79 = lo::<2, 4>(v77);
							v80 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, a1, a2, v79);
							v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, a1, v80);
							v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v73, 80);
							v85 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v73, v81, v79, splat(a5 as u32));
							v89 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v73, 0u64, 0u32, v85);
							v90 = a0.wrapping_add(336u64);
							v92 = v89;
							v95 = lo::<2, 4>(and_r(shr64(v92, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v98 = add64(splat64(v90 as u64), mul64(cat_w(v95, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v101 = eq64(and_r(v92, splat64(1u64 as u64)), splat64(0u64 as u64));
							v102 = bic_r(v73, v101);
							{ let a = at(0u64.wrapping_add((v90 as u64)), v95, 4); let xs = words2(sub_r(R([vdupq_n_u32(0); 2]), bsl_r(v102, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 8]; let b = bits(&v73); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v107 = a0.wrapping_add(51536u64);
							v109 = lo::<2, 4>(shr64(v92, (56u64 as u32) % 64));
							v111 = orr_r(shl64(v92, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v114, v115, v116) = (v73, v111, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v117 = any(&v114);
									if v117 {
										v134 = eq64(and_r(v115, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v135 = and_r(v114, v134);
										v136 = any(&v135);
										if v136 {
											v140 = bsl_w(v135, shl64(v115, (1u64 as u32) % 64), v115);
											v142 = bsl_r(v135, add_r(v116, splat(1u32 as u32)), v116);
											(v114, v115, v116) = (v135, v140, v142);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v119 = add_r(v116, splat(1u32 as u32));
								v120 = mul_r(v109, splat(32u32 as u32));
								v122 = clt_r(v119, splat(32u32 as u32));
								v123 = bic_r(v73, v122);
								idc24685cdcc858ee(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v73, add64(splat64(v107 as u64), mul64(cat_w(sub_r(add_r(v120, bsl_r(v123, splat(32u32 as u32), v119)), splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));
								if v74 {
									v145 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v145);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v159, v160) = (v8, a6);
						'l30: loop {
							v161 = any(&v159);
							if v161 {
								v164 = clt_r(v160, splat(256u32 as u32));
								v165 = and_r(v159, v164);
								v166 = any(&v165);
								if v166 {
									'b38: {
										v169 = a0.wrapping_add(80u64);
										v171 = add64(splat64(v169 as u64), cat_w(v160, R([vdupq_n_u32(0); 2])));
										v172 = ld_u8((0u64.wrapping_add((v169 as u64))) as *const u8, ix_on(v165, v160), 1);
										v175 = cle_r(v172, splat(32u32 as u32));
										v176 = and_r(v165, v175);
										v177 = any(&v176);
										if v177 {
											v180 = i4da410534612b8c7(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v176, a0, v160);
											{ let i = words2(v160); stj_u8(v176, v180, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v166 {
										v185 = add_r(v160, splat(a7 as u32));
										(v159, v160) = (v165, v185);
										continue 'l30;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							} else {
								break 'b31;
							}
						}
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i3b0abaf5e8ec49dd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = i7e52299cf35ec557(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i18d74134867110d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe fn i3b149277513dc8d4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i47e3c19cdda3a0e7(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
pub(super) unsafe fn i3bf15fcd14863ebc(cx: Cx) {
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
	ic1199a0e8ff7cada(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `desc_row`, called.
pub(super) unsafe fn i3c0dacc9cd1ff5cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `cand_id`, called.
pub(super) unsafe fn i3c14a518bcd0af99(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v84: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = cne_r(lda_u8(add64(a1, splat64(20u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
			v22 = v21;
			v23 = and_r(v0, v22);
			v24 = bic_r(v0, v23);
			v25 = any(&v24);
			if v25 {
				v31 = add64(a1, splat64(12u64 as u64));
				v32 = lda_u32(v31, v24);
				v33 = add64(a1, splat64(8u64 as u64));
				v34 = lda_u32(v33, v24);
				v37 = clt_r(a2, sub_r(v32, v34));
				v38 = and_r(v24, v37);
				v39 = lda_u32(v33, v38);
				v41 = bsl_r(v38, add_r(v39, a2), a2);
				v42 = orr_r(v23, v38);
				v43 = bic_r(v24, v42);
				v44 = any(&v43);
				if v44 {
					v47 = lda_u32(v31, v43);
					v48 = lda_u32(v33, v43);
					v50 = sub_r(a2, sub_r(v47, v48));
					v52 = lda_u32(add64(a1, splat64(4u64 as u64)), v43);
					(v55, v56, v57, v58, v59) = (v43, v52, v50, v41, v42);
					'l8: loop {
						'b13: {
							v60 = any(&v55);
							if v60 {
								v65 = lda_u32(a1, v55);
								v66 = cne_r(v56, v65);
								v69 = and_r(v66, cne_r(v56, splat(4294967295u32 as u32)));
								v70 = and_r(v55, v69);
								v71 = any(&v70);
								if v71 {
									'b16: {
										v74 = fla((cx.fp as u64).wrapping_add(6912), 80);
										v75 = fla((cx.fp as u64).wrapping_add(9472), 80);
										v76 = (l64(a0)[first(&v70) & 7] as u64);
										v78 = eq64(a0, splat64(v76 as u64));
										v79 = bic_r(v70, v78);
										v80 = any(&v79);
										if v80 {
											i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, a0, v56);
											v84 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v70, 80);
											break 'b16;
										} else {
											ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, v76, v56);
											v88 = fla((cx.fp as u64).wrapping_add(22016), 80);
											cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v70, 80);
											break 'b16;
										}
									}
									'b19: {
										cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v70, 80);
										v92 = i8c76468a2734a887(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v70, v74);
										v94 = clt_r(v57, v92);
										v95 = and_r(v70, v94);
										v96 = any(&v95);
										if v96 {
											v98 = i8070744090de89ab(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v95, a0, v74, v57);
											v99 = lda_u32(v33, v95);
											v101 = clt_r(v98, v99);
											v102 = bic_r(v95, v101);
											v104 = bsl_r(v95, bsl_r(v102, splat(4294967295u32 as u32), v98), v58);
											v105 = orr_r(v59, v95);
											(v108, v109) = (v105, v104);
											break 'b19;
										} else {
											(v108, v109) = (v59, v58);
											break 'b19;
										}
									}
									v110 = bic_r(v70, v108);
									v112 = bsl_r(v110, sub_r(v57, v92), v57);
									v113 = fla((cx.fp as u64).wrapping_add(6964), 80);
									v114 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
									v115 = bsl_r(v110, v114, v56);
									(v55, v56, v57, v58, v59) = (v110, v115, v112, v109, v108);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						v62 = bic_r(v43, v59);
						v63 = bsl_r(v62, splat(4294967295u32 as u32), v58);
						v29 = v63;
						break 'b5;
					}
				} else {
					v29 = v41;
					break 'b5;
				}
			} else {
				v29 = a2;
				break 'b5;
			}
		} else {
			v27 = i24e8389434d0dd14(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `desc_row`, called.
pub(super) unsafe fn i3c16e5f1a633fd5b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `src_of`, called.
pub(super) unsafe fn i3c31f9e0ff724fbb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<2>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v29: u32;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: u32;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v75: u32;
	let mut v79: R<4>;
	let mut v81: u32;
	let mut v82: u32;
	let mut v85: R<2>;
	let mut v86: u32;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: R<4>;
	let mut v112: u32;
	let mut v115: u32;
	v5 = k;
	v16 = fla((cx.fp as u64).wrapping_add(6400), 208);
	cpy(at((cx.fp as u64).wrapping_add(6400), iota(0), 208), [(a0 as u64); 8], &v5, 176);
	if a3 {
		v19 = fla((cx.fp as u64).wrapping_add(6576), 208);
		v21 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v22 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v21);
		{ let i = words2(iota(0)); stj_u64(v5, splat64(v22 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(6584), 208);
		v25 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 208);
		{ let i = words2(iota(0)); stj_u64(v5, add64(v25, splat64(344u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(6600), 208);
		v29 = (((a2 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v5, splat(v29 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(6604), 208);
		v32 = ld_u64(((cx.fp as u64).wrapping_add(6576)) as *const u8, iota(0), 208);
		v34 = lda_u32(add64(v32, splat64(336u64 as u64)), v5);
		v36 = lda_u32(add64(v32, splat64(332u64 as u64)), v5);
		v38 = clt_r(v34, v36);
		v39 = bic_r(v5, v38);
		{ let i = words2(iota(0)); stj_u32(v5, bsl_r(v39, v36, v34), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(6592), 208);
		{ let i = words2(iota(0)); stj_u32(v5, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v44 = fla((cx.fp as u64).wrapping_add(6596), 208);
		{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6596)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
		v46 = fla((cx.fp as u64).wrapping_add(19456), 208);
		cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(6400), &v5, 208);
		return ;
	} else {
		'b5: {
			v49 = (cx.fp as u64).wrapping_add(13056);
			core::ptr::copy((a2 as u64) as *const u8, (v49 as u64) as *mut u8, 16);
			v51 = fla((cx.fp as u64).wrapping_add(6576), 208);
			{ let i = words2(iota(0)); stj_u64(v5, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6576)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v53 = fla((cx.fp as u64).wrapping_add(6592), 208);
			v54 = (((v49 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v5, splat(v54 as u32), |j| (((cx.fp as u64).wrapping_add(6592)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(6596), 208);
			v57 = (cx.fp as u64).wrapping_add(13060);
			v58 = (((v57 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v5, splat(v58 as u32), |j| (((cx.fp as u64).wrapping_add(6596)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v60 = fla((cx.fp as u64).wrapping_add(6600), 208);
			v61 = (cx.fp as u64).wrapping_add(13064);
			v62 = (((v61 as u64)) as *const u32).read_unaligned();
			{ let i = words2(iota(0)); stj_u32(v5, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(6600)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v64 = fla((cx.fp as u64).wrapping_add(6584), 208);
			v65 = (((v49 as u64)) as *const u32).read_unaligned();
			v66 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v65);
			v67 = (((v49 as u64)) as *const u32).read_unaligned();
			v68 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v67);
			v70 = (((v68.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v70 == 810440018u32)) {
				v75 = 344u32;
				break 'b5;
			} else {
				v75 = 432u32;
				break 'b5;
			}
		}
		'b9: {
			{ let i = words2(iota(0)); stj_u64(v5, splat64(v66.wrapping_add(((v75 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6584)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v79 = fla((cx.fp as u64).wrapping_add(6604), 208);
			{ let i = words2(iota(0)); stj_u32(v5, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
			v81 = (((v49 as u64)) as *const u32).read_unaligned();
			v82 = (((v57 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v82)) {
				(v85, v86) = (splat(v81 as u32), 0u32);
				'l8: loop {
					v87 = fla((cx.fp as u64).wrapping_add(14080), 80);
					v88 = fla((cx.fp as u64).wrapping_add(16640), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, a0, v85);
					v90 = fla((cx.fp as u64).wrapping_add(34816), 80);
					cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(34816), &v5, 80);
					cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(16640), &v5, 80);
					v93 = fla((cx.fp as u64).wrapping_add(14128), 80);
					v94 = ld_u32(((cx.fp as u64).wrapping_add(14128)) as *const u8, iota(0), 80);
					v95 = fla((cx.fp as u64).wrapping_add(14124), 80);
					v96 = ld_u32(((cx.fp as u64).wrapping_add(14124)) as *const u8, iota(0), 80);
					v97 = sub_r(v94, v96);
					v98 = ib1f84f8a683b9341(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v5, v87);
					v99 = add_r(v97, v98);
					v100 = ld_u32(((cx.fp as u64).wrapping_add(6604)) as *const u8, iota(0), 208);
					{ let i = words2(iota(0)); stj_u32(v5, add_r(v100, v99), |j| (((cx.fp as u64).wrapping_add(6604)).wrapping_add(i[j] as u64 * 208)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(14132), 80);
					v104 = ld_u32(((cx.fp as u64).wrapping_add(14132)) as *const u8, iota(0), 80);
					v105 = any(&v5);
					if v105 {
						v112 = v86.wrapping_add(1u32);
						if v105 {
							v115 = (((v57 as u64)) as *const u32).read_unaligned();
							if ((v112 < v115)) {
								(v85, v86) = (v104, v112);
								continue 'l8;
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
			} else {
				break 'b9;
			}
		}
		v107 = fla((cx.fp as u64).wrapping_add(19456), 208);
		cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(6400), &v5, 208);
		return ;
	}
}

/// `ic_lower_bound`, called.
pub(super) unsafe fn i3c4f8265be5a379c(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u32;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = ibc6681f0071da17d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, a0, v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `sk_rank_put`, called.
pub(super) unsafe fn i3ca829c76eaff532(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v6: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v43: R<2>;
	v6 = k;
	v17 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, a1);
	v18 = a0.wrapping_add(51536u64);
	v20 = v17;
	v22 = lo::<2, 4>(shr64(v20, (56u64 as u32) % 64));
	v24 = orr_r(shl64(v20, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v26, v27, v28) = (v6, v24, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v29 = any(&v26);
			if v29 {
				v49 = eq64(and_r(v27, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v50 = and_r(v26, v49);
				v51 = any(&v50);
				if v51 {
					v55 = bsl_w(v50, shl64(v27, (1u64 as u32) % 64), v27);
					v57 = bsl_r(v50, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28) = (v50, v55, v57);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v31 = add_r(v28, splat(1u32 as u32));
		v32 = mul_r(v22, splat(32u32 as u32));
		v34 = clt_r(v31, splat(32u32 as u32));
		v35 = bic_r(v6, v34);
		v38 = sub_r(add_r(v32, bsl_r(v35, splat(32u32 as u32), v31)), splat(1u32 as u32));
		v41 = add64(splat64(v18 as u64), mul64(cat_w(v38, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v42 = (a2 as u32);
		v43 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v38), 4);
		{ let i = words2(v38); stj_u32(v6, add_r(v43, splat(v42 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `pcol_whole`, called.
pub(super) unsafe fn i3cc0034e913046cb(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i575b67babbdc3088(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i575b67babbdc3088(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `names_of`, called.
pub(super) unsafe fn i3cc6567bafb73538(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v14 = lda_u64(add64(a0, splat64(24u64 as u64)), v1);
		v15 = add64(a0, splat64(8u64 as u64));
		v16 = lda_u64(v15, v1);
		v17 = add64(a0, splat64(32u64 as u64));
		v18 = lda_u64(v15, v1);
		v19 = i9eb673fdfa4132c1(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v1, v16, v17, v18, a1);
		v24 = lda_u32(add64(v14, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v19)), R([vdupq_n_u32(0); 2]))), v1);
		v25 = and_r(v24, splat(65535u32 as u32));
		v26 = fla((cx.fp as u64).wrapping_add(768), 56);
		v27 = fla((cx.fp as u64).wrapping_add(6144), 24);
		zrob((cx.fp as u64).wrapping_add(6144), &v1, 24);
		v29 = lda_u64(a0, v1);
		{ let i = words2(iota(0)); stj_u64(v1, v29, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(6152), 24);
		v32 = lda_u64(v15, v1);
		v33 = lda_u64(v15, v1);
		v34 = i0f7db3c83871c0a9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v32, v17, v33, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v34, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(6156), 24);
		v37 = lda_u64(v15, v1);
		v38 = lda_u64(v15, v1);
		v39 = i3fd7647b2cb5f5e9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v37, v17, v38, a1);
		{ let i = words2(iota(0)); stj_u32(v1, v39, |j| (((cx.fp as u64).wrapping_add(6156)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(6160), 24);
		{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(7168), 24);
		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(6144), &v1, 24);
		v45 = fla((cx.fp as u64).wrapping_add(2560), 24);
		cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(7168), &v1, 24);
		cpy(at((cx.fp as u64).wrapping_add(768), iota(0), 56), at((cx.fp as u64).wrapping_add(2560), iota(0), 24), &v1, 24);
		v48 = fla((cx.fp as u64).wrapping_add(817), 56);
		v49 = ceq_r(v25, splat(41u32 as u32));
		{ let i = words2(iota(0)); stj_u8(v1, and_r(orr_r(v49, ceq_r(v25, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64).wrapping_add(817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v53 = fla((cx.fp as u64).wrapping_add(816), 56);
		v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
		v55 = v54;
		v56 = bic_r(v1, v55);
		v57 = any(&v56);
		if v57 {
			'b6: {
				v59 = cge_r(v25, splat(51u32 as u32));
				v60 = v59;
				v61 = and_r(v56, v60);
				v62 = any(&v61);
				if v62 {
					v74 = i9e6c2f8474cd8fd1(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v61, a0, a1);
					v75 = bsl_r(v61, v74, v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = bsl_r(v56, v78, v54);
			v65 = v79;
			break 'b5;
		} else {
			v65 = v54;
			break 'b5;
		}
	}
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v65, splat(1)), |j| (((cx.fp as u64).wrapping_add(816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(818), 56);
	v69 = i4e43887652ea1074(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v1, a0, a1, add64(v26, splat64(24u64 as u64)));
	{ let i = words2(iota(0)); stj_u8(v1, and_r(v69, splat(1)), |j| (((cx.fp as u64).wrapping_add(818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v71 = fla((cx.fp as u64).wrapping_add(3584), 56);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(768), &v1, 56);
	return ;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i3d00da4e7c9a74ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: bool;
	let mut v30: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i7fcb8437cff69f39(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v18 = lo::<2, 4>(v16);
			v19 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, a2, v18);
			v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
			ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
			v22 = fla((cx.fp as u64).wrapping_add(26624), 80);
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
			v24 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, splat(a5 as u32));
			i87f96be9d9d217be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v24, 1u64);
			v26 = any(&v1);
			if v26 {
				v30 = v14.wrapping_add(1u32);
				if v26 {
					if ((v30 < a7)) {
						v14 = v30;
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

/// `clif_t_hop`, called.
pub(super) unsafe fn i3d3cfdbb9e1fe385(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v23: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v7 = a3.wrapping_add(a4);
		v8 = a3.wrapping_add(1u32);
		if ((v7 < v8)) {
			v13 = v8;
			break 'b3;
		} else {
			v13 = v7;
			break 'b3;
		}
	}
	'b6: {
		v18 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 < v18)) {
			v23 = v13;
			break 'b6;
		} else {
			v23 = v18;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v8)) {
			v28 = v8;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	return v28;
}

/// `k0_pass_count_items`'s chunk of every lane.
pub(super) unsafe fn i3d4c48f67777748d(cx: Cx) {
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
	ief2ed5ed0fc80dfb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_bloom_may`, called.
pub(super) unsafe fn i3d8917cfaee6224f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = i3dbb92d196fbef5a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `runs_row_digest`, called.
pub(super) unsafe fn i3d8ee48b959592fa(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v27: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v28: R<4>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, splat(v23 as u32));
							v38 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = i948aacc1f5080aba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_bloom_mask`, called.
#[inline]
pub(super) unsafe fn i3dbb92d196fbef5a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v14: R<4>;
	let mut v21: R<4>;
	let mut v28: R<4>;
	let mut v35: R<4>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(and_r((lo::<2, 4>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))));
}

/// `wv_of_stratum`, called.
pub(super) unsafe fn i3df1593e670bf6fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `square_map`'s chunk of every lane.
pub(super) unsafe fn i3e2de4898d916b50(cx: Cx) {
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
	id12e613059552d48(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_find`, called.
pub(super) unsafe fn i3ea521a0e95832c9(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_head_settle_inner`, called.
pub(super) unsafe fn i3eca5836f274a6fd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v212: u32;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: u64;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v210: bool;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v253: u32;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v228: R<2>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v243: u32;
	let mut v247: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v286: u32;
	let mut v290: R<2>;
	v14 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v14, v110);
		v112 = bic_r(v14, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v128);
			v131 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v131);
			v134 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v134);
			v137 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v137);
			v140 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v112, v65, v140);
			v142 = v138.wrapping_add(324u64);
			v143 = (((v142 as u64)) as *const u32).read_unaligned();
			v147 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v143 as u32), v93), splat(3u32 as u32))));
			v150 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v112, v147), 1);
			v152 = cne_r(v150, splat(1610612737u32 as u32));
			v153 = and_r(v112, v152);
			v154 = orr_r(v111, v153);
			v155 = bic_r(v112, v154);
			v156 = any(&v155);
			if v156 {
				'b17: {
					v159 = (((v82 as u64)) as *const u32).read_unaligned();
					v161 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v162 = (((v142 as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v93), splat(0u32 as u32))));
					v169 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v155, v166), 1);
					v170 = i084d581858ad588a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v169, v159);
					v171 = iac526fa6dc74a09a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159);
					v172 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v126, v135, v138, v93, v159, v161);
					v173 = (cx.fp as u64).wrapping_add(22784);
					v174 = v79.wrapping_add(56u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v175);
					v178 = (((v79.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v65, v178);
					v180 = (cx.fp as u64).wrapping_add(24320);
					i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v155, v79, v176, v179, 5u32, v161, 2u32);
					v182 = (cx.fp as u64).wrapping_add(30208);
					core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 48);
					core::ptr::copy((v180 as u64) as *const u8, (v173 as u64) as *mut u8, 48);
					v186 = cne_r(v171, splat(4294967295u32 as u32));
					v187 = and_r(v155, v186);
					v188 = bic_r(v155, v186);
					v189 = any(&v187);
					if v189 {
						'b18: {
							v192 = i0ef2cf6e55c6e65e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, v65, v126, v129, v132, v135, v173, v138, v141, v93, v170, v172, v159, v161);
							v193 = i6af14ab7f70fda7d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v187, v65, v126, v129, v132, v135, v173, v138, v93, v170, v171);
							v194 = mul_r(splat(4u32 as u32), v192);
							v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(1u32 as u32))));
							v200 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v187, v197), 1);
							v203 = add64(v193, sx64(v200));
							v205 = lt64s(v203, splat64((0i64 as i64) as u64));
							v206 = and_r(v187, v205);
							v207 = any(&v206);
							if v207 {
								v212 = (((v174 as u64)) as *const u32).read_unaligned();
								v213 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v206, v65, v212);
								{ let a = [(v213.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v206); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
								v216 = v90.wrapping_add(360u64);
								(((v216 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v219 = orr_r(v154, v206);
								v222 = v219;
								break 'b18;
							} else {
								v222 = v154;
								break 'b18;
							}
						}
						v223 = bic_r(v187, v222);
						v224 = any(&v223);
						if v224 {
							v228 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v194, splat(2u32 as u32))));
							v230 = add64(splat64(v141 as u64), cat_w(v228, R([vdupq_n_u32(0); 2])));
							{ let i = words2(v228); stj_u32(v223, (lo::<2, 4>(v193)), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v233 = eq64(v193, splat64((0i64 as i64) as u64));
							v234 = eq64(v203, splat64((0i64 as i64) as u64));
							v235 = and_r(v233, splat(1));
							v238 = ceq_r(v235, and_r(v234, splat(1)));
							v239 = and_r(v223, v238);
							v240 = any(&v239);
							if v240 {
								v243 = (((v142 as u64)) as *const u32).read_unaligned();
								v247 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v243 as u32), v93), splat(3u32 as u32))));
								{ let i = words2(v247); stj_u32(v239, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v210 = any(&v188);
				if v210 {
					'b27: {
						v253 = (((v142 as u64)) as *const u32).read_unaligned();
						v257 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v253 as u32), v93), splat(2u32 as u32))));
						v260 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v188, v257), 1);
						v262 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v260.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v263 = v262;
						v264 = and_r(v188, v263);
						v265 = any(&v264);
						if v265 {
							v268 = i5f7fbb290d92393d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v264, v126, v135, v138, v93, v159);
							v270 = bsl_r(v264, cne_r(v268, splat(4294967295u32 as u32)), v262);
							v273 = v270;
							break 'b27;
						} else {
							v273 = v262;
							break 'b27;
						}
					}
					v274 = v273;
					v275 = and_r(v188, v274);
					v276 = any(&v275);
					if v276 {
						v279 = i0ef2cf6e55c6e65e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v65, v126, v129, v132, v135, v173, v138, v141, v93, v170, and_r(v172, splat(2147483647u32 as u32)), v159, v161);
						v281 = cne_r(v279, splat(4294967295u32 as u32));
						v282 = and_r(v275, v281);
						v283 = any(&v282);
						if v283 {
							v286 = (((v142 as u64)) as *const u32).read_unaligned();
							v290 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v286 as u32), v93), splat(3u32 as u32))));
							{ let i = words2(v290); stj_u32(v282, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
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

/// `wv_px_code`, called.
pub(super) unsafe fn i3ed9b19b7fe3fb69(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v37: bool;
	let mut v35: bool;
	let mut v67: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v54: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v76: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v100: u32;
	'b3: {
		v2 = k;
		v22 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(((v22.wrapping_add(4u32.wrapping_mul(a3)) as u64))) as u64)) as *const u32).read_unaligned();
		v28 = ib74899e5b7bf94cf(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v27, a4);
		v31 = (((a0.wrapping_add(((v28 as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (v31 == 6u32);
		if v32 {
			v37 = v32;
			break 'b3;
		} else {
			v35 = (v31 == 8u32);
			v37 = v35;
			break 'b3;
		}
	}
	'b6: {
		if v37 {
			v67 = 0u32;
			break 'b6;
		} else {
			v42 = a0.wrapping_add(((v28.wrapping_add(12u32) as u64)));
			v43 = (((v42 as u64)) as *const u32).read_unaligned();
			if ((((v43 & 255u32)) != 255u32)) {
				v67 = 0u32;
				break 'b6;
			} else {
				if ((v31 == 7u32)) {
					v67 = 0u32;
					break 'b6;
				} else {
					if ((v31 == 5u32)) {
						v67 = 0u32;
						break 'b6;
					} else {
						v54 = (((v42 as u64)) as *const u32).read_unaligned();
						if ((((v54.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
							v67 = 0u32;
							break 'b6;
						} else {
							v63 = (((a0.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v64 = i3ea521a0e95832c9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, v63);
							if ((v64 == 4294967295u32)) {
								v67 = 0u32;
								break 'b6;
							} else {
								v76 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v64).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 == 4294967295u32)) {
									v67 = 0u32;
									break 'b6;
								} else {
									if ((v76.checked_div(8u32).unwrap_or(0) != a2)) {
										v67 = 0u32;
										break 'b6;
									} else {
										v85 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v91 = (((a1.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v76)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((!((v91 != 0u32)))) {
											v67 = 0u32;
											break 'b6;
										} else {
											v96 = v76.checked_rem(8u32).unwrap_or(0);
											v97 = i876484710c5a5a4c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28);
											v100 = ((v96 | v97.wrapping_shl(8u32 as u32))).wrapping_add(1u32);
											v67 = v100;
											break 'b6;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v67;
}

